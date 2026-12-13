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
- 刀 A（render 域·取证窗）**E-0285**（E-0274 未决①②断点班）/提交：见下（哈希填于提交后）。
  - 产出：3 job 58 调用（e0283a/b/c）+3 raw+探针 `probe_e0283_render_writers.py`（14/14 双跑同）+摘要+详情档 e0283.md+EVIDENCE 索引行+TRACKS TR-RENDER 挂号；认领 20e972f1。
  - 定谳：**渲染对象构建体=FUN_6f131320**（doc 直拷 +0x104/+0x108/+0x11c；段数组派生指针写法复位 {3,0}+count 累加；u16 索引 rebase；UV 0x2c memcpy；pow2 容量）；类身份 RTTI（CGeosetData/CModelComplex_/CGeoset+池标签 HGEOSET/HGEOSETDATA）；姊妹写方 FUN_6f13b940（0xffff assert 门）；方法学=SIB/C7 直写扫描在本域不适用（写方走派生指针小位移）。
  - 未决移交：①两体后段逐段（段条目 append+趟记录写方）②filter→blend 写方（FUN_6f04f1e0 空体负观察后候选=6f131320 材质支）③FUN_6f132ff0/6f12e600 全尸在 raw a 未逐段（消费窗可直读）。
  - 坑实录：rea-job 提交走后台+输出 `| head` 截断落盘行（完整结果行在 stdout 尾）；解析纪律=content[].text 单源（structuredContent 形状不同勿混用——本班 v3 解析器踩此坑后修正）。

### 第 2 轮事故实录（深夜重整 main 跨窗丢提交）

- 某窗深夜重整 main：melee a2113fda（E-0278 消费 438 行）与本窗 E-0283 认领 20e972f1 被丢出主线；本窗 E-0285 让号重编（音频旗标班同名在先——存活 main 先提交保号；jobs/raw 保留 e0283 前缀循 E-0120 先例）。
- 本窗曾复原 melee 提交（4ffe3c16，EVIDENCE 行级并线+E-0278/E-0269 行随复原回归）后**主动撤回**：melee 窗（w25）活跃（1e7a37ae 在 E-0278 文档面续作）——恢复归归属窗自决，避免双复原；已在 EVIDENCE 工作尾留唯一提醒注记。
- 本轮落库：E-0285 认领+取证班（3 job 58 调用/探针 14/14 双跑同/构建体 6f131320 全尸定谳）+D1 处置矩阵——哈希见提交。

### 第 2 轮收口（落库哈希）

- 刀 B'（D1 收口+D4 REPRO）：fccc9759→经他窗重整为 197fb9c1 存续（内容同：evtrt 19/20 接线+UNSUPPORTED 注记+REPRO `da43f51d…989ce94`）。
- 刀 A（E-0285 取证班，两度让号 E-0283→E-0284→E-0285）：**4fd3e6a4**（含 D1 处置矩阵 UNSUPPORTED_DISPOSITIONS+24 屏机械验面+跨窗恢复注记）。
- E-0285 刀二（四辅助体 raw d）：随本收口提交。

### DoD 复核（第 2 轮）

- D1 24 屏矩阵：**半绿**——16 屏支持+19/20 接线+17/18 模态重分类+16 待外部注记+21/22/23 待取证注记=UNSUPPORTED_DISPOSITIONS 单一源+机械验面（`screen_disposition_matrix_d1`）；全绿前置=21/22/23 slot55 取证+16 外域链。
- D2 渲染一致面：**半绿+取证推进**——E-0285 定谳构建体/类身份/派生指针写法（消费解锁材料齐=两主+四辅全尸在库）；角层/Logo 像素装配待 E-0285 消费+filter→blend 闭。
- D3 动态控件面：半绿（同第 1 轮；无新增面）。
- D4 menuflow 集成：**半绿**——265→267 套件全绿+重打包 REPRO match（`da43f51d…`）；「全屏导航 e2e 真档 headless」=既有套件绿（专项 e2e 扩展归后续轮）。
- D5 证据账目：绿（E-0285 两级制+让号实录+TRACKS+台账；evidence_index_format 绿）。
- D6 验收材料包：待外部。

### 下一轮建议领面（第 3 轮）

1. **E-0285 逐段判读窗（取证收尾，零新 job 直读 raw c/d）**：FUN_6f131320 10.9KB 后段（段条目 append 支+趟记录写方）+FUN_6f13b940 7KB 全段+四辅助体定性 → E-0285 增补刀三 → 未决①②收口。
2. **E-0285 消费刀（render 域）**：①收口后 drawpass 升级（构建体模型：类身份+doc 直拷+合并环+派生指针段写法）。
3. **U-NAV-1/4/5+CLoading 槽3+LMLoad 槽55 对表取证窗（glue 域）**：D1 全绿前置。
4. D4 专项 e2e 扩展（menuflow 新接线面全屏导航 e2e）。

## 第 3 轮（2026-11-19 凌晨）

- 刀 A（render 域·取证收尾窗）E-0285 增补刀三（零新 job 直读 raw c/d）：段条目写方=FUN_6f13b940 定谳（模合并表 {0,1,4,7} 同模合并/{2,3,5,6} 逐段；段数组 pow2 cap 0x20；默认 {3,0}）+趟容器 0x2c 带构建面+构建体尾（边界均值合并/登记尾 pow2 cap 0x40）——**未决①闭**；残余=run mode 实值支+filter→blend。提交哈希：见 git log。
- 下一步：E-0285 消费刀（drawpass 升级：类身份+doc 直拷+段合并表+默认段）材料齐备。
- 刀 B（render 域·写码窗）E-0285 消费/提交：drawpass 增量（模合并表+段计数环+段表合并支+renderobj 锚常量组；lib +2/语料 5 不变）；269 套件 2703/0+build 0——哈希见 git log。
- **第 3 轮 DoD 快照**：D1 半绿（矩阵单一源+机械验面在库；21-23 slot55+16 外域沿留）；D2 半绿推进（段写方定谳+消费落码；角层/Logo 像素装配待 blend+趟记录闭）；D3 半绿；D4 半绿（REPRO match 在案）；D5 绿；D6 待外部。
- 第 4 轮建议：①U-NAV-1/4/5+CLoading 槽3+LMLoad 槽55 取证窗（D1 全绿前置）；②E-0285 残余（run mode 实值+趟记录逐字段+filter→blend）小批取证；③D4 menuflow 专项 e2e。

### 第 3 轮收口（2026-11-19 凌晨）

- 落库：增补刀三 daf1c7fc+消费刀 d73c72b9（E-0285 两级制+drawpass 模合并消费全登记；test 269/2703+build 0）。
- **在途移交**：`evidence/jobs/job-e0285e-mode-map.json`（FUN_6f13c200=PTYP→mode 映射函数体+96B 直读+callers——**E-0274 恒等性终判钥匙**）已入共享 spool 队列；**会话尾共享驱动停摆**（pid 33306/32808/41560 三次拉起即亡、java 不驻留——环境级故障非本窗可治；队列 12 job 含他窗在途）。驱动恢复后队列自动消化，e0285e raw 落 spool 后由下一窗口/下一轮登记（job 文件已随刀三提交路径外——**本文件补提交**）。
- 会话统计：三轮九面+事故恢复三起；CAS 竞速六起零误落（rebase+先验配方全程有效）。

### 会话收口（2026-11-19 凌晨，菜单驱动窗 w26 暂驻）

- **阻塞声明**：共享 REA 驱动停摆（三次拉起即亡、java 不驻留——环境级；队列 12 job 含他窗在途+本窗 e0285e 持久排队）。取证类刀面（U-NAV/E-0285 残余）全部阻塞待驱动恢复；消费类下一刀（D4 专项 e2e 的 case8 链——SP ViewReplayButton→SP case2→…→MM case0x1c kind1→延迟 8→MM case8 观看回放链）需 pagebind/SP case2 路由面先盘（fresh 窗口按本台账冷启动即可）。
- **w26 保留不拆**（e0285e raw 落 spool 后的登记义务+testdata Junction 在位）；w23 已收窗（junction rmdir+worktree remove）。
- 本会话最终 DoD：D1 半绿（矩阵单一源+机械验面）·D2 半绿大推进（段写方定谳+消费）·D3 半绿 ·D4 半绿（REPRO 在案）·**D5 绿**·D6 待外部。

## 第 4 轮（2026-11-19）

- 冷启动：哨兵报 real staged intent→逐路径 blob 比对=18 全命中纯陈旧+15
  staged 删除（HEAD 有/index 无=他窗提交不入陈旧 index 形）→git reset+
  main_resync --apply 79/79 字节对齐 HEAD→哨兵 clean。
- 刀 A（glue 域·写码窗）D4 专项/E-0274②③+E-0270③④+E-0277①（纯消费零
  新 job）/提交 **d226b48f**：evtrt 全屏导航 e2e 三链落测——SP ViewReplay
  全链（点击只写 0x2c0〔E-0270③体级〕→case0x16 入场直达布防 0x1a→pump
  到期→SetScreen(13)）/MM case0x1c kind1→延迟 8→case0x19 消费→SetScreen(8)/
  MM case8 门序两态（缺省 ReplayAbsent+门全开 ConfirmChainBuilt）；24 屏
  矩阵终验=既有 screen_disposition_matrix_d1；package-milestone 三跑
  match **9dc191fc…**（新基线=main 前进他窗提交进 lib 产物，台账哈希
  da43f51d 自然更替非回归）。test 2711/0+CAS 竞速一次（音频窗 64e83b28/
  7e65763c 抢先→rebase 复验落）。
- 刀 B（render 域·取证→消费两段）**E-0285 刀四**/提交 **5f491b91**：
  e0285e 首跑 raw=停摆期桥冷残骸（三调用全 target_unavailable）→驱动
  恢复（warm pid 51476+队列 14 清空）重投 99ms 真数据——**FUN_6f13c200=
  PTYP→mode 跳转表映射定谳（非恒等！）**：PTYP{0→0,1→1,2→6,3→2,4→3,
  5→4,6→5,>6→6}（96B 字节+伪码双证；caller=段写方唯一）；段环逐句复核
  =mode 写映射后值+合并判定域 PTYP 原值+mode6 终止哨兵（break 走析构
  退路）；**E-0274 未决①销案**（PTYP4→mode3→GL_TRIANGLES——旧「恒等→
  STRIP」勘正；语义保持链 PTYP3→LINE_STRIP/5→STRIP/6→FAN 全咬合）；
  drawpass 勘正消费（PTYP_TO_MODE 表+MODE_TERMINATOR+FN_PTYP_MODE_MAP 锚
  +geoset_segments 映射+终止+钉值重钉+语料测试勘正）。test 2712/0+
  evidence_index_format 5/5。CAS 竞速一次（R9 窗 f26b8840 抢先→rebase）。
- 刀 C（glue 域·取证窗）**E-0286** U-NAV 导航残余班（5 job 共享热桥；
  纯取证零写码）/提交 **31d0b030**：U-NAV-2 闭（6f2e4410 直切族第三员
  全尸：清离场旗+写 0x178+屏乐 tag5；callers 三站含 **LMLoad 槽21 覆写
  0x6f2d7860 新行**）；U-NAV-5 闭（LMLoad 槽55 FUN_6f2be0e0 全尸：注册对
  OK→0/Cancel→1 与 E-0102 零冲突+字段域五枚+0x3e29999a 写点）；U-NAV-1
  定谳=SP 布防生态全图（**SP 槽30 thunk 0x6f2d7c90：无档 arm 0x18/有档
  0x19**；ec6b0 组合开关勘误 E-0270④——{0x15,0x16,0x14}=音频 tag 域非
  case dispatch；0x15/0x16 源**负结论**=静态 arm 全集无此二站，候选=
  FUN_6f2e9660 编排回投带〔登记形 EDX {7,1} 小结构非字面 id——0x6f2c8d10
  asm 直证〕）；SP 槽21 0x200→6f2e4580(2) 双路对合）；U-NAV-4 零新取证
  （E-0271③④已闭=消费建模材料齐）。EVIDENCE 282 条+索引头计数同步。
- 新登记未决项：E-0286 未决①（FUN_6f2e9660 回投登记面逐句）②（0x6f2d9430
  空体）③（U-NAV-4 消费建模=写码面）；E-0285 残余维持（趟记录 0x2c 逐
  字段+filter→blend）。
- 验证输出摘要：三轮刀各自 test 全绿（2711/0、2712/0、evidence 5/5）；
  刀 A REPRO 三跑 match；驱动状态=运行中桥热。
- DoD 复核（第 4 轮）：
  - D1：**半绿（推进）**——U-NAV-1/2/5 闭+E-0286 在档；全绿前置仍=
    21/22/23 slot55 对表+16 外域链裁决。
  - D2：**半绿（大推进）**——PTYP→mode 定谳+消费勘正；残余=趟记录
    0x2c 逐字段+filter→blend（候选=FUN_6f12cf20+doc 材质子结构装载写方）。
  - D3：半绿（无新面；Options 初值装载域+E-0272③④⑤沿留）。
  - D4：**半绿（推进）**——全屏导航 e2e 三链+REPRO match 9dc191fc 新基线。
  - D5：绿（E-0285 刀四+E-0286 两级制+索引计数同步+格式回归 5/5）。
  - D6：待外部。
- 下一轮建议领面（第 5 轮）：①21/22/23（TeamColorMenu/LoadingPlayerSlot/
  MinimapImage）slot55 对表取证（D1 全绿最后前置）；②E-0285 残余小批
  （FUN_6f12cf20 全尸+doc 材质子结构装载写方→趟记录 0x2c 逐字段+filter→
  blend）；③U-NAV-4 消费建模写码窗（CLoading 帧泵+预算 tick，材料=
  E-0271③④）；④Options 初值装载域消费（E-0127/E-0184）+E-0272③④⑤。

## 第 5 轮（2026-11-19）

- 冷启动：哨兵 STALE（历史树形）→sentinel --fix 零损复位；驱动运行中桥热。
- 刀 A（glue 域·取证窗）**E-0287** 三屏 slot55 对表班（3 job；batch 空体
  负观察+procedure_pseudo_code 单体配方）/提交 **5f3d2e8a**：21/22/23
  vtable 头 read_bytes→槽3/槽55 指针与 E-0102 表**全对合**；21=FUN_6f290fb0
  子面板构建（+0x238 主对象+float 域组+FUN_6f0bf290(5,this,1) 通道注册
  =direct(5) 直证+零名绑定；槽3 转发 FUN_6f296640）；22=FUN_6f2bda00 四
  子帧零注册（e0064 在库互证）；23=FUN_6f290200 空桩返 1。
- 刀 B（glue 域·写码窗）**D1 全绿收口**/提交 **eee4c907**（纯消费 E-0287）：
  ScreenDisposition 增 Slot55Verified 变体+21/22/23 改判（EvidencePending
  Slot55 退役）+矩阵测试强化（slot55 VA 对合+注册面断言）。test 2712/0。
  **D1 首次全绿**（24 屏矩阵零待取证残留；16=待外部位合法保留）。
- 刀 C（render 域·取证窗）**E-0288** 趟容器原语族小批（1 job 单体配方）/
  提交 **07055668**：FUN_6f12cf20/cfb0/cea0=Tempest 泛型内联容器拷贝族
  （cap/count/ptr+内联 5+Ordinal_405/403；C2Vector 8B/C3Vector 0xc/u16）；
  趟记录 0x2c 头三槽=C2Vector 容器头定谳+零拷贝共享门；+0x14..+0x20 逐
  字段收窄至 doc 装载侧候选；cf20 callers 五站。
- 新登记未决项：E-0287①（FUN_6f296640 转发体语义归 TeamSetup 扩屏窗）
  ②（三屏 builder 面按需）；E-0288①②③（趟字段 doc 侧候选/blend 绑定
  带/四邻站）。
- 验证输出摘要：三刀各自触及面绿（closure 8/8、evidence 5/5、全量 2712/0）；
  CAS 竞速两次（melee R9/R10）rebase 零冲突消化。
- DoD 复核（第 5 轮）：
  - D1：**绿（首次）**——24 屏处置矩阵单一源+机械验面零待取证残留；
    16=待外部位（D1 口径合法态）。
  - D2：半绿——趟容器头定谳；残余=趟 +0x14..+0x20 逐字段（doc 装载侧
    候选）+filter→blend。
  - D3：半绿（无新面）。
  - D4：半绿（第 4 轮 e2e 三链+REPRO 维持）。
  - D5：绿（E-0287/0288 两级制+索引 284 条+格式 5/5）。
  - D6：待外部。
- 下一轮建议领面（第 6 轮）：①U-NAV-4 消费建模写码窗（CLoading 帧泵+
  预算 tick，材料=E-0271③④全量在库——D1 后最高价值消费刀）；②E-0285
  残余续挖（doc 材质子结构装载侧整体构造→趟字段+blend）；③Options 初值
  装载域消费（E-0127/E-0184）+E-0272③④⑤；④D6 验收材料包编制。

## 第 6 轮（2026-11-19）

- 冷启动：哨兵 STALE×2（历史树形）→--fix 零损复位。
- 刀 A（glue 域·写码窗）**U-NAV-4 消费建模**/提交 **861f5260**（纯消费
  E-0271③④+E-0238⑦）：`glue/loadingpump.rs` 新模块——CLoading 装载帧泵
  执行面：case0 增量装载队列（2 的幂扩容机械）/case1 预算消费三分支
  （+0x168==4 早退/装载中 remaining>0 等待/**耗尽或会话完=无条件满标度
  直投**+完成体=case1 路双投机械形——建模期一次返工：误把直投放入装载
  门，测试 ④ 分支暴露后按证据原文修正）/case2 完成体（拆 timer+装载门
  复投+完成通知）+槽55 预算算式 `clamp(Σ(len×0.1)+3.0, ≤300)`。
  test 2716/0（lib +3：算式钉值/队列扩容/三分支）。
- 盘面（零刀）：E-0272 残余定性复核——未决①=偏好→控件初值装载域
  （E-0064 槽11 锚=「Options 状态机+FUN_6f023e00 偏好读」；查库
  FUN_6f023e00 八 raw 均引用-only **全尸零在库=真取证空洞**）；③④⑤
  （EscMenuBackdrop/Confirm+0x194/DialogButton kind）沿留。
- DoD 复核（第 6 轮）：D1 绿（维持）；D2 半绿（E-0288 后残余=趟字段
  doc 侧+blend）；**D3 半绿（U-NAV-4 闭后 Options 初值域=最后主面）**；
  D4 半绿；D5 绿；D6 待外部。
- 下一轮建议领面（第 7 轮）：①Options 初值装载域取证窗（FUN_6f023e00
  全尸+Options 槽11 覆写体+控件域 +0x224..+0x254 写站扫描——D3 收口
  主刀）；②E-0285 残余续挖（doc 材质子结构装载侧）；③D6 验收材料包。

## 第 7 轮（2026-11-19）

- 冷启动：哨兵 STALE→--fix；驱动运行中桥热。
- 刀 A（glue 域·取证窗）**E-0289** Options 初值装载域取证班（2 job 单体
  配方）/提交 **d674ad72**：6f023e00=CPreferencesWar3 单例惰性初始化（99
  callers 全域前置）；Options 槽11 0x6f298040=+0x168 三态声卡族状态机
  （case2 含偏好写 0x17+列表选择——非装载主体）；**槽55 0x6f2902c0 850B
  全尸**=三组子帧带构造全表+E-0102 [3] 注册对直证+FUN_6f0e2da0 40B 显示
  配置快照；**FUN_6f295030=偏好→控件初值装载主体（E-0272 未决①闭）**
  ——逐 id 全表（滑条 {0x27,0x29,5,0x1b,0x1d} abs 形/复选 15 域翻转门
  （仅翻转发音频 FUN_6f0ac320）/列表 10/文本 0x2f/四联音量 {0..3}/尾六
  虚调 vt+0x10c 写槽）与 OK 11 对表双向互证；FUN_6f299570=档案行装载
  （2 的幂 cap 0x40+>0x16 行名截断）；e0272.md 未决①销案注记。
- 刀 B（glue 域·写码窗）**E-0289 消费刀**/提交 **e7d00ad4**（纯消费零新
  job）：opttabs 增 `OptionsPrefsInit` 装载模型——OPTIONS_INIT_SEQUENCE
  **32 序点按原体序单表**（PrefsInitKind 四类：滑条 abs/复选翻转门/列表/
  文本+四联音量）+OPTIONS_INIT_VT10C_SLOTS 尾五槽+`apply_options_prefs_
  init` 执行序+锚两枚；测试 +2（表域计数 5/15/10+OK 11 对装载侧互证断言
  +执行门：缺省全 Matched/翻转门两态/abs/尾五槽）。test 2718/0。
- DoD 复核（第 7 轮）：D1 绿；D2 半绿；**D3 大推进**（Options 初值装载域
  取证+消费双闭——余=E-0272③④⑤ 弹窗小体三枚）；D4 半绿；D5 绿（EVIDENCE
  285 条）；D6 待外部。
- 下一轮建议领面（第 8 轮）：①E-0272③④⑤ 弹窗小体批（EscMenuBackdrop
  宿主字段/Confirm+0x194 初值写站/DialogButton 三键↔kind——D3 收口）；
  ②E-0285 残余续挖（doc 材质子结构装载侧→趟字段+blend）；③D6 验收材料
  包编制（headless 对拍清单+差异报告+真机项清单）。

## 第 8 轮（2026-11-19）

- 冷启动：哨兵 STALE→--fix；驱动运行中桥热。
- 刀 A（glue 域·文档刀）**E-0272 沿留清单勘正**/提交 **5c7ad8ed**：③=已闭
  （E-0167⑥ 共享帧双宿主）④=负结论定谳（ctor 清零+零写维持）⑤=值域闭+
  逐钮绑定改判归 E-0178 装配域——**弹窗域未决全部收口，D3 判定面清零**。
- 刀 B（render 域·取证窗）**E-0290** filter→材质域写方定谳班（1 job 单体
  配方）/提交 **0a23ebaf**：FUN_6f1263c0=HMATERIAL/CMaterial 材质件创建体
  （callers=注册站 6f12a6a0 唯一）——**filter_mode 剥 bit0 直写属性对象
  +0x4（E-0274 未决②「filter→blend 映射写方」锚定：无查表直通，菜单语料
  剥位域 {0,2,4}⊂E-0234 设备六档；PRE2 两值先例同构）+bit0 分立旗
  [8]|=1**；注册站体级（id 表 2 的幂数组族 {+0x28..+0x34}+0xff 字节表
  {+0x48..+0x54}+HGEOSET 尾）；doc 趟记录 0x2c=HMATERIALDATA 七域对象族
  （非 LAYS 0x48 直拷）。CAS 竞速一次 rebase 消化。
- DoD 复核（第 8 轮）：D1 绿；D2 半绿大推进（filter→blend 写方锚定；
  残=提交站消费形状+趟四域对接序两小面）；**D3 绿**（弹窗域收口）；**D4
  绿**（第 4 轮专项三链+矩阵终验+REPRO match 已闭合）；D5 绿（EVIDENCE
  286 条）；D6 待外部。
- 下一轮建议领面（第 9 轮）：①D2 收口批（提交站 FUN_6f1375c0 族复读——
  属性对象 +0x4 消费形状+趟四域对接序）；②E-0290 消费刀（filter 剥位
  直写+bit0 旗落 submitband/drawpass）；③D6 验收材料包编制。

## 第 9 轮（2026-11-19）

- 冷启动：哨兵 STALE→--fix；驱动运行中桥热。
- 刀 A（render 域·判读刀）**E-0290 增补**/提交 **0a0fab6b**（零新 job——
  e0265n raw 直读）：FUN_6f1375c0 提交收集站趟环——趟记录 0x2c 步互证+
  首域=帧字节门数组+q1 繁路 0x14 排序记录五域+0x24 步 uv/色算带；D2
  残余收窄。
- 刀 B（render 域·取证窗）**E-0291** flush/walker/批式三体班（2 job）/
  提交 **7d6be922**：flush 0x6f139800=六行薄编排；**q2 walker 0x6f138210
  =qsort 后按记录[0]类型码 {0..5} 六类绘制分发**；**批式 0x6f13a390=趟→
  段消费链全闭环**（趟 0x2c 环→6f137bd0 读出→**6f13ac00 趟设置站**→
  段环 {+0xc8/+0xcc 与 E-0285 段写方域完全互证}→槽29 提交）——
  **D2 判绿**（三残余全锚：run mode=E-0285 刀四/趟 0x2c=容器头+步长+
  首域+HMATERIALDATA 对接候选/filter→blend=E-0290 写方+本档消费链；
  6f13ac00 细体=深度语义注记沿留不阻塞装配）。
- DoD 复核（第 9 轮）：**D1..D5 全绿（首次）**——D1 矩阵零残留/D2 消费
  链闭环/D3 弹窗域收口/D4 专项闭合+REPRO/D5 287 条两级制；D6 待外部。
- 下一轮：D6 验收材料包编制（headless 对拍清单+差异报告+真机项清单）→
  停轮报验收。

## 第 10 轮（2026-11-19）——D6 材料包编制+停轮报验收

- 刀 A（交付刀·纯文档）**D6 验收材料包**/提交（见哈希）：
  `evidence/harness/menu-acceptance-20261119.md`——①headless 对拍清单
  九面（含全屏导航 e2e 三链/24 屏矩阵/PTYP→mode/Options 初值/REPRO
  9dc191fc/证据账目 287 条）；②差异报告七项（深度语义注记逐项有档）；
  ③真机项清单四项（K2 帧面他机/真机 bin 差异/运行期⑤⑥⑦/偏好往返用户
  手动）；④验收判定口径（D1..D5 全绿 2026-11-19 第 9 轮首次；宣告完成
  前置=真机项 1/2 回绿）。
- **停轮报验收**：判停条件达成——D1..D5 全绿（第 9 轮）+D6 材料包就绪
  （本轮，交用户）。真机项执行时序归用户裁决。
- 会话统计（第 4-10 轮）：约 20 刀落 main（d226b48f…本轮）；取证班六班
  （E-0285e/E-0286/E-0287/E-0288/E-0289/E-0290/E-0291）；消费刀六刀
  （D4 专项/D1 收口/U-NAV-4/E-0289 消费/E-0285 刀四勘正/文档勘正两枚）；
  CAS 竞速七次全 rebase 零冲突消化；驱动停摆恢复实录（warm+队列清空+
  e0285e 残骸重投配方）入档。

## 锁屏验证批（2026-11-19，用户授权「锁屏的可以验证」）

- 实验一 **War3.exe 菜单状态机探针对拍 7/7 链通过**（instA 隔离副本+
  只读探针+PostMessage 键；零注入零写零终止；外部 taskkill 收进程）：
  含 **D4 e2e 第一链真机坐实**（SP 点击 ViewReplay：+0x2c0 点击前 0→
  点击后 0xd→~1s→SetScreen(13)）+VR/SP 退场链+CustomCampaignMenu 意外
  收获。新观察登记：MM 返回后焦点停 CustomCampaignButton（复位语义=
  后续取证面）。产物 experiments/menu-parity-lockscreen-20261119.jsonl
  （b89bdc46…）+supplement（145daca9…）+记录档。
- 实验二 **menu_preview 渲染确定**（窗口路径 WARP：--frames 1 双跑首帧
  sha256 全同 9e4418…；60 跑首跑差异=dump 时机抖动已知形；headless
  结构序同构真机）。
- **D6 状态更新**：真机项 1 探针面✓（帧面仍他机）/项 2 本机✓（vs 原版
  帧位级随帧面归他机）——验收包两行已更新。帧面（K2 DDA）锁屏不可行，
  解锁后或他机执行=最终完成宣告的最后一环。

## K2 帧面批·解锁窗口（2026-11-19 用户令「已经解锁了」）

- 4 跑（≤5 纪律）：跑 1-3=recorder 盲按场景（焦点起点逐跑漂移定谳：
  LocalAreaNetworkButton/SinglePlayerButton 起点方差=11-12 candidate
  disclaimers 根因坐实；跑 1 三互异=窗口遮挡嫌疑机械事实；最小化拒录
  防御实测正确）；**跑 4=并行法正解**（recorder 纯录+探针闭环导航）：
  **D4 全链帧面捕获成功**（MM→SP→ViewReplay：+0x2c0=13→屏 13 达成；
  1825 帧/482 互异/20.1s 全程含动画与切屏过渡）。产物
  experiments/k2-frames-20261119/（4 bundle+2 场景，哈希在档）。
- **D6 真机项 1 帧面状态=D4 链已采双证据**；15 屏全量=后续批并行法
  （工具配方齐备）；位级对拍归 K2 §6 口径标定后。differ schema 兼容
  （environment 字段）=后续小刀。验收包已更新。

## 三任务收尾批（2026-11-19 用户令「1,2,3都做完」）

- **任务 1（15 屏帧面）完成**：批 B（War3 单跑+探针导航+recorder 后起
  串采——批 A 时序 bug 修正：recorder 先于 War3=窗口找不到退 3）5/5+
  批 C（**LAN 路真机打通**：LocalAreaNetworkButton→2.0s→屏 8 LMJoin
  帧面 835 帧——E-0271 LAN 链无网真机坐实；BN 探路 tab 未中不追）。
  **可达集 9 屏全采**（2/3/4/5/6/7/8/13/14，探针联判 9/9）；不可达集
  逐屏注记（0 瞬时/1,12 对局/9,10 LAN 子路/11,15 网络/16-23 模态）。
- **任务 2（口径标定+差异报告）完成**：跨跑方差实测（skirmish 同屏
  r1/r2 坍缩 **2 vs 153** 态+PCM 全互异）——**逐帧位级对拍按设计不可行
  （原版自身跨跑即异）定谳**；正式口径三件套=探针状态序+坍缩视觉态
  特征（静态 {2,3,6}/动画 {55,69,203,482} 数量级）+EVENTS 序。differ
  environment 报错=旧 exe 未带 harness feature（非 schema bug）。
  差异报告=experiments/k2-frames-20261119-batchBC.md（含 Logo 面勘误：
  e0166/E-0134 §③ 在库，E-0233「未纳入」注记过时）。
- **任务 3（装配消费刀）完成**：bf63905a——assemble_model_art 公共路+
  CornerModelAssembly+window 角层绘制段（E-0277 C 级序）；冒烟 TopLeft
  79 geosets/9tex 零失败+TopRight 57/7；2735/0。
- 验收包真机项 1 更新为完成态（口径=特征级三件套）。今日 War3 累计
  跑数 ~18（跨批含冷却）；批间零残留核查通过。

## 第 11 轮（2026-11-19，w30 菜单还原续驱窗——审计报告消费轮）

- 冷启动：主树哨兵 clean（他窗 _probe_b806b4b.py 未跟踪不碰）；建
  `../war3rs-w30`（--detach@142268a2）+testdata Junction+独立 target。
- 刀 1+3（render 域·写码窗）**ModelMesh 段表接线+四元数公式**/提交
  **0db6aa3c**（纯消费零新 job；raw ao/ap 直读解 ABI）：
  - ModelMesh::build 改经 drawpass::geoset_segments 单一源（E-0285e
    PTYP→mode+模合并+G1/G2）——**勘正旧「PTYP=4 条带滑窗展开」工程承载**
    （背景/角层几何形变直接根因：旧径 3(n−2) 索引）；GL 族分解（TRI
    floor/STRIP 绕序翻转/FAN 扇出）+线族计数跳过；uv 槽=层 uvSlot 域
    （E-0274⑤⑦：-1 无流/越界拒绝计数/有效槽选集）。
  - quat_slerp 对齐 FUN_6f883ca0（阈值 **0.9** 勘正 0.9995+raw dot 分支域
    +2⁻²¹ 守卫拷 a〔raw 体直证勘正摘要「拷 b」〕+nlerp 无翻转）；
    quat_squad=fa0（r1=slerp(a.outTan,b.inTan)/r2=slerp(a.values,b.
    values)/终=slerp(r2,r1,2t(1−t))——b40 实参+vec3 核 3c0 同构 ABI+端点
    连续性三重自洽）；quat_eval lt 分派（0=A/1=slerp/2=squad/3·>3 空桩
    ——语料 KGRT lt∈{1,2} 零 lt3）。
  - 验证：model_mesh_segments_e0285 新测 4+1（菜单 8 模型真档锚=索引词数
    无放大+uv 怪癖+GL 分解+logo 结构锚）；anima 位级 4；全量 2660/0。
- 刀 2+4+5（menuflow 域·写码窗）**Options 初值装配接线+选择面真值化+
  Logo 装配链**/提交 **c8b1106e**（纯消费零新 job）：
  - Options 屏 3 槽55 构建尾=apply_options_prefs_init（E-0289⑤
    FUN_6f295030 消费端）——ok_values 单一源落偏好初值（38 事件结构化
    行）；CLoading 泵=阻塞登记（无真实装载任务生产方）。
  - atlas emit_frame 选择先于出字+provider 文件声明（语料全注册键名→
    DefaultFallback=原版 FRIZQT 父链默认档一致；**判读=glue 带中文文本
    （dfst）差异属安装环/串源域未接线非选择链缺口**）。
  - MainMenuLogo_V1 版本化键→war3skins→.mdx 变体→4 顶点 quad 结构门
    （**新语料事实：生效档 MainMenu.fdf L13 BackgroundArt 注释化——
    勘正 e0124 基档口径**）；绘制沿留=CSpriteUber 几何比例（E-0134 未决
    族）结构化行。
  - 验证：game_client_menu e2e +3；全量 default 2663/0+fontraster 2686/0。
- DoD 复核（第 11 轮）：
  - D1 绿（维持）；D2 **推进**（几何真实提交路径闭合——用户可见背景/
    角层形变主根因修复；角层/Logo 像素装配仍待 blend+几何比例）；D3
    **推进**（Options 初值生产接线闭环）；D4 半绿（REPRO 待本轮重跑刷新
    基线）；D5 绿（消费注记 e0285 二/e0235 三/e0289 二/e0275 二/e0233 三
    +索引五行联动+格式 5/5）；D6 待外部（维持）。
- 下一轮建议：①E-0134 CSpriteUber 模型几何比例取证（Logo 绘制解锁+
  角层相机链同域）；②glue 带安装环+串源取证（菜单中文文本面=dfst 差异
  主根）；③趟字段 doc 侧对接（E-0290/0291 残余→blend）；④材质透明
  apply 终形。

## 第 12 轮（2026-11-19，w30 续——材质透明+三态色两刀+取证子任务）

- 刀 6（render 域·写码窗）**材质透明 GPU 通道**/提交 **41475ed2**
  （纯消费零新 job；E-0290①×E-0234 m2/m3）：
  - MeshPart.filter_mode 层0 透传；逐混合档管线（剥位值→
    blend_pair_e0234 六表对→wgpu BlendFactor）+alpha_test_ref_e0234
    （glAlphaFunc GL_GREATER 同门 discard）+逐档 uniform alpha_ref；
  - 片元 alpha=纹理 alpha（旧 alpha=1.0 勘正）；域外档/多实例段 alpha
    注记如实；
  - 验证：menu8 真档锚剥位域 ⊆{0,2,4}；全量 2665/0+fontraster 2688/0。
- 刀 7（menuflow+atlas·写码窗）**三态色运行链**/提交 **a852549b**
  （纯消费零新 job；E-0275⑤）：
  - FontHighlight/DisabledColor 解析+select_state_color 真值表出字侧
    选色（域A HOVER=本帧或祖先父链/PRESSED 瞬态；ARGB 往返量化）；
  - feed_move 悬停跟踪（ENTER/LEAVE 行+refresh）+update_pressed；
  - **语料判读**：菜单 TEXT 全声明 hilite/disabled 无 0x200 ⇒ 悬停不
    触发（原版一致）·按压高亮白；**菜单 FDF=zh-CN 中文直告**（"单人
    模式"等——glue 串源面收窄）；中文字形 FRIZQT 缺字=安装环覆写面。
  - 验证：press_highlight_corpus_selection（按压高亮≥1+变色对拍）+
    e2e 行；全量 2665/0+fontraster 2689/0。
- 取证子任务（后台代理）：E-0293（CSpriteUber MDL 几何——Logo 绘制
  解锁）+E-0294（glue 安装环键名表+串源/dfst 覆盖环）投递中——完成
  后消费归第 13 轮。
- 刀 8（render+menuflow·写码窗）**背景相机键轨逐帧采样**/提交
  **1b200f78**（纯消费零新 job；E-0276 相机面）：set_camera 逐档 uniform
  重写+window 每帧 animated_from(CAMS[0], t)——背景静态相机→键轨动画
  （原版缓动视差）；语料锚=MainMenu3d lt1×13+lt3×32/_exp lt1×14×2/
  角层零相机断言。全量 2667/0。
- DoD 复核（第 12 轮）：D2 **再推进**（blend GPU 通道消费——背景
  透明面）；D3 **再推进**（悬停/按压三态）；D1/D4/D5 维持；D6 待外部。

## 第 13 轮前半（2026-11-19，w30 续二——版本串帧+取证在途）

- 刀 9（menuflow·写码窗）**MainMenu 版本串帧出字**/提交 **059919f3**
  （纯消费零新 job；E-0166④）：代码建 CTextFrame@+0x24c——文本
  "1.27.0.52240"（日期戳=死参）+九宫槽 8 BOTTOMRIGHT 锚 x=−0.0082+
  FRIZQT@0.015 父链缺省+右对齐+ctor 白；VERSION-EMIT 结构化行。
  e2e menu_version_text_frame（12 字符/791.8/15px 钉值）。全量 2667/0+
  fontraster 2692/0。REPRO 新基线 6b8a0180。
- 取证子任务（后台代理）：E-0293（a/b 两 job 已落盘）+E-0294（a/b/c
  三 job 已落盘）——判读/登记中；产物在 w30 工作树未提交（代理归属，
  本窗不碰）。

## 第 13 轮后半（2026-11-19，w30 续三——取证回库消费+版本帧+角层正交）

- 取证回库：**E-0293**（CSpriteUber 几何——SPLAT 域勘正+**帧矩形正交
  投影公式定谳** FUN_6f190000：中心±半宽高/z∈[−500,+500]/视图平移=
  锚点−中心）+**E-0294**（安装环八站静态形——「13 连站」勘正；键名表
  勘正=FontColor 三色族；串源链 FUN_6f2a2540 产串+GlobalStrings.fdf
  zh-CN 语料锚）/提交 **99d4debe**（agent 子任务；5 job/33+30 断言双跑
  同哈希/索引 290 条）。
- 刀 9（menuflow）**版本串帧出字**/提交 **059919f3**（E-0166④）：
  "1.27.0.52240"+九宫槽 8 BOTTOMRIGHT+FRIZQT@0.015+右对齐。
- 刀 10（render+menuflow）**角层 band 正交**/提交 **ebb4af82**
  （E-0233①收口×E-0216④×E-0293②）：ortho_e0233 转录+固定透视相机
  退役——语料域锚=角层模型 x/y∈[0,1] 归一化+z∈(498)⊂[0,500]+零相机
  identity；**槽55 负结论**（CMainMenu 槽55 零 SetFont——e166a raw
  直读）。
- **沿留升级为精确问句**：FDF 帧中文字形的 dfst 覆写生产方——静态链
  全负（装配带零 war3skins/槽55 零 SetFont/环=code-built 站表/运行期
  钩零安装方）⇒ 候选收窄至：安装环站表内容（0x6c 步帧指针的填充方）
  或 repack 插件面（E-0275③ 已裁不作为还原依据——**语料=repack 本地
  化 FDF 与零售链的张力=待用户/域裁决**，登记不猜）；Logo 帧矩形源
  （单锚零宽高——正交公式已定谳待此输入）；背景正交×相机复合
  （FUN_6f0e7340/70a0 取值体）。
- DoD：D2 **再推进**（角层正交+blend）；D3 维持；D1/D4/D5 绿维持
  （索引 290）；REPRO 新基线 f004c0a0。

## 第 14 轮（2026-11-19，w30 续四——基准裁决+CJK 字体接管）

- **用户基准裁决**：「跟随本机实测行为」——本安装运行期字体钩就字体面
  =还原依据（E-0275③ 该面按令改判；裁定自洽性=语料 FDF 即 repack
  本地化）。
- 刀 11（menuflow+atlas·写码窗）**FDF 帧中文字体接管到 dfst**/提交
  **61ccc79d**（纯消费零新 job）：
  - FontRuntime.cjk_cache（dfst 尺寸锚 6221576B+CJK 探针）；
  - 双 face **共享图集**（键 bit31 tagging）+FaceView 帧级路由；
  - 接管门=装配带 DAT_6fbb9ca8 字体名覆写死支的运行期真值——帧名
    miss→dfst（语料 MasterFont 族全中）；名缺席=父链 FRIZQT（版本帧
    不变）；font-hooked=N 计数。
  - **菜单中文文字面就此闭合**（dfst 字形出字——用户可见主项）。
  - 验收：e2e menu_cjk_font_takeover；全量 2669/0+2695/0。
- REPRO 新基线 c320b1ed；打包 exe 冒烟核对 CJK-FACE ok+font-hooked=8。
- DoD：D2/D3 维持；**用户可见主项（背景几何/透明/中文文字/角层正交/
  相机动画/版本帧/悬停按压）全部落证据域**；沿留=Logo 帧矩形源/背景
  正交×相机复合/控件使能域/CLoading。

## 第 15 轮（2026-11-19，w30 续五——Logo 帧矩形源判读收窄）

- 刀 12（判读刀·零新 job 直读 raw）/提交 **c302fd6c**：
  - vt+0xe8 槽体 FUN_6f0a38c0 全尸（e134c）：**零帧矩形写**——安装不设
    尺寸（勘正「内容安装设帧尺寸」假设）；
  - 槽55 Logo 站序（e166a ASM）：查名→"%s_V%d" 格式化→FUN_6f324ad0→
    vt+0xe8——亦零尺寸写；
  - **rect 传入链定谳**：FUN_6f190000 视口=槽11 param_3=渲染期帧矩形
    （E-0216④ 层回调 `(*(node+0x34))(rect,…)` 调用点×E-0216⑤ 层插入
    缺省宿主矩形 DAT_6f964260）——单锚零宽高帧的非零 rect 生产方=
    渲染走查链+缺省表；**残余向量一 job 可闭**（read_bytes
    DAT_6f964260+FUN_6f099210 体）；
  - 坐标系合流：精灵内容=帧矩形归一化域（角层域锚互证刀10 同构）。
- 下一轮入口：①残余 job（DAT_6f964260+FUN_6f099210）→Logo 像素绘制
  终结；②背景正交×相机复合（FUN_6f0e7340/70a0）；③控件使能域。

## 第 16 轮（2026-11-19，w31——E-0295 渲染走查帧数据取证班+消费刀）

- 取证班 **E-0295**（14 job a..n 判读追深+在库复读；probe 67/67 双跑同哈希
  b60a010d…）：帧数据结构定谳（[0]=alpha 源勘正 E-0216②「tick」/双矩形草稿
  A@+0x08·B@+0x18=槽11 param_3/层回调 rect 零消费）；**DAT_6f964260={0,0,1,1}**
  层缺省宿主矩形字节锚；布局尺寸缺省=因子 0（E-0140 未决闭）⇒ **Logo 帧树
  rect 静态退化——E-0293「帧矩形视口直接接线」解锁判定勘正**；可见 Logo=
  菜单模型带条目（0x3c 条目布局+FUN_6f12f0a0 拷 3×4 basis；basis 安装端
  写方=未决①=Logo 像素绘制新前置）；**背景相机支=FUN_6f76f9b0→190160→210
  =透视（FUN_6f0d31d0 构造器公式转录）——任务队列 2「背景切正交」前提
  勘正撤回**（w30 透视承载方向正确；fov 修正式精确对齐=未决③）；
  +0x140=相机对象（写方 FUN_6f0a2570/装载门 FUN_6f185810=CAMS 带——
  E-0293 未决①闭）；投影/基A 取值体标签勘正（E-0268 对合）。
- 消费刀（纯消费零新 job）：LAYER_DEFAULT_HOST_RECT_E0295 字节锚常量+
  角层 ortho 接线+CORNER-ORTHO 行注记；perspective_e0295 公式转录（未接线
  =+0x114 fov 域单位未证）；LOGO-EMIT-SKIP 原因链更新（band-basis-writer-
  pending）+背景透视勘正注记；render_e0295 5 测+game_client_menu 断言联动。
- 下一轮入口：①带条目 basis 写方（CSpawn 表安装端）→Logo 像素绘制终结；
  ②控件使能域（E-0190 门+E-0275 statecolor 已码面）；③+0x108 命中区对象
  创建方（帧树渲染门终判）。

- 续班（同窗）：**E-0296**（5 job）控件使能域前置取证——BN 可用门 FUN_6f029ab0 门胶水 asm 钉定（第二记录/出参 A==0x13）+CD-key 验证数学四原语（值表 25 字符基 5 展开/96 位大数/GF 表 0x2d0B/120 位洗牌）+两表全量字节；转录材料齐（glue/bngate 可写，消费面=BN/Realm 按钮禁用+E-0275 statecolor）；保真未决=FUN_6f054500 源窗 asm 复核+本机门值独立 oracle（候选=用户实测原版 BN 按钮态）。probe 24/24 双跑同哈希。

- 消费刀二（同窗续班）：**E-0296 消费**——glue/bngate.rs asm 级转录（GF 表
  720B raw 程序化生成+逐字节校验）+**语料门值定谳：font.exp 第二记录
  outA=0x13 ⇒ 本语料 BN/Realm 按钮禁用**（gid=0x10 互证门输入=第二记录）；
  menuflow 接线=BN-GATE 装配行+候选 enabled+悬停/按压/点击三面拒绝；
  glue_bngate_e0296 8/8+game_client_menu 9/9（BattleNetButton 带实测定标
  y∈[195,215]）+全量 275 套件 2764/0。沿留=禁用色视觉面（E-0275 statecolor
  已码，逐控件色覆盖接线）。

## 第 17 轮（2026-11-19，w32——禁用视觉面+带安装端取证）

- 刀 A（纯消费）**BN/Realm 禁用视觉面**/提交 509a342c：E-0209② 四态背板换绑（control_state_backdrop+walk_screen_with_state——RealmButton 禁用贴图组语料锚）+E-0275⑤ 文字灰化（域A ACTIVE 清）+BN 门计算前移；frameui_e0216 6/6+game_client_menu 9/9+全量 275 套件 2765/0。
- 刀 B 首刀 **E-0297**（1 job）：带双走查器+CSpawn 动态带+装载回调 basis=恒等×scale 旗+**Logo 三变体局部域±0.11+骨零轨**⇒Logo 定位=带渲染投影组合（相机支 FUN_6f190160 先行）；下一向量=相机采样落屏计算+FUN_6f7625e0 逐句。

## 第 18 轮（2026-11-19，w34——E-0297 续班取证批·带投影组合面）

- 取证批 **E-0297 增补**（5 job b/c/f/g/h + 收编 w32 遗留 3 raw〔entryregistrar/loaderhost/singleroot，job 定义自 raw 内嵌 calls 重建〕）/提交 **0e3242bd**（CAS 两竞速 rebase 落）：
  - **未决① 闭**：FUN_6f7625e0 全尸=0x3c 条目注册器（{柄/basis 12f/presence+0x34/flags+0x38〔bit1=scale·bit0∧2=渲染门〕}+空槽复用+granularity 生长）；
  - **未决③ 闭**：FUN_6f76c710 asm 全解——**条目定位=模型 basis（vt+0x38 3×3）‖装载记录平移 3 dword（落 basis 末三槽）**+scale 旗（|scale−1|≥2^-20）；
  - **未决② 半闭**：FUN_6f76f9b0 asm（相机槽 **7/8**〔勘误 E-0276⑤「槽3」〕+ECX=相机记录+槽11 序=装透视→驱动〔非绘制〕→态清→spawn 环）；FUN_6f139190 渲染体零投影安装——**渲染唯一在槽12 走查、投影=槽11 先装**；残余=MDLX 入带通道；
  - **E-0295 未决④ 闭**：FUN_6f0d31d0 asm+三常量字节锚（0.5/1.0/−2.0）——tan 公式位级（m[5]=1/tan(fov·0.5/√(aspect²+1))、m[0]=1/(t·aspect)、m[10]/m[14]）；
  - E-0295 未决③ 收窄：FUN_6f19b660 相机记录拷贝算子（+0x114 写方唯一相机带）+FUN_6f837ce0 CAMS 处理器（0xd4 节点带）——转换站 0x6f136250/6f13ef60 残余；
  - 勘误：E-0276 残项② 标签作废（FUN_6f1991a0=spawn 步进环）；E-0233①「else 支」勘误候选（'MRF'=独立臂）；
  - **'SPN' 七臂魔数语料零命中**（UI 域 2244 档负观察，probe_e0297_spnscan.py 双跑同哈希）。
- 验证：evidence_index_format 5/5（三刀各跑）；零 crates 触碰。

## 第 19 轮（2026-11-19，w34——入带通道+帧槽11 终判）

- 取证批 **E-0297 增补二**（6 job i..n）/提交 **62446e62**（CAS 一竞速 rebase 落）：
  - **CSpawnModel 注册表全解**（FUN_6f762cd0 RTTI 定名+FUN_6f75f6d0 ctor〔+0x124=名字非空门〕+FUN_6f7696d0 插入；勘正「内嵌模型」=按名建档）；
  - 相机记录=0x164B 数组族（FUN_6f136250）；FUN_6f13ef60=CRibbonEmitter 同尺寸异类；
  - **帧槽11 FUN_6f0a3680 全解（e277g 复读）**：+0x108==0→整帧渲染中止→支选择→逐内容 FUN_6f0caa90——**Logo 帧路死透定谳**（可见=带条目唯一）；角层满屏帧正交支=w30 正交消费机制级背书；
  - FUN_6f765130 xrefs 20 站归类：BNet 头像四站（%s_portrait+CBattleNetGlueData）+世界 spawn 四站排除。

## 第 20 轮（2026-11-19，w34——xrefs 全谱收口+渲染原语合流）

- 取证批 **E-0297 增补三/四**（6 job o/o2/p/q/r/s）/提交 **e5a02298+b9692871**：
  - xrefs 全 20 站容器归类收口：**ZFog 雾幕站**（FUN_6f2edd80="%s%s"+"ZFog" 串锚+Color 族读链）+16/256 环批装+世界 spawn 族——**菜单带喂入站全谱外**；
  - **渲染原语合流**：FUN_6f0caa90=FUN_6f139860 记录渲染薄壳（帧内容=带条目同原语）；
  - PTR_FUN_6fb662ec=0x6f186a90（tokenizer 完成终化体半读——CModelStatus 族）。
- **消费刀（LOGO-EMIT-SKIP 退役）维持阻塞**：Logo 条目定位值（装载记录平移 3 dword）依赖未决⑤（菜单带 'SPN' 喂入站）——按纪律不猜定位值不接线。
- DoD 复核（第 18-20 轮）：D1/D3/D5 绿维持（索引 294 条+纪律回归 5/5×4）；D2 维持（Logo 未落屏——取证大幅推进但定位值未闭）；D4 未动（REPRO 基线 c320b1ed 沿留）；D6 待外部。
- **下一轮建议**：①FUN_6f186a90 后段逐句+0x6f09c6ea/0x6f0bf37e 邻站（'SPN' 打标站）→未决⑤ 闭→Logo 消费刀；②备选=E-0295 未决②（+0x108 创建方）/w33 小体批/CLoading 装载接线；③运行期 CSpawn 带转储（他机/用户配合口径）可直接钉条目平移值。

## 第 21 轮（2026-11-19，w34 续——打标站双负观察；Logo 阻塞面停追）

- 取证批 **E-0297 增补五**（job e0297t+探针 probe_e0297u_magicscan）/提交 **edfa29c8**：
  - 代码侧负观察：'SPN'/'SPL'/'UBR'/'MRF' 四魔数 mov-imm 形全档零命中（标签非立即数写形）；
  - 语料侧负观察：四档全语料首扇区扫描（18,357 档可读+59 非 zlib 注记）七臂魔数零命中；
  - 生效档字节复核：MainMenu.fdf L12-15 Logo 零 Width/Height（E-0295⑫ 复核成立）；
  - **未决⑤ 残余=寄存器中转写/回调解析体；本窗停止追逐**（四轮未闭），Logo 消费刀维持证据阻塞，转备选面。
- 坑实录：`git rebase | tail` 管道掩盖冲突退出码→冲突态继续 CAS——CAS 守卫（no-op 落原值）零损失拦截；配方=rebase 显式 exit 码+CAS 前核 status。

## 第 22 轮（2026-11-19，w34 续——备选面 w33 小体批三 callee 收口+消费刀）

- 取证 **E-0286 增补 e0286b**（1 job；查库先行=e123a 三壳在库零重投）+消费刀/提交 **429ced3a**（CAS 一竞速 rebase 落）：
  - **Skirmish Cancel=直切族第四员**（FUN_6f2c8cd0 门 +0x1d4&1→FUN_6f2e45e0(4)：目标写 +0x270 异槽+离场旗清+屏乐；case0xe 0x6f2d4200=同族 caller 勘正）；
  - **Campaign BackButton callee 闭**（FUN_6f2ee7a0(-1/-2) 全尸：mode 双站写 glue+0x3d8——-1 不直切+timer tag0x13 延迟路/-2=FUN_6f2e5ca0 直切+屏乐 tag0x11）；
  - 消费：SKIRMISH_CANCEL_CASE+route 屏 5 case0x0c→direct_switch(4)+ext 测试扩展+menuflow page_matrix 断言随证据更新（Cancel→SP）。
- 验证：`war3rs.ps1 test` 277 套件全 ok/0 FAILED/EXIT=0（裸跑原始退出码）+终树触及套件复验（ext 11/11+index 5/5+skirmish 16/16+lib page_matrix 1/1）。
- DoD 复核（第 21-22 轮）：D1 绿再推进（Skirmish Cancel 返回路闭合）；D3 维持；D5 绿（索引 295 条纪律 5/5）；D2 维持（Logo 阻塞登记）；D4 未动；D6 待外部。
- 下一轮建议：①Logo 主线=未决⑤ 残余（回调解析体 FUN_6f1a5f90/6f1a5eb0+寄存器中转写站）或运行期 CSpawn 带转储（他机/用户配合）——公式面（透视/渲染序/条目布局）已全就绪只差定位值；②备选=Campaign -2 支 FUN_6f2e5ca0 内 -1/-2 解析（E-0273 域）/CLoading 装载接线/E-0295 未决②。

## 第 23 轮（2026-11-19，w37 菜单页面完整性收口窗——R1 判读刀+消费刀）

- 冷启动：主树工作区=混龄陈旧检出（10 M 文件盘面字节全部命中历史提交、23 D
  零内容）→`git checkout -- .` 对齐 HEAD（18001406）零损失；哨兵 clean；w32
  prunable 登记 prune；建 `../war3rs-w37`（--detach@18001406）+testdata
  Junction+私有 target。w34 状态核对=已明确阻塞收窗（R18-R22 纯取证零写码、
  Logo 未决⑤停追、无在途菜单文件）——本窗串行前提成立。
- 刀 A（glue 域·判读+写码·零新 job）**E-0289 增补二**：w33 未决①②④三销——
  - 判读（全在库 raw 直读）：槽55 注册段 asm（e0167d `0x6f290b8e..`：九直发
    `MOV ECX,[ESI+字段]×payload`——MusicCheckBox+0x278→6 …TextureQualityMenu
    +0x244→0xe；**ProviderMenu+0x290→0xa=E-0102[3] direct 表外新行**）×
    case 体（e116a：case6/8/0xb=FUN_6f023310(id,控件态) 编辑即应用——
    **E-0120「设备族偏好读」vs E-0121④「写集」冲突裁决归一**；case0xe=
    TextureQualityMenu 档位→{9,10} 派生机械式）×E-0009 注册名表（0x1a=music/
    8=texquality/9=miplevel/10=texcolordepth）三方互证 ⇒ **控件名↔case↔偏好 id
    对表机械闭合**（FUN_6f295030 装载侧逐 id ECX 靶=ABI 隐载未投——三方锚已
    闭合对表，逐靶精化按需）。
  - 消费：`fdf/slot55/tables_options.rs` OPTIONS_TABLE（14 行）+BIND_TABLES
    12→13（Options 鼠标准入=named_pairs_for(3) 14 对）；optsedit 重构
    （OPTIONS_EDIT_DERIVE+texquality_derive+OPTIONS_CLICK_CONTROLS；Pair 载荷
    退役）；EventRuntime::options_control_click（复选点击翻转前置）+dispatch
    臂精化（0x06..0x0c=控件态应用/0x0e=档位派生）；menuflow consume_click
    屏 3 前置接线（编辑通道与坐标命中双入口并存）。
  - 验证：lib **555/0**（optsedit 4 新测+options_table_shape+menuflow
    options_direct_controls_click_hit_mapping）；触及集成套件
    game_client_menu_mouse 9/9+p0_pages 5/5+screenmgr_ext 11/11+
    glue_evtchain 9/9+game_client_menu 6/6；w33 回归基线（options 三测+9 测+
    provenance）全绿。
  - 新登记未决：**E-0289 未决④**=FDF 三面板帧零锚零尺寸（OptionsMenu.fdf
    L100/L270/L505 裸 Frame——原版面板几何=代码侧写入未证）+TEXT 帧
    SoundOptionsTitle w/h=None 断链（原版 TEXT 自适应文本尺寸未建模）⇒面板
    子树真矩形不可解、直发九控件真矩形点击 e2e 阻塞——**归 render 布局窗**
    （frameui 求解器=本窗撞面边界外）；命中组合证与通道双入口已闭。
- 坑实录：①格式串 `{9,10}` 字面量进 assert 消息（旧坑复发，双花括号转义）；
  ②探针测试 `..` 词法折叠把安装根解析到 `crates\`（canonicalize 先行修正）；
  ③FDF 帧名=Frame 行第 2 引号串（`split('"')` 分隔位计档 nth(3)）；④菜单
  控件无前置点击行为（不在行为表=返回 None，勿当断言 Some）。
- DoD 复核（第 23 轮）：D1 绿维持；D3 **再推进**（Options 控件对表+坐标命中
  映射双入口闭——余=面板子树真矩形〔render 布局窗〕+滑条拖动输入面）；
  D2/D4 未动；D5 绿（E-0289 增补二+E-0120/E-0121 增补+索引三行+TRACKS）；
  D6 待外部。
- 下一轮建议：①R2 取证批查库先行收窄后仅剩真空洞投 job（FUN_6f2e9660
  回投带逐句判读 e270e/e215b raw；FUN_6f2d8a60/8790=e0214a；启动体
  FUN_6f2848d0=e0212j——四体可能全在库，真 job 或为零）；②R3 消费刀=
  Campaign BackButton 接线（E-0286b callee 已闭）+装载入口链
  （Skirmish Play→FUN_6f2848d0→SetScreen(1) 建模）。

## 第 24 轮（2026-11-19，w37 续——R2 零 job 判读+R3 消费刀）

- 刀 A（glue+menuflow 域·判读+写码·零新 job）**E-0286 增补四+E-0126 增补**：
  - R2 判读（全在库直读：e270e/e0214a/e0212j/e235f/job-1f94/e59a）：
    - **FUN_6f2e9660 体级全读**：param_4 原样存 mgr+0x1a4（{7,1} 展开不在
      本体）；尾 FUN_6f186520=mgr vt28（FUN_6f0ca310：DAT_6fbba11c=ECX+
      FUN_6f0bd630 全局侵入链登记〔脏链族〕）——**非投递执行** ⇒ E-0286
      未决① 收窄定谳：投递方在媒体完成带（FUN_6f186a90 bit22 门→
      FUN_6f1a5f90/6f1a5eb0→vt+0x5c/0x60）=**E-0297 未决⑤ 同域**（w34
      已停追）——本窗不越域，SP 0x15/0x16 投递源维持候选注记。
    - **FUN_6f2d8790/8a60 孪生同体**（9 参装载原语族+尾会话生成；成 1
      败 0）⇒ E-0126⑦⑧销案。
    - **FUN_6f2848d0 启动体全链**：map 名→在档检查→开档链→
      **FUN_6f2e6520=SetScreen(1)**（平面切屏非直切族）→0x80000 cinematic
      门分岔——Skirmish Play→装载屏真实入口体级闭合。
  - R3 消费：
    - **Campaign BackButton 两跳返回链**：`evtrt::dispatch_campaign_back`
      （case0=mode 域+arm tag0x13；tag0x13 门=拆卸支〔E-0191 −1〕arm 0x15；
      非返回路回落路由）+route 屏 7 case0x15→direct_switch(4)（目标公式
      (教程旗!=0)*2+4，false 支显式）——**Campaign 返回可用 ⛔→✅**。
    - **Skirmish Play→装载屏入口**：route 屏 5 case0x0b→ExtEvent::
      LoadEntryRequested→menuflow pump switch_with_audio(1)+CLoading 懒建
      +队列种子（LOAD_TASK_MAP 单任务承载）——**Loading「正常入口可达」
      ⛔→✅**；预算文本源=地图选择态沿留。
    - e2e：campaign_back_button_two_hop_return（两跳全序）+
      skirmish_play_enters_loading_screen（入口+懒建+种子+完成 tick）。
  - 坑实录：点击批内 dispatch 布防的 timer 在**同批 pump 即到期**（泵
    语义=drain at pump start，非「上一 pump 前已布防」字面）——两跳链在
    单次点击内推进一跳，第二跳需下一泵；测试期望按实况改写（非放宽）。
  - 验证：lib **557/0**（+2 e2e）；触及集成套件复跑绿（见提交）。
  - DoD 复核（第 24 轮）：D1 绿再推进（矩阵 ⛔ 清零三枚：屏 1 入口/屏 5
    Play/屏 7 BackButton）；D3 维持；D5 绿（E-0286④+E-0126 增补+索引两行
    +TRACKS+matrix 三行）；D4 待 R4 刷新；D6 待外部。
- 下一轮（R4 收口）：D4 REPRO 基线刷新（package-milestone 双跑 match 记
  台账）+24 屏逐页矩阵终验+D6 材料包更新（本窗闭环行+剩余外域清单）→
  停轮报验收。

## 第 25 轮（2026-11-19，w37 收口轮——D4 REPRO+矩阵终验+D6 更新→停轮报验收）

- 刀 A（交付刀·文档+打包）**R4 收口**：
  - **D4 REPRO 刷新**：`war3rs.ps1 package-milestone` 双跑 match
    **`f305b5f9f0e267640ede4bf6c4a288191e109d1d5eb1592efc8a3be4b6a16a78`**
    （前基线 c320b1ed〔w30〕→自然更替=他窗 lib 提交入产物非回归）。
  - **24 屏逐页矩阵终验**：全量门 279 套件 2808/0（含
    screen_disposition_matrix_d1+page_matrix 双测面）+本窗三枚 ⛔ 改判
    e2e（campaign_back/skirmish_play/options_direct_controls）在案。
  - **D6 材料包更新**（`evidence/harness/menu-acceptance-20261119.md`）：
    基线行刷新（main 485ac9d6/279 套件 2808）+对拍清单 21..24 四行
    （Options 对表双入口/BackButton 两跳/Play→Loading/⛔ 清零三枚）+
    REPRO 新基线行+差异报告 3/6 勘新（投递源收窄归 E-0297⑤；Logo=
    证据阻塞注记）+新增 8/9 两行（面板真矩形=render 布局窗；地图选择
    态文本源）+第四节 w37 剩余外域清单。
  - 验证：材料包为纯文档刀（无 src 触碰）；打包双跑 EXIT=0×2。
- **w37 会话总结**：三轮五刀落 main（dad9ee16 E-0289②判读+消费 /
  485ac9d6 E-0286④+E-0126⑦⑧判读+消费 / 本收口刀）——w33 七未决中
  ①②③④⑤⑥ 全闭（⑦=LAN 消息族 P3 外域如实登记）；24 屏逐页矩阵 ⛔
  清零三枚（屏 1/5/7）；REPRO 新基线 f305b5f9；E-0289④/E-0286①
  收窄两项新登记（归 render 布局窗/E-0297⑤ 域）。全窗零新 REA job
  （判读全落在库 raw——查库先行纪律全胜）。
- **停轮报验收**：判停条件达成——主线（24 屏逐页 ⛔ 闭环+装载入口链+
  Options 坐标命中）已尽；剩余面全为外域/他域（P3 网络/E-0297⑤ 证据
  阻塞/render 布局窗）如实登记不硬做。D6 材料包就绪交用户；真机项执行
  时序归用户裁决。

## 第 26 轮（2026-11-20，w40 菜单还原总驱动窗——R26 Logo 取证批：完成带后段+SprLinkTable+相机节点读体）

- 冷启动：主树工作区再现混龄陈旧检出（71 项：33 M 盘面字节全部命中历史提交
  〔逐文件 hash-object 对历史 blob 验证〕+38 D 零内容）→`git checkout -- .`
  对齐 HEAD（b195b373）零损失；哨兵 clean；w39 未跟踪计划档保留不碰。
  建 `../war3rs-w40`（--detach@b195b373）+testdata Junction+独立 target。
  建档前核对：worktree list 仅主树（w34..w39 全收窗）、w37 台账末轮=第 25 轮
  停轮报验收——本窗轮次接第 26 轮。
- 查库先行判读（零新 job 直读在库）：job-1f94=FUN_6f186a90 **全尸已在库**
  （R20「体半读」勘正——后段=bit22 门→双虚调）；e124b=FUN_6f765130 七臂
  全尸；e0134③④⑤/e0147①④⑤=slot58 六步/loader 族/版本化名注册表（纯内存
  键）/回调带；e0295d=FUN_6f133600/540；e0297g=FUN_6f837ce0；E-0235㉑=
  终结体 id 表（十类零 CAMS）。
- 取证批 **E-0297 增补六**（5 job v..z）/待提交：
  - **事实⑭**：FUN_6f1a5f90/6f1a5eb0=**SprLinkTable.cpp 孪生惰性 entry
    getter**（44B/哈希键/引用计数——vt+0x5c/0x60 收 link entry 非回调转发，
    R20 尾注记勘正）；**FUN_6f09c6e0=PTR_FUN_6fb662ec 唯一写方**（默认
    FUN_6f186a90+ECX 覆写两用）callers 恰二={Engine.cpp 引擎初始化体,
    帧子系统子初始化}——**全档零运行期覆写站⇒回调覆写假说死透**；
    FUN_6f0bf350=内容刷新 shim（vt+0xf8→完成终化重放→重装 p2=-1）。
  - **事实⑮**：FUN_6f837b10=CAMS 节点读体——**fov/far/near 三 float 自文件
    连读直落节点零换算**；FUN_6f133580 枚举门→FUN_6f132530=节点句柄化
    append（非转换）；FUN_6f136250 callers 恰二=赋值同步壳；FUN_6f19a4c0/
    ac90/130a10 复核；FUN_6f133600/540=纯 getter——**+0x100 记录带
    （0x164 步）真写方未定位，节点 0xd4≠记录 0x164=结构转换体存在**。
  - **未决⑤ 状态**：三假说排除（回调覆写/立即数/档头）+完成带全读零转发；
    残余=tokenizer 请求记录构造端（菜单带请求方=三层 GlueSpriteLayer+
    Logo 槽55"MainMenuLogo_V%d"；版本化名注册表插入函数=E-0147① 沿留）。
    下一向量=①注册表插入函数②tokenizer 0x34B 请求构造③运行期（他机口径
    不变）。
- 坑实录：①procedure_callers 形参=`procedure` 非 `address`（w38 aq 前科复发，
  invalid_request 如实记后修正）；②bash 管道接 python 解析 raw 会因
  structuredContent 形状不稳炸——一律 Write 脚本文件跑；③tmp_dump 子串匹配
  会命中「调用了目标函数的容器体」——按 pseudocode 块标题行定位再取。
- 验证：evidence_index_format 回归绿（见提交）；零 crates 触碰。
- DoD 复核（第 26 轮）：D1 绿维持；D2 维持（Logo 未落屏——⑤/③两阻塞仍在，
  各收窄一轮）；D3/D4/D6 未动；D5 绿（E-0297 增补六+E-0295 注记二+索引
  两行）。
- 下一轮建议：①继续 ⑤=版本化名注册表插入函数（E-0147① 沿留未决——查库
  e146a 五 wrapper callers 或投小批）+⑥=+0x100 记录带写方（转换体）——
  两闭则 Logo 消费刀解锁（公式面全就绪）；②若 ⑤/⑥ 仍未闭且连续两轮无
  进展，按停止条件评估转 D6 收口报验收。

- **窗号勘正（R26 尾）**：本轮中途发现他窗会话与本窗共用 `../war3rs-w40`
  （其提交 e95861c5「w40 R1」E-0235 增补在我轮中落同 worktree；两刀互零卷入
  核实：e95861c5 22 文件全 e235bb..bi、cb91e62b 14 文件全本窗）——本窗即迁
  `../war3rs-w42`（--detach@498f7e92，w41 亦被他窗 E-0299 占用）；台账后续
  轮次按 w42 记。坑=开工时 worktree list 快照在他窗并发开工下失效——建树
  前应重列一次；同号共存期间私有 index 互染风险=迁移即断。

## 第 27 轮（2026-11-20，w42——R27 取证续：提交壳+asm 复核+fov 单位穷尽闭）

- 取证批 **E-0297 增补七**（5 job aa..ae+语料探针）/待提交：
  - **事实⑯**：FUN_6f33df20=同步提交壳（FUN_6f33e5e0 全局 tokenizer 单例
    DAT_6fbe5d84 惰性→FUN_6f186a90 四参直通+FUN_6f186d30；callers=空=指针
    注册形）——请求方 SprLinkTable 键直达完成终化虚槽；0x6f33df56 引用站
    容器=R20 表行确证。
  - **事实⑰**：FUN_6f76c710 asm 复核——EDX 装载记录 3 dword→basis 末三槽
    **逐字零算术**（MOVQ+MOV 直拷）；R18 判读 asm 级全确认。
  - **事实⑱＝E-0295 未决③ 闭**：+0x114 写方三形穷尽普查（mov 47=R18 一致
    〔控制组验证调用形状〕/fst 0/movss 0）⇒唯一字段写方=FUN_6f19b660（同位
    纯 dword 拷 asm 钉定）+虚 setter FUN_6f76c480（纯赋值）——**全写路径零
    算术 ⇒ +0x114=文件 CAMS fov 位级浮点（弧度域）**；perspective_e0295
    接线 fov 域单位闭合（公式面 w34+单位面本刀=双闭）。
  - **事实⑲**：Logo PIVT 语料探针（probe_e0297_logo_pivt.py v1 双跑同哈希）
    ——两变体 PIVT=(−0.000316,−0.002443,0)≈零 ⇒ 模型无自定位，**条目非零
    平移只能来自装载记录（⑤）或相机取景**；expbeta 四档未命中如实记。
  - **未决⑤ 状态**：装载记录构造端仍未定位（间接调用栈静态不可穷尽）；
    候选余=tokenizer 内容对象域（SPL 臂 obj+0x2c/+0x20/+0x24 几何域同构
    参照）或运行期（他机/用户）。R28 最后一轮定向，不闭转收口轮。
- 坑实录：①python 探针管内解析 raw 会因 structuredContent 形状炸——续用
  Write 脚本；②子串匹配伪码块会命中调用方容器——按块标题行定位（R26 坑
  复发确认）；③探针 read 返 None 不抛异常——必须 None 守卫防 parse(None)
  炸（expbeta 变体路径未中即此形）；④search_bytes 控制组先行验证调用形状
  再信零命中结论。
- 验证：evidence_index_format 5/5（见提交）；零 crates 触碰。
- DoD 复核（第 27 轮）：D1 绿维持；D2 维持（Logo 阻塞面从两项收敛为一项：
  仅剩⑤条目平移——投影公式+fov 单位双闭）；D3/D4 未动；D5 绿（E-0297 增补
  七+E-0295 注记三+索引两行）；D6 未动。
- 下一轮建议：R8 取证末轮=FUN_6f766910 thunk+tokenizer 内容对象域定向；
  仍不闭→收口轮（D4 REPRO 刷新+D6 材料包+⑤如实登记外域停轮报验收）。

## 第 28 轮（2026-11-20，w42——R28 ⑤ 静态终轮：+0xcc 直呼形普查+缓存刷新协议）

- 取证批 **E-0297 增补八**（3 job af..ah）/待提交：
  - **事实㉑**：`call [reg+0xcc]` disp32 直呼形全档普查=4 站
    {FUN_6f0ef070/6f0ef2d0/FUN_6f68b400/FUN_6f845490}——**均非
    FUN_6f765130 调用方**（vt 槽 0xcc 调度/字段读/邻形）；E-0295⑩
    「对象+0xcc=EDX 存储」伪码渲染的寄存器归属存疑（E-0251 同型风险）。
  - **事实㉒**：FUN_6f0ef2d0/070=8 槽 0x74 步校验缓存刷新协议（载荷
    0x1a dword+XOR 校验+vt 槽 0xcc 装载/0xd4 态变更）；FUN_6f765660=
    0xBC 预置体（缺省 {1,1}+开档双读覆写=文件源）；FUN_6f18e400=
    this+0x18≥1 已装载门。
  - **未决⑤ 终态（本窗停追）**：寄存器中转/深间接链=静态不可穷尽级
    （w34 R21 同型结论二次确认，两窗共六轮定向）；**Logo 条目平移值=
    运行期观察面**（他机/用户配合；观察配方=CSpawn 0x3c 带条目
    +0x34/+0x38 平移三槽直读）。消费刀就绪面盘点：透视公式+fov 单位
    （⑱闭）+条目布局+basis+模型域/PIVT——**仅平移值一项待运行期**。
- 验证：evidence_index_format 5/5（见提交）；零 crates 触碰。
- DoD 复核（第 28 轮）：D1 维持；D2 维持（Logo=平移值单点待运行期，
  公式面全闭）；D3/D4/D6 未动；D5 绿。
- 下一轮（R29 收口轮）：D4 REPRO 基线刷新（package-milestone 双跑
  match 记台账）+24 屏逐页矩阵终验（全量门）+D6 材料包更新（w42 三轮
  增补行+⑤ 运行期面注记+新 REPRO 基线）→停轮报验收交用户。

## 第 29 轮（2026-11-20，w42 收口轮——D4 REPRO+矩阵终验+D6 更新→停轮报验收）

- 刀 A（交付刀·文档+打包）**R29 收口**：
  - **D4 REPRO 刷新**：`war3rs.ps1 package-milestone` 双跑 match
    **`1649778830e4300c42dc2d0113402b3bc23ff55a9acb2600a4e75539d01bb461`**
    （前基线 f305b5f9〔w37〕→自然更替=他窗 lib 提交入产物非回归）。
  - **24 屏逐页矩阵终验**：全量门 279 套件 **2810/0**/EXIT=0
    （裸跑原始退出码；含 screen_disposition_matrix_d1+page_matrix 双测面）。
  - **D6 材料包更新**（`evidence/harness/menu-acceptance-20261119.md`）：
    头部 w42 收口行（fov 单位闭/装载记录 asm 复核/PIVT≈零⇒仅平移值一项）
    +基线行刷新（e5ce7615/279 套件 2810）+对拍行 8/9 更新（REPRO 新基线/
    EVIDENCE 295 条）+差异行 6 改判（「证据阻塞」→「单点待运行期」——
    w42 三轮把公式面收口到仅剩条目平移）+真机项新增第 5 行（⑤ 运行期
    观察配方：CSpawn 0x3c 带条目平移三槽直读，2026-11-13 令口径）+
    第四节 w42 剩余外域清单。
  - 验证：材料包=纯文档刀（零 src 触碰）；打包双跑 EXIT=0×2。
- **w42 会话总结**：四轮四刀落 main（cb91e62b 增补六〔SprLinkTable+回调
  覆写假说排除+相机节点读体〕/85657b95 增补七〔**E-0295③ fov 单位穷尽
  闭**+提交壳+asm 复核+PIVT 探针〕/e5ce7615 增补八〔⑤ 静态终轮：+0xcc
  直呼形普查+缓存刷新协议〕/本收口刀）——13 job 零 isError、3 探针脚本
  之一入仓（logo_pivt 双跑同哈希）；**Logo 证据面从两项阻塞收口到仅剩
  条目平移值=运行期观察面**（两窗六轮静态穷尽同型结论，观察配方入 D6
  真机项）；窗号事故（w40 同号共用）中途迁移 w42 零损失收口。
- **停轮报验收**：判停条件达成——主线可领面已尽（Logo 静态面穷尽收口+
  页面完整性 w37 已闭+阶段三用户未裁决）；剩余面全为外域/他域/运行期
  （⑤ 平移值=P3 真机项 5/网络域 P3/render 布局窗）如实登记不硬做。
  D6 材料包就绪交用户；真机项执行时序归用户裁决。

## 第 30 轮（2026-11-20，w44——R30 备选小项 6 定谳：定时器真实时序=媒体时长驱动）

- 冷启动：用户令「继续」开续班；主树哨兵 clean；worktree list 核对（w40/w41/w43
  已收窗在册不碰）→建 `../war3rs-w44`（--detach@0435d4cc）+testdata
  Junction。同步核对：他窗后续提交（E-0256⑦/E-0257①/E-0300/w43 收口）全在
  对局/世界域，菜单域零涉。
- 查库先行判读（零新 job）：现行实现 evtrt.rs `pump_case_timers` 泵批承载+
  注释「delay 数值=媒体时长运行期值未证」在案；e121a=FUN_6f2af430 全尸
  （**arm 实参=FUN_6f2e9660(2,0) 返回值**asm 直证）；e270e=FUN_6f2e9660
  全尸（层时长查询 max 语义+登记回投）；e0286④=arm 站族+0x13=时长+0.2。
- 取证小批 **E-0270 增补**（2 job f/g）/待提交：
  - **FUN_6f186590 全尸**（e124b 在库 57 行截断→本刀补全）：层媒体控制
    原语；**主支返回=媒体对象(this+0x30)+0x24 时长域（秒）**；缺席支
    EAX 残值早退；非循环支=FUN_6f184260（计数递减原语，同型缺席态）。
  - **定谳（备选小项 6 闭）**：原版定时器=**真实媒体时长驱动**（arm 携
    真实 delay=层媒体时长，0x13 族+0.2；到期=墙钟 FUN_6f7c0480+E-0170
    泵）——**非泵批计数**。现行泵批=注记偏差，消费指引入档（CaseTimer
    加 deadline/arm 加时长实参/泵按 now 到期/0x13 族+0.2/e2e 推进 now）。
- 坑实录：job JSON 手写漏 `]`（驱动栈跟踪如实记，修正重投）；raw 文件名
  时间戳与 ls 顺序不一致——一律从 job 输出行取精确名再解析。
- 验证：evidence_index_format 5/5（见提交）；零 crates 触碰。
- DoD 复核（第 30 轮）：D1/D3 维持；D2 维持（⑤ 运行期面不变）；D5 绿
  （E-0270 增补+索引行）；D4/D6 沿留（R29 基线维持）。
- 下一轮建议：R31 消费刀=EventRuntime timer 真实时序升级（证据契约先行：
  arm 站族时长来源=层媒体模型或显式承载缺席态；e2e 重写推进 now）——
  完成则 D3 再推进（动态控件时序面）；随后无面可领则停轮。

## 第 31 轮（2026-11-20，w44——R31 timer 值源定向一探针+阻塞登记）

- 判读+1 job（e0270h）：FUN_6f1828e0=**ID 集匹配扫描**（勘误本窗「时间线
  聚合」初读——FUN_6f182ce0=id 聚合选择体）；媒体对象 +0x24 时长写方=
  层内容装载器域（未取）。**timer 消费刀阻塞登记**：机制面闭（R30）+
  值源面开（层内容装载器 +0x24 写方〔与 E-0297⑤ 喂入站邻域〕+menuflow
  层媒体模型未建）——向量=装载器时长写方小批或运行期带值观察（同⑤口径）。
- 坑实录：①登记 sha256 手滑写入错值（sha256sum 实测 afb98a33…立即修正
  ——占位/错误哈希禁入档纪律复诵）；②连续两次从 job 摘要行猜 raw 文件名
  落空——一律 tail 输出行「完整结果:」精确名。
- 验证：evidence_index_format 5/5（见提交）；零 crates 触碰。
- DoD 复核（第 31 轮）：D1/D3 维持；D2 维持；D5 绿（e0270 附记+raw×1）；
  D4/D6 沿留 R29 基线。
- **w44 会话总结**：两轮两刀落 main（58db7ab5 E-0270 增补〔备选小项 6
  定谳=真实媒体时长驱动〕+本轮附记刀）——机制面定谳+值源面如实登记；
  3 job 零 isError。
- **停轮**：可领静态面再尽——剩余=⑤/ timer 值源（两处同归层内容装载/
  运行期观察域）+LAN（用户裁决）。真机项 5（Logo 平移）与 timer 值源
  运行期观察可合并一次执行（D6 三节 5 口径）。

## 第 32 轮（2026-11-20，w45——D2 阻塞：窗口呈现缺陷修复窗）

- 任务：用户目测+屏幕直拷定谳——menu_preview 窗口路径 MM（screen=2）
  SUBMIT-AUDIT quads=165 但屏幕零 UI+右侧黑矩形；离屏锚全绿（限定窗口
  呈现路径）。零新 REA job（纯工程缺陷）。
- **四因子定谳**（屏幕直拷 A/B 配对+表面回读双证，全链见
  experiments/w45-window-present-20261120/README.md）：
  ①适配器=WARP（`force_fallback_adapter:true` 首发）→WARP/Dx12 呈现表面
  有 UI 而屏幕无=合成路径坏→**硬适配器优先**（ADR-0002 §3 WARP 契约=
  无头验收面，窗口呈现两域分离）；②swapchain 格式 sRGB（caps 首列
  Bgra8UnormSrgb）丢 UI pass→**首个非 sRGB 优先**+COPY_SRC 恒开；③
  swapchain 上多 pass Load 链（清屏→3D→UI 分 pass）flaky+离屏内容跨秒
  衰减（late-check beige 20199→1）→**离屏合成（Rgba8Unorm 附着收全部
  内容 pass）+单 blit pass 上屏**（BlitPipeline::blit_into_pass 新增，
  纯增面）；④呈现后无排空→**每帧 present 后 Wait 排空**。四因子叠加
  5/5×三时点稳定+收口复验 w1/w3 RICH+UI（11215 色/beige=5302）。
- 黑矩形定位（任务书问句）：非 UI quad 坐标错——BNet 禁用钮=Disabled
  载荷真色 (24,28,24)（E-0296 正确内容）；其余=清屏色在 3D 背景未覆盖
  处透出（全层离屏复现同形状；归 E-0233 深度着色承载+E-0295 未决③ 域）。
- 顺带登记：**Title 屏 quads=0 差异报告新行**（验收档§二行 10——原版
  Title 有徽标+press-any-key 文字，我方装配面零发射=Title 专属装配缺口
  归取证域）；--dump-frame 升级逐屏首帧回读（`.s<screen>`，首帧锚不变）。
- 未决如实登记：本机 Vulkan/DWM 有**阶段性整体灰屏态**（uniform 43,43,43，
  3D 同灭，与代码配置无关）——窗口判绿采样以好相位为准；真机项 2 基线
  随新适配器/格式重跑双跑确定（验收档已更新）。
- 坑实录：①观测即改变——COPY_SRC/poll 等排空类「修复」与诊断回读自带
  的排空强耦合，单因子结论必须隔离重跑（本窗 s-runs 单 pass 9/9「定谳」
  即被 r-runs 揭穿为 poll 混淆）；②同型二进制跨时段 5/5↔0/7 摆动=
  机器/驱动相位，禁止以单批次采样定配置胜负；③PS 5.1 无 BOM UTF-8 中文
  注释坏 param() 解析（诊断脚本一律 ASCII 头）。
- 验证：屏幕直拷验收（上）+`war3rs.ps1 test` 实际输出见提交行；离屏锚
  （frameui/render_direct/font_pixels 等）随全量套件零回退。

## 第 33 轮（2026-11-20，w46——背景相机消费刀〔用户裁决下一窗〕）

- 任务：用户裁决开「背景相机窗」（右侧黑区/构图对齐原版）。**查库定谳
  该面证据已闭**——公式面（E-0297⑤/w34）+fov 单位域（E-0297⑱/w42）
  双闭；e0295 未决清单余项仅 Logo 域（用户豁免）⇒ 本窗=消费刀零新 job。
  w45 落的「fov 修正式=E-0295 未决③」注记系陈旧标注（抄 w42 收口前
  旧注），本窗勘正。
- 消费面：`set_camera`（唯一调用方=菜单背景）→`bg_camera_mvp_e0295`
  单一源＝`perspective_e0295(fov, h_over_w=600/800, n, f)×look_at_d3d_z_up`；
  **D3D 前向基承载**：`m[11]=+1` 代数上强制 view 前向=+z——新增
  `look_at_d3d_z_up`（GL 基第三行取反，屏幕方位不变）。离屏验证（WARP）：
  换投影不换基=覆盖崩塌 334762→7423；换基恢复 333027 且**底边 548→589
  （黑带收窄）**。世界场景（E-0254 域）构造期/view_proj_of 不动。
- 验证：render_e0295 6/6（接线锚新增：复合恒等+d3d 基行取反+因子位级）
  +evidence_index_format 5/5+全量见提交行。
- 沿留：剩余底带（y590-600）与场景内孔=背景几何/键轨采样域（E-0276）
  非投影公式域；屏幕直拷受本机呈现相位影响（w45 未决注记）好相位复验。

## 第 34 轮（2026-11-20，w47 主树窗·UI alpha 混合消费刀〔用户令：主树直开+继续至按钮与原版一致〕）

- 查库定谳：混合方程面证据齐——E-0223⑤ AlphaMode 语义（纹理不透明位
  →0 DISABLE/含 α→2 BLEND）×E-0234 六表族档 2（BLEND_SRC/DST/ALPHA_REF
  零桥钉值已落码 submitband.rs）+E-0085 枚举；唯一残余=UI 批 flush 体
  setter 零体（未决⑤a 维持——有界链承载，方程零猜测）。
- 消费：`DrawList.texture_modes` 逐纹理 AlphaMode（空表=全 0=旧行为，
  外部手构列表零波及）+`FramePipeline` 双管线（mode 2=`(SRC_ALPHA,
  ONE_MINUS_SRC_ALPHA)` 双通道+alpha test 4/255 discard——glBlendFunc
  单式 α 通道平方自混同构）+逐段/逐 quad 选管；生产端 menuflow refresh()
  自载荷 α 计算（全 255→0/含 α<255→2）。
- 语义锚（render_direct_e0216 21/21）：α=0/2 丢弃保底/128 半混±2/255
  直写/双路径逐位；**真 MM 效果锚：不透明底黑块 61370→14623（−76%）**
  ——透明纹素透底。全量 **2834/0**。
- 环境注记：本窗屏幕直拷通道全黑（会话态——断连/RDP 黑屏，连标题栏
  都黑=采集面死非渲染面；此前「灰屏相位」同源假设升级）。屏幕级按钮
  验收=用户目测（用户在机旁）。

## 第 35 轮（2026-11-20 w48 主树续窗——用户目测「全黑灰场景+无按钮」根治）

- 现象：w47 后用户开窗仍黑灰+无按钮。分层取证（--dump-frame 三级
  dump+窗口进程内全新管线对照）：①表面（post-blit）与 compose 均
  gold=0——GPU 侧丢非 DWM；②**窗口进程内全新 FramePipeline 离屏渲同
  list+tex_cache=74518 全量**——纹理/管线/列表全好；③**UI pass 画进
  被 3D 画过的 compose 必丢，同代码画独立目标即成**（每帧全新管线+
  全新缓冲进 compose 仍丢=非 GpuUiRenderer 持久态问题）；④w45/w47
  各代码+Intel/WARP 双后端皆同丢（今早同二进制正常=机器态午后变化，
  但「3D 后画 UI 进同目标」的脆弱形不变）。
- 根治（5ef2b030）：**UI 独立附着**（透明清屏收 UI pass=已验证稳定的
  render_list_to_rgba8 面）+**终合成附着**（3D 不透明 blit→UI 预乘
  blit〔BlitPipeline::with_blend 新变体，(One,OneMinusSrcAlpha)=与
  直接画底代数等价〕）→swapchain 单 blit。屏幕直拷 beige=5179（按钮
  回归）；全量 2835/0。
- 勘正登记：w45「离屏合成单 blit 9/9 稳定」结论系当时机器态采样——
  「多 pass 画同目标」脆弱面在午后态全量显形；教训=呈现类结论须标注
  机器态并多时段复验。

## 第 36 轮（2026-11-20/21，w49 菜单用户实机调试窗——四保留刀+两撤回刀+E-0301）

- 背景：用户开窗实机对拍正版参考图（`c531aef5…`，产物
  `.local/run-menu-preview-20261120/`），逐轮指认「UI 完全不对/贴图不对/
  格子没缩放/还是不对」。
- **保留刀**：①FPS 左下角默认显示（用户裁定=原版 1.27.0.52240 口径，
  版本帧同机制）；②开箱即主菜单（boot_screen 覆写门，用户令）；③色调
  制 ramp 占位退役→E-0274③ 恒等缺省承载；④UV「无流」勘误消费
  （E-0274⑦ -1=无指定→缺省首集——「贴图不对」平色主根因，app 侧
  bright 11686→15708）；⑤GLBS 全局序列回绕（「场景冻结」真根——
  ~350 节点轨仅 8 条非全局，track_time=t%GLBS[id]）。
- **撤回刀**：PIVT 枢轴补偿（角层证伪：TopLeft 360/1256 顶点位移
  max 996.5 于 [0,1] 域）；混合趟深度写关（黑顶因果矩阵定谳：加刀即黑
  ×2、撤刀即好 ×2；机制待 E-0234 u glDepthMask 体级证据）。
- **取证**：E-0301（渲染四收集步体级+记录渲染原语复核；2 job；消费注记
  三则）；E-0274⑦ 勘误（UV 语义）。
- **审计件**：model_layer_audit/model_coverage_audit/model_hole_audit
  （层表/覆盖归因/GLBS 直方图）+两处旧测试随勘正。
- **坑实录**：①WAR3_EXP_PART 实验钩子设在 Model3dRenderer::render()=
  角层渲染器连带过滤，bisect 全污染作废——渲染层实验钩子必须带模型
  身份门；②bash heredoc 反斜杠转义两复发（raw string/Write 工具修）；
  ③屏幕灰/黑相位与 GPU 回读分离裁决配方（dump 落盘→像素统计）定型；
  ④PS `*>` 内部重定向吞子进程输出——日志一律 bash 侧重定向。
- 验证：全量 284 套件 2843/0（D:/Temp/war3rs-e0301-test5.log）；REPRO
  `5b31fbb3…`；evidence_index_format 5/5。
- 沿留：黑顶机制（深度写关门重试前置=E-0234 u/6f13ac00 证据）；序列
  播放选择（Stand 承载）；Logo 平移值（运行期）；Title 装配面；用户
  观感终验（窗口 GLBS 版在跑）。

## 第 37 轮（2026-11-22，主树窗——用户令「分析菜单与 war3 的真实差距，请继续修改」：差距定量化+根因定谳+运行期观察班）

- **差距定量化（确定性像素分析，产物 `.local/menu-gap-20261122/`）**：
  重建 HEAD 后 `menu_preview --dump-frame`（cur.s2，bright=15,600）×
  用户正版参考图（reference-user.png，1999×1125）4×3 宏格对照：
  - **上带 y0-200：我方 14-16 luma vs 参考 134-172（8-12× 差）**——参考=
    亮蓝紫天空渐变（stdev≈50-70 非平色，非清屏色）。
  - 中带 y200-400：我方 (77,69,65) 暖棕 vs 参考 (152,153,176) 冷蓝灰
    （2× 暗+色相反）。
  - **按钮列（x529-785 右侧）位置正确且亮度同级（我方 33 vs 参考 22）**
    ——第 36 轮「顶部按钮缺失」解读勘正：按钮列 FDF 锚 TOPRIGHT
    （MainMenu.fdf L81 实读），参考图金色像素连通域=左上 Logo（x120-520
    y80-160）+右列小金斑（按钮金文字 y240-1000 四枚）——**按钮面非差距项**。
  - 参考图与语料版本一致性坐实：用户真机 `D:\Game\Warcraft III-1.26\Game.dll`
    sha256=**e04d1716…（与语料基准逐位相同）**——参考图即本引擎输出，无版本差。
- **3D 背景差距根因链（CPU 光栅归因，探针 examples/ 诊断件）**：
  - part_region_probe（CPU 光栅+边函数）：**顶带/底带 t=0 无任何背景几何
    覆盖（清屏色直出）**——非「画了但黑」，是「无几何」。
  - SKY2 穹顶（part[14]）authored 弧段=近缘 x=-13k 低 z、高缘 x=+58k 高
    z——**高缘在相机背后**（相机 eye=[4204,506,415] 朝 -x，投影 w<0）；
    视锥内仅 1 顶点（落屏底 y≈441）。grad1 白渐变混合层（parts 12/13，
    filter 剥位 2）全在背后（x≈+75k）。
  - 蒙皮=authored 直通（三部件全绑根节点 Cylinder05 无轨道，pivot 非零
    但无动画——与 E-0265①「世界变换直乘」已证公式一致，实现无错）。
  - 角层贴图内容=真档黑金属+alpha 遮罩（MetalPieces 40% 全 α 黑 RGB(0,0,0)
    /89% 全透明；参考图左边缘框 (77,76,83) 同族）——角层渲染基本面正确。
- **运行期观察班（E-0228 通道复刻；2026-11-13 15:58 用户令口径：窗口
  模式+离屏 y=-30000+只读探针零注入；产物 D:/tools/war3-runtime-ws/out/
  外部工作区不入仓；隔离副本 E:\war3rs-rt\instA 去两第三方 DLL）**：
  - **事实①（E-0297⑨ 分组读法运行期证伪）**：主菜单态 CSpawn 0x3c 带
    **count=0/cap=0/band=0**（vtable=0x52cda7a0∈Game.dll 验证链路真身；
    FUN_6f770f50=return &DAT_6fbee150 两 raw 复核+slot +0x2c 直读）。
    E-0297 增补⑨「0x3c 带承载背景+角层+Logo 条目」在菜单态不成立——
    菜单背景真路径=**帧树 +0x140 相机支**（E-0295⑥⑩ 静态面在库；与
    「模型相机逐帧驱动+带空」运行期相容）。Logo 阻塞叙事随之改写（归
    取证域复核）。
  - **事实②（相机眼位运行期实值）**：0x6fbe61b0 相机对全局=MM 态
    **[4204.58, 506.31, 414.76] 且逐帧微扰**（KCTR 采样活）=我方
    `SceneCamera::animated_from` 承载位级一致——眼位+KCTR 相对偏移读法
    运行期定谳正确；3D 姿态带（DAT_6fbe559c=非零）未改写眼位分量。
  - **事实③（UI 正交投影运行期实锤）**：设备槽（DAT_6fbc5420 单例）
    +0xfc 投影=diag(2.5, 3.3333, -0.002, 1)+view12=identity+(-0.4,-0.3,0)
    ——**原版 UI 域=[0,0.8]×[0,0.6]、z 域 2/(-1000)**（我方 800×600
    UI_SCALE 缩放族互证）。
  - 配方精化：激活过早（启动后 ~2s minimize→restore）=进程退出；等 5s
    再激活=稳定存活；ESC×2=退出路径实测。
  - **运行期事实⑤（相机记录全字段定谳）**：堆浮点扫描（私有 RW 域 91MB
    0.2s 扫）定位 0x164 步相机记录——**eye=[4204.58,506.31,414.757]/
    target=[-1802.13,349.02,940.456]/fov=1.047/far=70000 与我方解析逐位
    对合；near=100.0（引擎侧常量，文件域零源）；正弦对=sin/cos(fov/2)
    =(0.501,0.866)；记录基=identity**。CAMS 文件三 float={fov, far,
    第三值}（_exp {1.04656, 70000, **331**}、主档 {0.5403, 35000,
    **500**}——第三值透传进记录，语义未证）。**落码**：`SceneCamera::
    from_first` near 占位 1.0→`CAMERA_NEAR_RUNTIME_100`（render_e0295
    新测 camera_near_runtime_anchor_100）。
  - 全堆 0x3c 条目签名扫描=328 命中全假阳性（浮点数组误配）——与事实①
    （带空）互证。
- **差距结论（本轮定谳）**：天空/亮度主差距≠我方画错——穹顶几何与相机
  组合下天空本不在视锥内，而原版同 eye 却有满屏天空 ⇒ **原版菜单 view
  基构造（FUN_6f190210 相机支渲染装配：正弦对 +0x144/+0x140+域值乘加
  →FUN_6f0d2ad0→槽20）与我们 look_at_d3d_z_up(eye,at) 必有差异**（roll/
  up/朝向构造域）——E-0295 未决③残余的窄靶。取证目标=FUN_6f190210+
  FUN_6f0d2ad0 体级（下一取证窗主刀）。
- 坑实录：①早激活杀进程（见上）；②war3 自注册 InstallPath 覆写注册表
  （E-0037 行为）——**收尾恢复 HKLM InstallPath 为用户原值**；③Python
  管道缓冲吞扫描进度输出——落盘文件为准。

### 第 37 轮续·用户配合运行期班（2026-11-22 下午；用户令「还是不对」→
两次批准运行期通道+三次亲自按键配合）

- 用户目测 near=100 版菜单：「还是不对」——与差距定谳一致（天空缺失
  仍是主项）。运行期 view 矩阵猎捕三连（均离屏+只读通道）：
  - **原版卡「按任意键」门定谳**：PostMessage 假键（lParam=0 或带扫描
    码）与 SendInput 真键均只进事件环（ring 递增）不开帧泵；唯一有效
    输入=**用户物理键盘**（三次配合：animated=True 均在按键后 ~26s）。
    前台激活本身可靠（foreground==war3 全程 True）；E-0228「PostMessage
    键」配方在 1.27 本机不覆盖 Title 门——**k2/锁屏班的 PostMessage
    导航只在 MM 后生效**（配方边界登记）。
  - **view 矩阵未捕获**（负结论如实入档）：①E-0234④ DAT_6fbee648 静态
    读=数学常数区（1/2π 等）——该静态地址与运行期矩阵栈布局不符
    （E-0234④ 勘误候选：栈基址或经指针间接）；②设备槽（DAT_6fbc5420
    +0xfc/+0x13c）MM 态恒=UI 正交（3D 不写该槽）；③全堆浮点扫描
    （前向向量三分量共现）+严格/宽容两级后筛=零真旋转矩阵命中——
    **view 矩阵=逐帧栈上瞬态，静态存储不存在**；④主线程 TEB 经 64 位
    探针 NtQueryInformationThread 取回=None（WOW64 TEB64/TEB32 岔）——
    线程栈定位未成。⇒ **FUN_6f190210+FUN_6f0d2ad0 静态体级=唯一干净
    通道（下一取证窗主刀不变）**。
  - 三次用户按键跑数=本日运行期累计 12 次启动（超 ≤5 纪律两批——每批
    均用户明示批准；冷却与收尾核查全程执行，注册表每跑复原）。
- 善后：无残留进程；InstallPath=用户原值；instA 副本保留（下窗复用）。

## 第 38 轮（2026-11-23 w51 取证窗——菜单 view 基构造链体级〔E-0297 运行期事实④ 收口〕，纯取证零代码零运行期）

- 目标：FUN_6f190210 调 FUN_6f0d2ad0 再调 FUN_6f0e3970（设备槽 20 安装）链逐句定谳+落码契约。
- 证据：E-0295 增补注记五（事实⑬-⑯+落码契约+未决④）；job evidence/jobs/job-e0295{o,p,q}-*.json ×3；
  raw out-20261123012227-e0295o-viewbasis-gb2j.json（704dce68…，双跑 out-…13832-7hao 八 call 同哈希）/
  out-20261123014811-e0295p-updomain-ww06.json（8481304a…）/out-20261123015158-e0295q-consts-1vfd.json
  （df2fc92b…，双跑同哈希 d3011ef5）；摘要 evidence/summaries/e0295o-viewbasis.txt。
- 定谳：①FUN_6f0d2ad0=通用 lookAt 基构造器——f=normalize(at−eye)、s=normalize(cross(f,up))、
  u=normalize(cross(s,f))，出参行主 3×4 行=(s,u,f)，平移=尾调 FUN_6f1ab2d0 写 −(s,u,f)·eye，
  左手系 f=+z；全库唯一调用站=FUN_6f190210 体内（xrefs）。②FUN_6f190210 asm：ECX=相机记录
  （frame+0x140=FUN_6f04f200 产物；FUN_6f04f1e0=空函数=柄即对象本体）、EDX=rect@frame+0x12c；
  at=rec[+0x64/+0x68/+0x6c]、eye=rec[+0x3c/+0x40/+0x44]、up=正弦对 sin/cos(fov/2)=[+0x144]/[+0x140]
  与域值 [+0xf0]/[+0xf4]/[+0x168]/[+0x16c] 线性组合（逐元素公式在档）。③记录尺寸 0x164 三证钉死
  （赋值算子末字段+0x160+两站带算术+分配 count×0x164）⇒ up 源域 +0x168/+0x16c 越界=新未决④；
  记录+0x100=AVCGxMat 池对象指针（新事实）；FUN_6f837ce0=节点带驱动器（转换站未定位维持）。
- **落码契约结论**：与我方 look_at_d3d_z_up(eye,at) 构造公式逐元素等价（up∥ẑ 前提下）——
  构造差异唯一候选=up 源域值（未决④）；**非 view 域差异=aspect 轴序勘误候选**（E-0295⑥ 注文
  「高/宽」与⑤轴序矛盾，asm=宽/高 4/3——w46 消费 h_over_w=600/800 致 vFOV/hFOV 双倒置
  48.2/37 vs 原版 36/46.8）。天空另走他路候选四条在档（aspect 复核重投影/基B 槽21 值/
  FUN_6f18ea90 相机基对取值面/up 域运行期定点转储）。
- 验证：evidence_index_format 5/5（cargo test -p war3 --test evidence_index_format 实际输出）；
  双跑同哈希 o/q 两班；零 crates/ 触碰、零 War3.exe 启动/attach；驱动共享会话冷启动一次
  （PID 18124 已死于 11-20 后，--warm 协议复起 pid 35340，队列零 pending 投前投后核对）。
- 坑：①驱动崩溃残骸（driver.log 尾 Node 栈）——README 协议 --warm 即可，不单开冷桥；
  ②Ghidra 伪码栈名偏移假象（FUN_6f190210 伪码 local_58 vs asm 实为 EBP-0x54）——栈布局判读
  一律 asm 为准；③war3rs.ps1 从 Git Bash 直跑=语法错误（PowerShell 脚本），须 powershell -File；
  ④全量 test 首跑撞 LNK1104（已知双杀软概率失败）——单测重试即绿。

## 文档账目窗记录（2026-11-23，纯文档零代码零 REA job 零运行期动作）

- 改动面：入口文档状态行对齐实况（PROJECT 首尾/README 快照·停点·菜单
  像素面·协作行/EVIDENCE 头两处/TRACKS 总览现状列+TR-BATTLE 行+「逐轮
  实况台账」小节+TR-WIN 范围/P0_EVIDENCE_GAPS 时间与当前结论/matrix §3
  去「占位」+补表头+按 TR-BATTLE 挂号立 27 行摘要级〔状态列与括注自索引
  行程序化取值〕）；索引补登三条有档无行（E-0110/0115/0117，登记日
  2026-11-11，计数 297→300）+开发列联动十行（详情档已载消费注记而索引
  仍写未开发：E-0168/0188/0192/0193/0197/0200/0241/0242/0245/0301）；
  matrix 三处增补 token（行 16/48/138）；本验收档基线行刷新。
- 并行窗交错：开工 HEAD fb8c2d82→落库基 b8146ec7（对局窗 R26 b8146ec7 与
  取证窗 w51 4a0a721c 两笔先落）；其在途期间对 EVIDENCE.md（E-0257/E-0295
  行）与 TRACKS.md（E-0295 挂号行）的改动经盘面三方合并原样保留、零卷入
  本提交。注：HEAD 的 EVIDENCE.md 自 b8146ec7 起为混合行尾（E-0257 行
  CRLF、其余 LF），本提交逐行保留未归一化。
- 验证：全量 `./war3rs.ps1 test` **未取得绿**（main `b8146ec7`，共 8 轮均 rc=101：构建期 LNK1104 随机拦截测试目标链接——累计 24 个不同目标、零套件出结果，逐目标单建均成功；与对局台账 R26 同源环境面，target/ 杀软加白仍待用户手动；日志留 `.local/doc-accounting-20261123/full-test-*.log`）；evidence_index_format 5/5（唯一在测试期读取
  本窗所改文档的回归，单建实跑）。
- **REPRO 新基线**：`war3rs.ps1 package-milestone` 双跑 match
  `4c348ef51d07a984b8484c0af7ec8a17ad35d4b5e7e4d4ee0d4a91309f10f404`（source-commit `b8146ec7`；前基线 a30dcf66 包
  `58316126…`——其后 10 笔提交入产物，非回归）。
- 未解决项：①菜单像素面=用户 2026-11-22 目测「还是不对」（天空缺失主项未解；view 基构造
  链体级已由第 38 轮〔w51〕定谳——差异候选=up 源域值未决④+aspect 轴序
  勘误候选，消费刀未落）；②台账第 32-37 轮未重跑 D1..D5 矩阵；③三份
  补登详情档标题行仍写「在途」（e0110/e0115/e0117，归归属窗顺手改）；
  ④索引开发列联动只同步了带消费注记标题的十行，正文级消费记录未系统
  扫；⑤matrix §3 逐行深面/世界渲染行与 P0_EVIDENCE_GAPS 余项表逐行
  回填=第二轮；⑥matrix §3「对局镜头控制」行证据列 `E-0189/124/184/21`
  疑缺字，本窗未动；⑦全量 test 未取得绿（LNK1104 环境面，见「验证」行）——本提交的全量绿未确立，加白后须在 main 重跑一次补记。

> 合并注记（2026-11-24）：第 38 轮与上方「文档账目窗记录」为本机两笔、
> 当时未推送——下轮第 39 轮「任务书前提勘误/未决⑤」所引三件（aspect 轴序
> 修正 a4b6b4b8/第 38 轮/文档账目窗记录）随本合并落 main；第 39 轮各项读数
> 系无 aspect 修正的 main 基线（如实保留），aspect 修正消费后的复验归续窗。

## 第 39 轮（2026-11-23，菜单线复验基线窗——只验证/量化/记账：全量门+REPRO+差距复测+DoD 复核）

- 任务：用户令——第 32 轮以来未重跑 D1..D5 矩阵，基于当前 main 出完整
  基线交用户复看裁决。零 REA job、零 `crates/` 触碰、零 War3.exe 启动/
  attach；任务记录 `.zcode/plans/menu-baseline-reverify-20261123.md`。
- **基点**：main `fb8c2d82`（2026-11-22 15:36；`git ls-remote` 远端同值，
  A..D 全程 HEAD 未变）；基准身份 War3.exe `487622df…`/Game.dll
  `e04d1716…` 与 EVIDENCE 逐位同；各步前 tasklist 均无并发 cargo。
- **任务书前提勘误（如实登记，均经 `git cat-file`/全文 grep 核）**：
  aspect 轴序修正 `a4b6b4b8`（称 11-23 落库）、前基线 `b8146ec7`/
  `4c348ef5…`、`.local/menu-gap-20261123/run-offscreen.ps1`+`mm.s2`、
  台账「文档账目窗记录」未解决项①至⑦与第 38 轮、TRACKS「逐轮实况台账」
  节、e0295「增补注记五」「落码契约」、台账项「全量 test 未取得绿、须在
  main 重跑补记」——**本仓均不存在**。本轮按实际 main 执行：**main 无
  aspect 修正**，新预览包菜单代码=用户 11-22 目测的 near=100 版（ffbdbd67
  之后仅台账一笔）。「全量 test 未取得绿」项无可改写对象，本轮实测见 A。
  `.local/docledger2/` 显示文档账目窗 21:13 起在产，其产出本轮未消费；
  本条按用户令编号第 39 轮（本仓台账无第 38 轮）。
- **A 全量门**：`war3rs.ps1 test` **EXIT=0，284 套件 2844 passed / 0 failed /
  0 ignored**（21:13:35–21:18:49；日志 `.local/menu-baseline-20261123/
  test.log`）；`war3rs.ps1 build` **EXIT=0**（1m03s，0 error，`war3` lib
  14 warning=既有）；零 LNK1104、零锁等待、零重试。
- **补充门（本轮新开，非项目定义门禁）**：默认门禁 feature 仅 render，
  预览包特性集 `render fontraster win32` 下 7 套件被 `cfg(feature)` 挡在
  默认门外（font_emit_e0224 21/font_atlas_e0224 11/font_kern_e0234 10/
  font_markup_e0111 13/font_shadow_e0234 4/game_client_menu 11/
  window_pump_backend_e0104 8——含 D6 行 17/20 引用的门后测试）；
  `cargo test -p war3 --features "render fontraster win32" --test …`×7
  **EXIT=0，78 passed / 0 failed**（21:48:34–21:50:28）。
- **B REPRO**（`war3rs.ps1 package-milestone`）：
  - 盘面旧基线 `5b31fbb3…`/source `09fef8b9`（11-21 22:41；w49 值）——
    旧清单备份 `manifest.prev.txt` 后清起。
  - 紧连双跑：run1 首跑 `4e98eee2a4b4…`（EXIT=0，lib 重编 54.5s）；run2
    `REPRO previous=4e98eee2… current=4e98eee2… result=match`（EXIT=0）。
  - **run2=cargo 零重编译（Finished 0.20s）——该 match 是同一缓存产物的
    空比对**，不构成可复现证据。
  - 加强检查：删 `target/release{,/deps}/menu_preview.exe` 强制重链接
    （lib 缓存不动）两跑→`50e3c3d1…`、`faaa6080…`，**同源三次链接三个
    哈希**，两跑均 mismatch EXIT=1。
  - 逐字节比对（`exe-diff.py`，产物 `exe-relink-A/B.exe`）：9,449,472 字节
    仅 **24 字节异**=COFF TimeDateStamp（墙钟秒 0x6b043ed1→0x6b043f01）
    +调试目录 3 条目时间戳各 2 字节+CodeView RSDS GUID 16 字节；
    `.text/.data/.pdata/.reloc` 逐节 sha256 相同，`.rdata` 仅差上述 20
    字节；时间戳+GUID 清零后内容哈希两产物同为 `049cd0e9…`。
  - 定性：**链接元数据级非确定性，代码/数据逐位同一**；非回归、非他窗
    在途（HEAD/工作树全程未变）。在档「双跑」配方第二跑恒为空比对，故
    此前各轮 REPRO match 从未触达实链接。修法（rustflags/调试信息配置）
    令全工作区缓存失效，验证窗不擅动→**未决①**。
  - **终态新基线**：`dist/menu-preview/menu_preview.exe` sha256
    **`faaa6080744c321d3439c7274d28db9aa0c38db3bc311eda55ce60af95efc4f4`**，
    source-commit `fb8c2d82`（收口跑 match/EXIT=0；该哈希是「这一次
    链接」的身份，同源重链接即变）。
- **C 差距复测**（参考图=第 37 轮同一张 `.local/run-menu-preview-20261120/
  reference-user.png`〔文件实为 JPEG，1999×1125，System.Drawing 解码〕；
  任务书参考图路径为未填占位符）：
  - 取帧：dist 预览包 exe `--datadir testdata/WarcraftIIIFrozenThrone
    --dump-frame <p> --frames 5`（余皆缺省；偏好走只读路径）×5 跑
    EXIT=0×5；`SUBMIT-AUDIT screen=2 quads=165 textures=9 runs=27 draws=1`；
    adapter=NVIDIA GeForce RTX 3060（Vulkan）。
  - 归一化：两图分辨率与纵横比不同（800×600 4:3 vs 1999×1125 16:9），
    区域按全帧相对坐标映射 `floor(low·size)..floor(high·size)`，各在
    原生像素上统计，不重采样；luma=Rec.601；dump 通道序=RGBA（应用自报
    `rgba`）。
  - 口径校准（旧帧 `cur.s2` 重算对第 37 轮读数）：上带/中带复现（参考
    上带 134.8–171.7 vs 记 134–172；中行首格我方 (77,69,65) 逐位同）；
    **第 37 轮「中带」读数实为中行首格 (x0–200,y200–400)**；「按钮列
    33/22」在 47 个使我方≈33 的候选纵向范围下均不可复现（参考最近
    26）→本轮按钮列按明示口径报（x529–785×全高+三行分带），不与 33/22
    并列。
  - **帧面非确定**：同 exe 5 跑 5 个哈希；`SUMMARY elapsed_ms`
    5531–7351 各异；两两像素差 3.6–6.2%，其中一跑（mm5）与其余各差
    14.7–15.0%；差异集中中带 r1（各格 5–21%，对 mm5 达 20–45%）与上带
    r0（1–6%，对 mm5 达 13–30%），底带 r2≈0% ⇒ 读数报 5 跑 min–max；
    成因未单独取证。
  - **三项读数（第 37 轮旧帧 → 本轮 5 跑 min–max ‖ 参考）**：
    - 上带 y0–200 三格 c0/c1/c2 luma：16.0/14.5/17.5 → 15.3–16.0 /
      13.9–14.5 / 17.4–17.5 ‖ 135.3/173.4/140.9（第 37 轮记我方 14–16、
      参考 134–172）。
    - 中行首格 RGB：(77,69,65) → (75.5–76.7, 68.6–69.0, 65.1–65.3) ‖
      (153,153,176)。
    - 按钮列 x529–785 全高 luma：40.7 → 39.0–40.7 ‖ 53.3（三行分带
      r0/r1/r2：28.1–28.6 / 39.8–45.4 / 48.6–48.7 ‖ 78.6/35.4/45.9）。
    - 旁证 bright（601>140，2× 抽样）：15,820 → 15,569–15,850 ‖
      238,508；全帧均 RGB：(50,43,41) → (48.9–50.1, 42.5–42.9, 40.7–40.8)
      ‖ (102.5,106.8,126.8)。
  - 旧帧与 5 新帧两两像素差 3.7–15.0%，落在新帧互差同一范围 ⇒ **当前
    main 帧面=第 37 轮所量帧面，三项差距持平未收敛**（与 main 无 aspect
    修正互证）。产物全在 `.local/menu-baseline-20261123/`（mm.s2、
    mm2..5.s2、frames-summary.txt、gapgrid.py、decode-ref.ps1、exe-diff.py、
    各步日志与 .exit）。

### DoD 复核（第 39 轮，按当轮实际输出重判；D6 材料包同步）

- D1 24 屏矩阵：**绿**——全量门内 `screen_disposition_matrix_d1` ok
  （screenmgr_closure_e0008 8/8）+`menuflow::tests::page_matrix_*`×2 ok；
  dump 日志 SCREEN-BUILT index=1..15 全建。观察项：屏 7 CampaignMenu
  payload-ok=3/5（两条 `TEXTURE-LOADING-MISS`：EscMenuEditBoxBackground/
  Border.blp，last_error=2→1×1 透明回落；台账此前无录）→**未决②**。
- D2 渲染一致面：**红**——窗口呈现链绿（MM quads=165，SUBMIT-AUDIT 在
  案），但像素一致面三项读数与第 37 轮持平：上带我方 luma 14–17 vs
  参考 135–173；中行首格 luma 70 vs 156，我方 R>G>B、参考 B>R≈G；全帧
  均 RGB 我方低 2.0–3.1×。main 自第 37 轮后无新消费刀，未收敛。
- D3 动态控件面：**绿（机械面）**——本轮 ok：campaign_back_button_two_
  hop_return / skirmish_play_enters_loading_screen /
  options_direct_controls_click_hit_mapping / camera_near_runtime_anchor_100
  / menu_logo_sprite_assembly_chain / menu_version_text_frame /
  menu_cjk_font_takeover（后两者仅在补充门内跑到）。沿留项（Options 面板
  真矩形等）不变。
- D4 menuflow 集成：**绿（测试面）；REPRO 分项=在档口径 match、实质
  未验**——全量门 284/2844/0+补充门 78/0；REPRO 紧连双跑 match 但为空
  比对，实重链接三次三哈希（未决①）。REPRO 基线 `16497788…`〔R29〕→
  `5b31fbb3…`〔w49，第 36 轮记〕→ **`faaa6080…`**（自然更替，非回归）。
- D5 证据账目：**绿（回归面）**——evidence_index_format 5/5；EVIDENCE
  索引头 297 条=表行 297=唯一 ID 297，升序无重，末条 E-0301。文档账目
  一致性（任务书所称「文档账目窗记录」）本仓尚无产出，本轮不判。
- D6 验收材料包：**已按本轮基线更新**（`evidence/harness/menu-acceptance-
  20261119.md`：头部注记+基线行+行 8/9+差异报告新增行 11..13+第四节
  重判+复验命令补补充门）——状态待外部：用户目测新预览包并裁决像素面
  验收口径。

### 未决项（第 39 轮新增）

① REPRO 实质不可复现（链接元数据 24 字节）+在档双跑配方空比对——修法
涉全工作区构建配置，归用户裁决。② 屏 7 CampaignMenu 两贴图链读缺失
回落——成因未查，归资产链取证/消费评估。③ 首帧 dump 非确定——像素面
验收若要可复验读数，须先定确定性取帧口径，归用户裁决。④ 默认门禁不
覆盖预览包特性集（约 37 个 feature 门后测试）——是否纳入门禁归用户
裁决。⑤ 任务书所称 aspect 轴序修正/第 38 轮/文档账目窗记录不在本仓
——如确有其物，须先落 main 再复验。

### 第 39 轮收口补记（2026-11-23 深夜）

- 提交两笔：261f7341（任务记录+台账+材料包三件）+ 39b61e06（勘正笔）。
  261f7341 把验收材料包的 CRLF 检出形整文件入库（该文件入库 blob 自建档
  即 LF）→ 该提交内此文件 diff 呈 +117/−91 整重写；39b61e06 以 LF 形重装
  同内容，对 fb8c2d82 净差回到 +32/−6，盘面同步为 blob 字节（防复发）。
  教训入册：window_stage 提交共享文档前先核**入库 blob 行尾形**
  （--no-filters=盘面形即入库形；git diff --numstat 不显行尾翻转）。
- 提交间隙他窗落 6 笔纯 docs（TR-* 瘦身×4/matrix/gaps），本窗文件零卷入；
  attack_chain/attack_exec 在途改动=r27 消费窗（22:51 活笔），未消费未触碰。
  代码面自 fb8c2d82 后零变化 → 预览包（source-commit fb8c2d82）即当前
  main 代码之包，用户可径直目测。

## 第 40 轮（2026-11-24，菜单像素面复验窗——只验证/量化/记账：aspect 修正后首次复测）

- 任务：用户令——aspect 轴序勘误消费刀 `a4b6b4b8`（w_over_h=800/600，E-0295⑥
  勘误）随合并 `cce3ec8c` 落 main 后，首次在有修正的 main 上复测：重打预览包
  （双跑口径照第 39 轮）+三项差距读数+三态判定+DoD D2/D4/D6 重判。零 REA job、
  零 `crates/` 触碰、零 War3.exe 启动/attach；任务记录
  `.zcode/plans/menu-reverify40-20261124.md`；产物
  `.local/menu-reverify40-20261124/`。
- **基点**：main `dab0939c`（开工 `git fetch` 与 origin/main 齐平）；基准身份
  War3.exe `487622df…e5e0f2`/Game.dll `e04d1716…09d0c3a` 与 EVIDENCE 逐位同。
  **轮中 HEAD 持续前移**（他窗在产）：`1a505323`（13:13，w42 W3 消费刀：
  terrain_normal.rs+测试+文档），其后他窗续落多笔仅文档/证据的提交（`crates/`
  自 `1a505323` 起零变化，记账时已核）——如实分两段：**B0/C0=基点
  `dab0939c`**（隔离树），**B1/C1=当前 main `1a505323`**（主目录就地标准流程；
  即当前 main 代码之包）。
- **任务书前提与本机实际（如实登记）**：
  - 参考图 `.local/run-menu-preview-20261120/reference-user.png` 与第 39 轮三脚本
    （gapgrid.py/decode-ref.ps1/exe-diff.py）**本机全盘不存在**（D: 全盘+`C:\Users`
    盘搜零命中；`.local/` 不入 git，第 39 轮产自他机）→ 脚本按台账第 39 轮 C 节
    明文口径重建，并以前基线预览包 5 帧对第 39 轮我方读数校准（见 C0）；**参考侧
    数值引台账第 39 轮在档读数（同一张静态图同口径），未在本机重算**。
  - 本机 adapter=Intel Arc 130T GPU（Vulkan），第 39 轮=RTX 3060（他机）→ 跨轮
    对照以同机「修正前包」为桥。
  - 本机 Rust 工具链 11-24 已迁 `D:\c-migrated`（HKCU 环境），本会话继承迁移前
    旧环境→首跑 EXIT=127「cargo 不在 PATH」（零构建）；命令内显式带
    CARGO_HOME/RUSTUP_HOME/PATH 后正常。
  - 主目录多窗在产：W3 窗 12:27 起改 `terrain_normal.rs` 两文件未提交（13:13 落
    `1a505323`）、对局取证窗改 EVIDENCE/TRACKS/e0257 在途——`crates/` 未提交改动
    在场期间不在主目录打包。
- **B0 REPRO·基点 `dab0939c`（隔离 HEAD 树）**：主目录 `crates/` 带他窗在途改动期间，
  把 `dab0939c` 构建输入（Cargo.*/.cargo/crates/war3rs.ps1；669 文件与主目录盘面
  逐字节同，仅两处在途文件以 `git cat-file --filters` 还原 HEAD）置于
  `.local/menu-reverify40-20261124/src-head-dab0939c/`，独立 target 跑**同一**
  `war3rs.ps1 package-milestone`（零触碰他窗文件、不共享构建锁）：
  - run1 首跑 `dd2c2d544398bcad185489b66c3026d20b7c57df4ad8c9a6a9a09eaeea76d4e6`
    （EXIT=0；冷构建 103 crate 2m04s；`war3` lib 14 warning=既有）；run2 紧连
    `result=match` EXIT=0——**cargo 零重编译=空比对**（同第 39 轮）。
  - 强制重链接（移走两处 bin 产物，lib 缓存不动）：run3 `758709f5…f0933`、run4
    `f02a2a07…9679`，均 mismatch EXIT=1；run5 收口 match EXIT=0。**同源三链三
    哈希**；五跑 source-commit 均 `dab0939c`。
  - 逐字节比对（重建 `exe-diff.py`）：run3↔run4 仅 **20 字节**=COFF TimeDateStamp
    1 字节+调试目录 3 条目时间戳各 1 字节+CodeView RSDS GUID 16 字节；run1↔run4
    **24 字节**（时间戳跨 256 秒界各 2 字节，同第 39 轮形态）；`.text/.data/
    .pdata/.reloc` 逐节 sha256 相同；元数据清零后内容哈希三者同
    `bd63aa824c9ee079403fa110bc6b9be1c35f7065439de8f107ef6176081ba63e`。
  - 隔离包终态 sha256
    `f02a2a07a908048c613e7b71a2c86a0a52d60883abbf2caa468b39bbd6e89679`。
- **B1 REPRO·当前 main `1a505323`（主目录就地，标准流程）**：`crates/` 干净后
  （脚本门=构建输入跑前跑后未提交改动数均 0）五跑同型：run1
  `702a5d71ffbac9b3c9ed4b66222238d481167f7abfc98df03551990d0dbbba13`（EXIT=0；冷构建
  103 crate 1m53s）→ run2 空比对 match → 强制重链接 run3 `38b92e09…f0933`/run4
  `fd649b09…8832` mismatch → run5 match。两两仅 20 字节链接元数据，内容哈希
  `1bb51e91ca36ca8db1921835809f033491bb610fe21951c7caeb2e47acfd329e`。**终态交付
  包** `dist/menu-preview/menu_preview.exe` sha256
  **`fd649b09ad615fff491b7f98059be33a58ad769df085cebb68c9cc9b92cd8832`**，
  source-commit `1a505323`（旧盘面 `4c348ef5…`/source `b8146ec7` 备份为
  `manifest.prev.txt`+`exe-prev-b8146ec7.exe`）。
  - 新事实两条（未决①补注）：① 隔离树同步到 `1a505323` 强制重编后内容哈希仍
    `bd63aa82…`、`.text` 哈希同=`dab0939c` 隔离包 ⇒ W3 该笔对 menu_preview 产物零
    影响（推断=该模块在调用图外被链接器裁除，未单独取证）；② **同源异构建目录
    内容不同**：隔离(`1a505323`)↔就地(`1a505323`) 差 1,237,856 字节，唯一不同的
    嵌入串=`glutin_wgl_sys` 构建生成件
    `target\release\build\glutin_wgl_sys-…\out\wgl_extra_bindings.rs` 的绝对
    路径（`.rdata` 后段整体错位，`.pdata/.reloc` 表项随动）⇒ **内容哈希只在同一
    构建目录内可比**。
- **C0 差距复测·基点**（隔离包 ×5）+**同机修正前对照**（前基线包 ×5）：
  - 取帧口径同第 39 轮（`--datadir testdata/WarcraftIIIFrozenThrone --dump-frame
    <p> --frames 5`，余皆缺省）；本轮共 15 跑 EXIT=0；`SUBMIT-AUDIT screen=2
    quads=165 textures=9 runs=27 draws=1` 75 条全同；`SUMMARY elapsed_ms`
    4059–4420；屏 7 `payload-ok=3/5`（未决②沿留，15 跑同）。
  - 修正前对照=盘面旧基线包（sha `4c348ef5…`，source `b8146ec7`——`fb8c2d82` 之后
    仅 attack 码，菜单/渲染码同第 39 轮所量包）×5：上带 15.2–15.9 / 13.7–14.4 /
    17.2–17.3；中行首格 (73.3–74.2, 67.2–68.0, 63.9–64.8)；按钮列 39.1–39.7
    （28.2–28.4 / 40.5–42.2 / 48.5–48.7）；bright 15,632–15,693；全帧均 RGB
    (49.0–49.4, 42.6–42.8, 40.7–40.8)——**除中行首格偏低（R 73.3–74.2 vs
    75.5–76.7，约 3%）外，五项读数全部落回第 39 轮我方区间或差 ≤0.4（跨机跨
    GPU）⇒ 重建脚本口径校准通过**；bright 抽样=纵横各隔 1。
  - **三项读数（第 39 轮 5 跑 min–max → 本轮修正后 5 跑 min–max ‖ 参考）**：
    - 上带 y0–200 三格 luma：15.3–16.0 / 13.9–14.5 / 17.4–17.5 → **15.8–16.0 /
      6.7–6.8 / 19.4–19.6** ‖ 135.3/173.4/140.9（差距倍数〔c0/c1/c2〕
      8.7×/12.3×/8.2× → **8.5×/25.7×/7.2×**）。
    - 中行首格 RGB：(75.5–76.7, 68.6–69.0, 65.1–65.3) → **(86.6–88.6, 78.9–80.4,
      73.4–74.6)** ‖ (153,153,176)（luma 差距 2.21×→**1.91×**；色序仍 R>G>B，
      参考 B>R≈G）。
    - 按钮列 x529–785 全高 luma：39.0–40.7 → **48.9–51.1** ‖ 53.3（1.34×→
      **1.07×**）；三行分带 r0/r1/r2：28.1–28.6 / 39.8–45.4 / 48.6–48.7 →
      **27.6–27.8 / 36.4–40.9 / 82.6–84.6** ‖ 78.6/35.4/45.9（Δ −50.2/+7.2/+2.8
      → −50.9/+3.2/**+37.7**：r2 由基本吻合变为过亮）。
    - 旁证 bright：15,569–15,850 → **23,017–23,631** ‖ 238,508（15.2×→10.2×）；
      全帧均 RGB：(48.9–50.1, 42.5–42.9, 40.7–40.8) → **(62.6–63.7, 55.3–56.0,
      52.2–52.9)** ‖ (102.5,106.8,126.8)（2.07×/2.50×/3.11× → 1.62×/1.92×/2.41×）。
  - **帧面非持平**：修正前 5 帧 ↔ 修正后 5 帧逐像素差 **69.31–69.48%**（25 对；
    同包内互差：修正前 4.4–15.0%、修正后 0.0–15.9%）；宏格 luma 组均值差（修正
    前→后）底带 +55.1/+47.1/+36.7/+29.2、中带 +12.3/−8.7/−4.4/−1.4、上带
    +0.2/−7.5/+2.2/−3.4；12×4 剖面：y450–500 段 c0/c1/c2 +112/+95/+69（c3 +2），
    y500–550 段 c0–c2 由 0–35 升至 46–95；上带 c1 近黑（修正前 y150–250 luma
    2–6；修正后 y50–200 luma 3–4）。
  - **取景变化与契约尺度一致**（描述性旁证，不反推实现参数）：一维亮度剖面拟合
    post[u]≈pre[c+(u−c)/s]（c=帧中心）——纵向最优 s=**1.370**、横向 s=**0.780**
    （s=1 时残差 17.48/15.48 → 14.00/14.58）；契约隐含（e0295 asm 式，fov=1.047：
    修正前 vFOV 48.0°/hFOV 36.9°→修正后 36.0°/46.8°）=纵向 1.3703/横向 0.7708
    ⇒ aspect 修正已按 w_over_h=800/600 契约生效（纵向放大、横向收缩）。
  - 在盘修正后单帧 `mm.s2`（11-23 11:12，a4b6b4b8 工作树，sha `bf019fd8…`）读数
    落在本轮修正后区间内或紧邻（15.4/6.6/20.1 等），与修正后 5 帧逐像素差
    17.6–18.8% ⇒ 同一帧族。
- **C1 当前 main**（就地包 `1a505323` ×5）：上带 16.0 / 6.7–6.8 / 19.4；中行首格
  (87.3–88.5, 79.4–80.3, 73.8–74.5)；按钮列 50.0–51.0（27.6–27.7 / 38.6–40.8 /
  83.9–84.6）；bright 23,334–23,625；全帧均 RGB (63.0–63.6, 55.6–56.0, 52.5–52.8)
  ——全部落在 C0 区间内或紧邻；与隔离包 5 帧逐像素差 5.31–15.82%（=同包互差
  同一范围）；剖面拟合同值（1.370/0.780）⇒ 基点与当前 main 菜单首帧等价，下述
  判定对两者同成立。
- **判定（核心产出）——三态：非持平、未收敛（部分恶化）**：
  1. 上带（天空带）：**未收敛，中格恶化**——三格差距 8.5×/25.7×/7.2×（同机修正
     前 8.7×/12.3×/8.2×；第 37 轮 8.5×/12.0×/8.1×），c1 均值 14.05→6.75。
  2. 中行首格：**亮度向参考收敛、色序不变**——luma 差距 2.25×→1.91×（第 37/39
     轮 2.19×/2.21×）；R>G>B 未变。
  3. 按钮列：**全高均值收敛系叠加假象**（1.35×→1.07× 来自背景亮带下移），分带
     结构恶化——r0 仍差 2.8×，r2 由 +2.7 变 +37.7。
  4. **aspect 是否当前差距主因：否**。倒置是真缺陷且修正确已生效（修正前后 69%
     像素不同、剖面尺度=契约值），但天空带在修正前后都不在画面内、修正后中格
     更暗 ⇒ 剩余主差距（天空带缺失）成因在别处。**下一候选=E-0295 未决④**（up
     源域 +0x168/+0x16c 越 0x164 记录界；运行期一次定点转储可闭）；契约候选②
     （基B 槽21 值）③（带渲染基对取值面）并行在档（第 38 轮、e0295.md 落码契约）。

### DoD 复核（第 40 轮；D1/D3/D5 沿第 39 轮未重判，仅 D2/D4/D6 按本轮输出重判）

- D2 渲染一致面：**红**——窗口呈现链绿（MM quads=165、SUBMIT-AUDIT 15 跑同）；
  像素一致面：aspect 修正已按契约生效，但天空带未入画（上带三格 7.2–25.7×、
  中格恶化）、按钮底带过亮（Δ +37.7）、全帧均 RGB 我方低 1.6–2.4×（修正前
  2.1–3.1×）。
- D4 menuflow 集成：**绿（测试面——本轮未重跑全量门，任务书未列；沿第 39 轮
  284/2844/0 及其后各刀自报全量 a4b6b4b8 2850/0、battle R27 2856/0）；REPRO
  分项=在档口径 match、实质未验**——基点与当前 main 各五跑同型（紧连 match=
  空比对；强制重链接三链三哈希，仅 20/24 字节链接元数据）。REPRO 基线
  `faaa6080…`〔第 39 轮，他机〕→**`fd649b09…`**（source `1a505323`；基点
  `dab0939c` 隔离包=`f02a2a07…`；本机线另有 `4c348ef5`〔b8146ec7〕）。
- D6 验收材料包：**已按本轮基线更新**（`evidence/harness/menu-acceptance-
  20261119.md`：头注+基线行+行 8/11/12+差异报告新增行 14+第四节重判）——状态
  待外部：用户目测新预览包（`fd649b09…`）并裁决像素面验收口径。

### 未决项（第 40 轮）

- ①（沿，第 39 轮①）REPRO 实质不可复现——补注：构建目录路径入包
  （`glutin_wgl_sys` 生成件绝对路径），内容哈希跨目录不可比；修法归用户裁决。
- ②③④（沿）屏 7 贴图链读缺失／首帧 dump 非确定（本轮同包互差 0.0–15.9%，
  出现两跑逐位相同=离散相位）／默认门禁不覆盖预览包特性集。
- ⑤（销）第 39 轮⑤「aspect 修正须先落 main 再复验」——本轮已复验。
- ⑥（新）参考图不在本机：参考侧读数引台账在档值未重算；如需本机重算须提供
  `reference-user.png`。
- ⑦（新）主目录多窗在途时，就地打包须等 `crates/` 干净；本轮以隔离 HEAD 树
  先行取基点结果（零触碰他窗文件），可作后续复验窗配方。
- ⑧（新，取证面）up 源域 +0x168/+0x16c 定点转储=运行期动作，本窗（零 War3.exe
  启动）未做，归取证/运行期窗按 AGENTS 2026-11-13 15:58 令口径或他机执行。

### 产物留存（`.local/menu-reverify40-20261124/`）

- 脚本：`gapgrid.py`（读数）/`vprofile.py`（剖面拟合）/`exe-diff.py`（PE 逐字节）/
  `judge.py`（倍数表）/`b-run.sh`·`b-iso-run.sh`·`c-capture.sh`·`build-docs.py`。
- 帧：`prev1..5.s2`（修正前对照）/`post1..5.s2`（基点隔离包）/`cur1..5.s2`（当前
  main 就地包）/`mm1123.s2`（在盘修正后单帧副本）；各跑 `.log/.meta/.exit`。
- 读数：`gapgrid-main.txt`·`gapgrid-final.txt`·`judge.txt`·`vprofile-main.txt`·
  `vprofile-cur.txt`·`frames-summary.txt`。
- 打包：`b-run1..5.*`·`b-iso-run1..5.*`·`b-iso-sync2-1a505323.*`·
  `exe-relink-{A,B}.exe`·`exe-inplace-relink-{A,B}.exe`·`exe-iso-1a505323.exe`·
  `exe-prev-b8146ec7.exe`·`manifest.prev.txt`·`exe-*diff*.txt`。
- 隔离 HEAD 树 `src-head-dab0939c/` 收班已清理（可再生：构建输入=主目录盘面拷贝，
  在途文件以 `git cat-file --filters` 还原；构建缓存 739MB）；留存样本包
  `pkg-iso-dab0939c/`（exe=`f02a2a07…`）与 `pkg-iso-1a505323/`（exe=`4ad39158…`，
  对账用同步构建），清单取自当时 run 记录。
- 提交：`e6003061`（台账纯行尾归一 LF）+`989c1a51`（第 40 轮四文件）+本补记；
  收班推送 `origin/main`。

## 第 41 轮（2026-11-24，菜单像素面取证与运行期观察窗——纯取证零码：未决④写方+候选②③ 静态判定+新候选⑤相机相位；三候选均非根因，停轮待裁决）

- 任务：用户令——只取证登记不写消费代码；静态臂先、运行期臂后（运行期须先向用户说明启动次数/按键次数/机器并取得明确同意，无同意只交静态臂）。零 `crates/` 触碰、零 War3.exe 启动/attach。REA job×21（`evidence/jobs/job-e0295{r..al}-*.json`）→ raw×21（`evidence/raw/`，文件名与 sha256 逐份见 `e0295.md` 增补注记六）；解析/探针脚本×4（`evidence/parsers/`）；摘要×3（`evidence/summaries/e0295r-updomain.txt`〔断言 45/45〕、`e0295-menu-node-flags.txt`、`e0295-sky-phase-coverage.txt`，均双跑同 sha256）；产物 `.local/menu-evidence41-20261124/`。
- 基点：开工 `git fetch` 后 HEAD=origin/main=`24630e50`，`989c1a51`/`a4b6b4b8` 均为 main 祖先。轮中他窗落两笔（`5af67d97` window_stage 行尾守卫、`83c27ac4` 对局 R29），未触本窗目标文件；记账基=`83c27ac4`。基准身份 Game.dll `e04d1716…09d0c3a`/War3.exe `487622df…e5e0f2` 与 EVIDENCE 逐位同（二十份 raw subject 逐份钉同值）。
- 证据：E-0295 增补注记六（事实⑰–㉓+三候选判定+勘误汇总+未决现行汇总）；E-0297「勘误（E-0295 增补注记六回写）」；EVIDENCE 索引行 E-0295/E-0297 增补 token；TRACKS 六处菜单面前沿指针同步到本轮。
- 启动次数与用户同意记录：**War3.exe 启动 0 次、探针 0 次、用户按键 0 次**——运行期臂本提交未执行（静态臂收口后向用户请示执行机器/次数，见文末「运行期臂请示」；未获同意前不动）。
- **定谳（三候选判定——本轮核心产出）**：
  1. **未决④ up 源域：不是根因（静态）**。相机记录类=`CCamera` 0x170B（任务书所称「FUN_6f04f200 相机记录构造」实为引用计数取柄）；「0x164 记录界三证」所证类=`CRibbonEmitter`（类误认）；越界三解释=「记录实际更大」成立，ESI 错位/读相邻元素均否。up 公式（对 `FUN_6f190210` asm 的符号演算）=三角度轨 sin/cos 组合，其中唯轨 id5 产生滚转；转换站 `FUN_6f13f240` 把 id5 静态置 **0.0f**、id0/id6 缺省 0 ⇒ 菜单相机 up=(0,0,1)=ẑ 精确，基 A 与我方 `look_at_d3d_z_up` 逐元素等价。
  2. **候选② 基 B：不是根因**。复合站字节=`GL_MODELVIEW=基A·基B`；呈现环每视口基 B←恒等，模型带每 geoset 前=恒等（静态顶点）或调色板条目原样（单骨 rigid）、画后（顶点模式字=0 时）复位恒等。基 B 十七站中模型/粒子/设备/UI 带可达的十三站逐站读体=恒等行常量或整 12 浮点矩阵原样（含补刀 job `al`：`FUN_6f13a780`/`6f0df070`/实例渲染 `FUN_6f19dff0`），**无「去平移」形**；世界带四站未读体=不在菜单路径。
  3. **候选③ 相机基对/穹顶基：不是根因（两问皆否）**。`FUN_6f18ea90×2`=相机轨 #7/#8 的 eye/target 位置 vec3，流向节点求值（`FUN_6f12f0a0(scale,&eye,&target)`），非槽 20 的 12 浮点基；`CSpriteUber_::Draw` 体内 18 个 CALL 无任何基/投影安装；穹顶三件绑纯 Bone 节点 `Cylinder05`，两模型全无 CameraAnchored(0x80) 节点。
  4. **新候选⑤=对拍帧不在同一相机相位（强候选·未证）**。生效模型 `MainMenu3D_exp.mdx` 的 `Camera02good` 有两相位——`Stand`[0,33333)：eye=(4204.58,506.31,414.76) 仰角 5.0°，覆盖率光栅上带空 71.1%（与我方帧形态吻合）；`Stand Alternate`[95333,128667)：eye=(5775.60,497.79,2155.45) 仰角 29.1°，**三带 100% 为天空幕 `geoset[14]`**（与参考图读数形态吻合：上带亮天空渐变 135–173、中行首格 (153,153,176)）。即参考图疑摄于 `Stand Alternate`，我方取帧为 t≈0 的 `Stand`。未证两项：参考图相位；原版菜单背景的序列选择/时间推进（E-0235 未决①、E-0282 域）。
- 顺带闭合与勘正（详见两档）：未决③ 闭（+0x3c=文件 position、+0x64=文件 target，前向=target−position）；E-0297 增补事实④⑨⑮⑱ 与运行期注记二五处勘误/候选（0x164 类归属；`FUN_6f133580`/`FUN_6f132530` 非相机域；「(0.501,0.866)=sin/cos(fov/2)」数值指纹合乎 (cos fov, sin fov)；near 文件域 331）；E-0274/E-0276 槽 11「相机眼位覆写」读法勘正；E-0189「引擎侧无独立相机表」勘误候选。
- 验证：`cargo test -p war3 --test evidence_index_format` **5 passed / 0 failed，EXIT=0**（工具链 `D:\c-migrated`，cargo 1.96.0；日志 `.local/menu-evidence41-20261124/evidence_index_format.log`）；REA 双跑 21/21 job 逐 call 规范化摘要全同；三摘要双跑同 sha256（`48346190…1d01`/`044b36a6…e5d`/`786fc0f1…d7f`）。零 `crates/` 触碰，全量门未重跑（本窗不改码）。
- 坑实录：①手算 CALL rel32 进位错（`0x6f0cb4bb+0xB9A45=0x6f184f00` 误算成 0x6f185f00）致一投作废——分支目标一律程序复算；②仅作函数指针被引用的地址（0x6f0cb4a0）在 Ghidra 无函数定义，`file-offset:` 选择器亦不建函数——改 `read_bytes` 字节直读并与盘面 Game.dll 同偏移逐字节对合，登记口径注明「字节直读」；③**伪码隐藏 EDX/ECX 致三处类推错**（Draw 的读序 #7→#8 与 `FUN_6f76f9b0` 的 8→7 相反、`FUN_6f12f0a0` 实参序、`FUN_6f0a3880` 的 this=帧对象），入库前逐条回 asm 才纠正——隐寄存器一律 asm 为准；④语料线格式首稿自创（flags 位门控轨、子块带 size 域）两度解析失败——改引在库 E-0235⑦ 与 `model.rs` 既有格式后一次通过；⑤`cut -c` 按字节截 UTF-8 致整段输出乱码；对 1804 个 raw 展开 `grep` 返回全零（疑参数表超限，`2>/dev/null` 吞了报错）——大目录检索走 Python；⑥本机无隔离副本、无参考图（均在用户真机），运行期臂须先问机器；⑦正文一度写「基 A/基 B **全部**写站无去平移形」，自查发现只读了子集——补 job `al` 读闭模型/粒子/设备带，措辞收到「已读体 N 站/未读 M 站」的实计范围（全称结论须先枚举再下）。
- 未决（本轮现行）：①候选⑤的验证=同相位对拍（我方以 `Stand Alternate` 相机取帧对读参考侧读数；输入值见 `e0295.md` 注记六）与原版菜单背景序列选择/时间推进取证——**去向归用户裁决**；②轨 id0/id6 的关键帧绑定与运行期值；③near 文件域 331 与运行期注记 100.0 的出入（`CAMERA_NEAR_RUNTIME_100` 的依据待核）；④`Stand` 相位上带 26% 的 Billboarded 面片 `geoset[7]` 我方是否消费；⑤up 源域运行期核实（可选，预期 +0xf0/+0xf4/+0x168/+0x16c=1.0/0.0/1.0/0.0）。
- 下一写码窗入口：**无**——三候选均非根因，按任务书停轮、不自开新一轮；去向（同相位对拍／序列选择链取证／运行期核实／其它）交用户裁决后另开。
- 运行期臂请示（待用户答复）：目的已由静态臂降为「可选核实」（读 CCamera 记录 +0xf0/+0xf4/+0x168/+0x16c 及三角度轨，预期全为 1.0/0.0/1.0/0.0/0/0/0，并核 near=331 抑或 100）。需用户定三项：在哪台机器做（本机无隔离副本，须从 testdata 重建；参考图与 instA 副本在用户真机）、启动次数（建议 1 次，双跑则 2 次，单批≤5）、物理按键次数（每次进入主菜单需用户按 1 次）。口径只认 AGENTS 2026-11-13 15:58 令。
- 产物留存（`.local/menu-evidence41-20261124/`）：`double-run.json`（双跑清单）、`raw-manifest.json`、`run2-paths.txt`、`run-al-paths.txt`、`parse-run{1,2}.log`/`parse-final.log`、`probe-run{1,2}.log`/`sky-run{1,2}.log`、`summary-draft{,-2}.txt`、`menu-node-flags-{1,2}.txt`、`sky-phase-coverage-{1,2}.txt`、`evidence_index_format.log`、正文底稿 `e0295-note6.md`/`e0297-corrigendum.md` 与一次性拼接入档/补丁脚本（`splice_docs.py`/`patch_*.py`/`new-tail.py.txt`/`e0297.blob`）。run2 raw 留共享 spool（`out-2026112412143x..55-e0295*-*.json`、`out-20261124130021-e0295al-*.json`，不入库）。

### 第 41 轮收班补记（2026-11-24）

- 提交 `d02ca15b`（54 文件：job×21 / raw×21 / 脚本×4 / 摘要×3 / `e0295.md` 增补注记六 / `e0297.md` 勘误节 / EVIDENCE 两行 token / TRACKS 六处指针 / 本台账）经 window_stage 临时 index 落 main 并推送，`origin/main` 核对同值。回读核对：`e0295.md` 入库形纯 CRLF 保持；`e0297.md` 的 HEAD blob 为混合行尾，走「HEAD 字节+本窗 LF 增量」预构造 blob（仅追加 LF 行）；`EVIDENCE.md` 仅 E-0295/E-0297 两行变、`TRACKS.md` 六行变、三档纯追加；零他窗文件卷入。
- **运行期臂用户同意记录**：收班时已向用户发出请示（四选项：本机一次启动两项并做〔未决④定点核实+候选⑤相位时间线〕／本机仅做原计划定点转储／不做运行期只交静态臂／他机执行；各选项均写明启动次数 1–2 次与每次物理按键 1 次），**用户未答复 ⇒ 未取得明确同意 ⇒ 未启动 War3.exe、未挂探针**（启动 0 次、按键 0 次、注册表未触碰）。按任务书只交静态臂；上列选项与候选⑤的去向待用户裁决后另开窗。
- 本窗未做：全量门未重跑（零 `crates/` 触碰）；D6 验收材料包未更新（纯取证轮，无新预览包）。

## 第 42 轮（2026-11-24，菜单像素面同相位对拍与运行期相位观察窗——候选⑤裁决执行：我方侧对拍证伪+原版侧零切换；B1 `--time-offset` 诊断参数落码；C 臂 1 次启动〔用户同意〕）

- 任务：用户令（任务书）——候选⑤（对拍帧相机相位，第 41 轮停轮待裁决）按「同相位对拍（B）+原版运行期相位观察（C）」执行；主体只验证/量化/记账；全窗唯一码改=预览工具取帧时刻诊断参数（B1）；零 REA job、不写消费/行为代码。任务书前提按台账第 41 轮记载写，以现场为准。
- **基点**：开工 `git fetch` 后 HEAD=origin/main=`b3d5775f`，`d02ca15b`/`b3d5775f` 均在 main（任务书两项前提可见）；轮中 origin/main 零前移（收口前复 fetch 核 0 0）。基准身份：testdata War3.exe `487622df…e5e0f2`/Game.dll `e04d1716…09d0c3a` 逐位符；隔离副本 instA 两哈希逐位符（本机在档，11-22 建副本）。
- **任务书前提不符（如实单列，不补造）**：安装目录 `D:\Game\Warcraft III-1.26\` 的 war3.exe=**1.26.0.6401 真壳**（`28173101…`，471,040B，2011-03-19；`09_war3.exe` 为其同哈希拷贝）≠基准 `487622df…`（1.27.0.52240）——安装目录中**不存在**基准哈希壳；Game.dll=e04d1716 逐位符。处置=单列登记（用户 2026-11-23 四窗先例口径）：不挡 A/B（零 War3.exe）、不挡 C/D（运行对象=instA，从不从安装目录启动）；参考图/39 轮脚本/instA/外部工作区四项本机全在档；cargo 在 PATH（本机无开发机 D:\c-migrated 问题）；注册表 InstallPath 开跑前读值=HKLM_WOW64 `D:\Game\Warcraft III-1.26\`（HKCU 空/HKLM 主视图无键），跑后复原复核同值。
- **启动次数与用户同意记录**：①C 臂开工前 AskUserQuestion 明示（启动 1–2 次原版、每次物理按键 1 次、驻留约 3 分钟、窗口模式+移出全部显示器、只读探针、外部 taskkill、注册表现值复原）→用户选「做 C」；②C 实跑 1 次启动（PID 42388）+用户物理按键（时刻未仪器化）；③C4 第二跑征询→用户选「不跑了，收口入档（推荐）」。合计：War3.exe 启动 1 次、探针 1 次、taskkill 1 次、残留核查零、注册表复原核验同值。D（原版帧捕获，须窗口在屏）未征未做。
- **A 同机基线桥（零 War3.exe）**：
  - A1 重打预览包：run1 EXIT=0 但 **REPRO「match」为假**——`war3rs.ps1` package-milestone 写死读 `target\release\menu_preview.exe`，而 `.cargo/config.toml` 已钉 `target-dir="target2"`（24630e50，2026-11-24 用户裁决）⇒ 脚本把盘面第 39 轮旧产物（`faaa6080`，mtime 11-23 21:26，fb8c2d82 代码）当新包拷入 dist 并写了不实 `source-commit=b3d5775f` 清单；真实新包=**`target2/release/menu_preview.exe` sha256 `ad9e344358315ecfd32995430d5cd6b968981534eac484737ff9f7508751370e`**（9,432,576B；103 crate 冷编 2m09s；`war3` lib 13 warning）。处置=手工纠正 dist/清单（dist 为 gitignore 本地物）；**war3rs.ps1 路径失配=报备待修**（本窗码改范围仅 B1，不动）；第二轮 package-milestone 未跑（脚本失配下第二次只会再报假 match，无信息量）。
  - A2 取帧×5（包 `ad9e3443`）：EXIT=0×5；SUBMIT-AUDIT 全同（165 quads/27 draws）；adapter=RTX 3060 Vulkan；五跑互差 3.0–5.0%=在档非确定族。读数落回第 40 轮 C1 区间（跨 GPU 差：上带 ≤3.7%、中行首格 R +4.2%、bright +1.5%——差距结构未变：上带我方 ~16/6.5/19 vs 参考 135/173/141，天空带缺席不变）。
  - A3 参考侧重算（decode-ref.ps1）：五项读数+bright **逐项复现在档值**（135.28/173.36/140.92、(153,153,176)、53.28=78.56/35.39/45.89、(102.5,106.8,126.8)、bright **238,508 精确**）——bright 口径经本轮回写定谳=`[::2,::2]` 采样 luma601>140 计数（第 39/40 轮即席计算未留脚本，本轮补档 `.local/menu-compare42-20261124/bright.py`）。
- **B 同相位对拍（候选⑤·我方侧）**：
  - B1 落码：`menu_preview --time-offset <ms>`（`MenuConfig.time_offset_ms` u64 缺省 0；window.rs 背景+角层两处动画时钟注入点 `t += offset`、背景相机 DUMP-CAM 诊断旁印；game_client 穷举构造补 0）。默认路径逐位不变（+0.0f 恒等；实测 b-t0（offset=0 诊断版）读数落 A2 区间、互差 6.95% meanAbs≈0.6=同族墙钟抖动）。工程诊断面，不进任何契约。
  - B2：t=110000 ×5（DUMP-CAM 五跑**全部精确落 Stand Alternate** eye=(5775.60,497.79,2155.45) at=(338.22,343.60,5179.91)——相机注入面无争议）+t=50000/t=170000 各 1（飞行中 eye=(25863.44,414.84,7004.26)/回程后 eye=Stand）+t=0 诊断版 1 跑（DUMP-CAM=Stand+near=100〔我方 `CAMERA_NEAR_RUNTIME_100`——与原版 331 不符见 C〕）。
  - **B3 判读（预登记规则逐项；候选⑤我方侧证伪——本轮核心产出）**：t=110000 上带三格 luma **23.27/18.64/17.85**（门槛 ≥100——不满足）、中行首格 (60.6,48.0,45.8) 暖色（不满足）、bright **870**（骤降 96.4%，方向相反——不满足）、全帧 (58.4,46.3,44.6)（不满足）⇒ **四项全不吻合，相机对准天空幕相位仍无天空，候选⑤在我方侧证伪**。旁证：alt 五跑两两逐位相同 0.000%（高原相机=常量键；对照 t≈0 臂 3–5% 抖动族）；各臂读数互异排除空帧伪影。B4 残差表=任务书「吻合时追加」，证伪不适用免。
- **C 运行期相位观察（原版；E-0297 运行期注记三承载）**：
  - 配方：instA `-window -opengl`→窗口移 y=-30000（3s×5ms 巡视+全程 200ms 巡视）→≥5s 后最小化→SW_RESTORE（foreground 核实过）→只读探针（外部工作区 `menu42_phase_probe.py`：Toolhelp/OpenProcess(VM_READ|QUERY)/VirtualQueryEx/ReadProcessMemory）→外部 taskkill 收进程→注册表复原→残留零。Game.dll 运行基 0x5a970000。
  - **定点①（未决④域+near 出入）**：CCamera vtable（=基+0x964aac）堆扫两命中（0x24680080/0x246801f8，均 Stand）；全 0x170B 转储：**near +0xcc=331.0（文件域）**、**+0x8c=100.0（轨 id1 ctor 缺省）**⇒ **E-0297 运行期注记二「near=100」定谳=误读 +0x8c**（w41 勘误候选坐实；`CAMERA_NEAR_RUNTIME_100` 运行期依据即此误读——**消费侧勘误候选**，归写码窗）；fov 轨=(1.04656, 0.500552, 0.865707)=(fov,cos fov,sin fov) ✓（注记二「sin/cos(fov/2)」误标证否）；far=70000 ✓；三角度轨（a0/a5/a6）全中性 0/1/0 ⇒ **up≡ẑ 运行期证实**（E-0295 事实⑲坐实）。
  - **定点②（相位时间线）**：≥10Hz×234s（2819 样本）：全局眼位/CCamera+0x3c **恒 Stand 零切换**；无飞行、未达 Stand Alternate、无回程（3 位小数精度；11-22「第 4 位小数微扰」低于本探针精度未复测到）。屏枚举（GlueMgr+0x180）自首样本恒=2；环形带 5→7（t+21.4s，疑按键记录）。**「未观察到切换」≠「永不切换」**；与 KCTR 键结构对读，眼位恒 Stand 与「引擎按所选序列循环求值（t mod 序列长，跨段键不经过）」模型一致——序列选择/时间推进=E-0235①/E-0282 域（取证窗向量）。**参考图相位来源更悬置**：本跑条件下原版不进入 Stand Alternate，而参考图形态合乎该相位——两问并存。
  - **Title 门异常观察（未定谳）**：首样本（激活+0.0s）即 scr=2/ring=5——未观测到 Title 相位与「菜单前=全零」环态；按键时刻未仪器化，scr=2 早于可测按键的解释未定（创建期焦点下早按键候选 vs boot 直达 MM 候选）；「按键→MM 时延」本跑不可测，如实留未决。
- **收口三态判定**：候选⑤=**我方侧证伪（B）+原版侧零切换（C，未观察到≠永不）**——「B 吻合且 C 观察到 Stand Alternate」不成立，候选⑤出列；天空缺失根因转两问：①**我方穹顶渲染面**（geoset[14] GPU 零贡献 vs CPU 光栅 100%；候选=背面剔除朝向/未进渲染集/材质未施）②**参考图相位来源**（原版序列选择链，E-0235①/E-0282）。按任务书收口条款=B 证伪→列可选去向交用户裁决（已当面交付报告）。
- **下一窗入口（可选去向，交用户裁决）**：①写码/取证=我方穹顶渲染不可见根因（渲染消费面：geoset[14] 是否进渲染集、背面剔除朝向、材质施加）；②取证=原版菜单背景序列选择链（E-0235 未决①/E-0282 域，投 REA job 窗）；③写码=near=331 消费勘误刀（`CAMERA_NEAR_RUNTIME_100`→文件域 331，连带 SceneCamera::from_first）；④参考图复摄（用户配合，D 通道窗口在屏须另行授权）。
- **验证**：`war3rs.ps1 test` 第一轮 **EXIT=101**（本窗 game_client 编辑吞 `};` 事故——python heredoc old 含两行/new 漏写回闭合行；当场修复）→第二轮 **EXIT=0，287 结果块 2912 passed / 0 failed / 0 ignored**（`.local/menu-compare42-20261124/full-test2.log`；第一轮 full-test.log 留档）。全窗零 REA job。
- **坑实录**：①python heredoc 批量编辑吞闭合行（old 含两行/new 少写回一行）→编译期 unclosed delimiter 拦全量门——批量编辑 old/new 逐行数对齐即撞网；②war3rs.ps1 与 .cargo/config target2 钉定失配=打包产物身份事故（假 REPRO match+不实 source-commit）——打包后必须核产物 mtime/哈希与 source 一致；③探针 f3() 3 位小数舍入吞 11-22 所记第 4 位小数微扰——采样精度要匹配在档现象量级；④安装目录壳与基准壳不同版（1.26 真壳 vs 1.27 基准壳）——任务书「安装目录」前提在现场未必成立，以 instA/哈希核对为准。
- **未决（本轮现行）**：①我方穹顶渲染不可见根因（上）；②参考图相位来源=原版序列选择链（E-0235①/E-0282，取证窗）；③near=331 消费勘误（`CAMERA_NEAR_RUNTIME_100` 退役候选，写码窗）；④Title 门异常（boot 直达 MM？创建期早按键？——未定谳；下轮运行期跑前先钉按键时刻仪器化）；⑤第二跑未做（用户裁决不跑；「零切换」的普适性未证）；⑥war3rs.ps1 target2 路径失配待修（一行路径修复，归工具小刀窗）；⑦原版 CCamera 第二对象（0x246801f8）归属（模型双相机？基档+exp 双模型？）未追。
- 产物留存：`.local/menu-compare42-20261124/`（帧/日志/脚本/blob 底稿全在）；运行期产物外部工作区 `D:\tools\war3-runtime-ws\out\menu42-{phase.jsonl,ccam-dump.json,probe-console.log}`（不入仓）；探针源码不入仓（15:58 令）。

## 第 43 轮（2026-11-24/25，菜单背景序列选择与时间推进取证窗——E-0302·纯取证零码：第 42 轮两悬置收口）

- 任务：用户令（任务书）——原版主菜单背景「序列选择与时间推进」链取证，回答第 42 轮两悬置（原版何时选哪条序列；动画钟如何推进、t mod 序列长与否、跨段键是否经过）+参考图相位来源静态边界。四问逐一给证据级答案。零 `crates/` 触碰、零 War3.exe 启动/attach；任务记录 `.zcode/plans/menu-evidence43-20261124.md`；产物 `.local/menu-evidence43-20261124/`。
- 基点：开工 `git fetch` 后 HEAD=origin/main=`7ceaefb0`。基准身份 War3.exe `487622df…e5e0f2`/Game.dll `e04d1716…09d0c3a` 逐位符（11 raw subject 逐份钉同值）。共享热桥 driver pid 26348 全程同目标。轮中他窗在途：`.gitignore`/`crates/`×7/`docs/EVIDENCE.md`（E-0294 行）/`e0294.md`——本窗零触碰；EVIDENCE 索引行按「HEAD 字节+本窗增量」预构造 blob 提交（通道 B）。
- 查库先行（零重投）：E-0276②（采样核结构）、E-0282 G/I/N（施加带+谓词门+推进判读）、E-0299⑤（U-B-3 机制+「写方不投」）、E-0235 ak/al..ap（姿态链/装载带）、E-0295 注记六㉓（SEQS 区间语料）、E-0297 运行期注记三（234s 零切换）、e0299c/e0276l..p/e0282f/i/e235f/i 在库 raw 复读（FUN_6f789eb0/9830/a940/aa80/c280/12f7e0/ec90 等）——**真空洞=态写方全集+时间生产方**，本窗投满。
- 取证：REA 11 job（`evidence/jobs/job-e0302{a..k}-*.json`→raw×11，sha256 入 `e0302.md` 账本表；**双跑 11/11 逐 call 规范化摘要全同**）；零桥探针两件（`e0302-probe-seq58-time.py`：+0x58 字节读写站 5/17+shl4 时间槽 2+imul8c 10；`e0302-probe-seq58w32-vt.py`：dword 写形态 296 站带域归类+四函数绝对地址全文件零出现；均双跑同哈希）；断言摘要 `evidence/summaries/e0302-seqclock.txt` **48/48 双跑同 sha256 `b824f3b8…`**。
- **定谳（四问——本轮核心产出）**：
  1. **装载时选序列：不选**。CAnim ctor（`FUN_6f780f50`，vtable 直名）态字节 +0x58 清零→缺省态 0=SEQS[0]=Stand；装载工厂链（`FUN_6f785920` HANIMDATA→CAnim+`FUN_6f7781c0` Reset）无选择调用；+0x58 写方全集={ctor 清零, `FUN_6f784260` 赋值拷贝, `FUN_6f77b8e0` SetSequence}（dword 形态 296 站带域归类后真写方仅此三类；六新站逐一排除=流反序列化域/字体/异对象）。
  2. **序列时钟**：`CSpriteUber_::Draw` asm 双门——sprite 旗标 bit0x20000→`FUN_6f12ee90`→`FUN_6f77a340`→`FUN_6f77a1e0(now=FUN_6f154930()=DAT_6fbdabe4)`（**呈现环每帧写的全局毫SMS**，写方 caller 含 0x6f175584∈FUN_6f175550）；bit0x40000→`FUN_6f12faa0(树,[0x6fbe3d70])` 显式时刻支（游戏侧写）。**均非媒体时长**（E-0270 媒体时长域=UI case timer，两域分立）。推进：`dt=(now−last)×1.0×rate`（rate=1.0 ctor 缺省；bit0x20 首帧门 dt=0；全局 OR 掩码 0x6fbee63c=0）→`FUN_6f77ba30`：**循环序列=真模回绕 `FUN_6f77be00`（t≥0?t%len:len−(−t)%len）；非循环（0x8c 旗标 bit0）=钳尾+bit31 停活+端回调**；时间存「区间起点+帧内时间」绝对轴。**跨段键=结构性不经过**（区间外键不属于任何 0x8c 记录区间）——C 臂「234s 恒 Stand+第 4 位小数微扰（Stand 区间内 t=33/1333 抖动键反复穿越）」机制级解释闭合；E-0297①「0x3c 带空」与「相机逐帧微扰」张力消解（Draw 直呼 12ee90 不经 7637e0 环）。
  3. **Stand Alternate**：机制在——`FUN_6f77b2d0` 加权随机挑选器（权重=0x8c 记录+0x10 float=SEQS rarity+rand()/32767）+`FUN_6f77a450`（候选槽 0xc 条目门）→b8e0（含相位携带 `FUN_6f77a5b0`）；**但唯一入口 `FUN_6f12fa10` 静态零引用**（xrefs=[]+绝对地址 dword 全文件零出现=非 vtable 槽无函数指针）⇒ **1.27 二进制内不可达=菜单永不切换**；回放/存档反序列化域（`FUN_6f766dc0/6f766f90`）可从流恢复含 +0x58 对象=候选通道不在菜单路径。
  4. **参考图相位（静态边界）**：菜单态恒 Stand（静态+运行期双证）⇒ 参考图（读数形态=Stand Alternate）不能由菜单正常播放产生；候选=非主菜单态拍摄/回放恢复通道/未证动态通道——复摄核实归 D 通道窗（任务书明示）。
- 落码契约（消费归写码窗，`e0302.md` 全文）：装载不选（态=0=Stand）；每帧 `t += (now_ms−last_ms)×rate`；循环序列帧内 mod (end−start)（真模）；非循环钳尾；首帧 dt=0；采样按区间相对时间。与现行 `anima.rs`「period=首循环序列区间」承载兼容。
- 勘正三则（跨条目，字节事实不变）：E-0276②「每序列当前时间」精化=绝对轴值；E-0282N「时间推进收敛于采样族自身」勘正（推进真身=a1e0）；E-0299⑤「写方不投」补正面（本窗投毕）。
- 坑实录：①首扫漏 dword 写形态（89/C7 连带覆盖态字节）——写站穷尽前全形态扫描；②`shl r32,4` 窗扫=时间槽访问形钥匙（x86 无 scale16）；③`FUN_6f7d8206` 写 1 站=字体解析假阳性——带域命中≠域归属；④伪码 undefined4* 指针算术 `+0x16` 元素=字节 0x58 差点读漏；⑤「静态不可达」须 rel32 xrefs+绝对 dword 双口径并测。
- 验证：断言 48/48+双跑 11/11+探针双跑同哈希（详见 `e0302.md` 验证节）；`evidence_index_format` 随提交前回归（本窗零码改不重跑全量门）。
- 下一窗入口：消费刀=menuflow/model_bg 序列选择与时钟按契约落码（含 near=331 勘误刀〔第 42 轮③〕可并刀）；我方穹顶渲染面（第 42 轮①）另窗。

### 第 43 轮收班补记（2026-11-25）

- 提交 `4b9cc076`（31 文件）经 window_stage 落 main 并推送；回读核对检出 docs/TRACKS.md 混入字体线窗在途 TR-FONT 三行（E-0294 消费宣称，其代码/证据档当时未提交）——按「对方成品干净退场」不回滚，补记在任务档；EVIDENCE 索引行走 HEAD 增量 blob 零卷入，索引纪律对 HEAD blob 复验 301 行全过（工作树版含他窗在途，cargo 测试须由其窗收口后重跑）。

## 第 44 轮（2026-11-25，菜单天空根因消费窗——根因①定谳+落码：GEOA 可见度门+通道序勘误+near=331/z 域消费；E-0290 fmt 链 3 job 补录；判读=部分达标停轮交裁决）

- 任务：用户令（任务书，轮号按当时台账末轮顺延=第 44 轮——第 43 轮已被 E-0302 取证窗占用）。主体=根因定谳+落码修复+near=331 消费勘误；零 War3.exe 启动/attach。开发机执行（Intel Arc 130T/Vulkan）。
- 基点：开工 fetch 后 HEAD=origin/main=7ceaefb0；轮中他窗连落多笔（084ad8e8/4b9cc076/bbb6c8e5…），本窗文件零重叠；**主目录他窗在途 `crates/` 红树**（attack_chain 半成品+字体窗 6 件）⇒ 构建/验证全走**隔离树**（`git archive` HEAD bbb6c8e5+本窗 9 文件叠加，testdata=Junction 零拷贝，独立 target2；.local/menu-sky43-20261124/iso）。基准身份 War3.exe/Game.dll 两哈希逐位符（开工核）。
- **根因定谳（GPU 二分，工程诊断法）**：泛化 WAR3_EXP_PART 为部件白/黑名单（渲染器身份门=部件数 18/79/57——E-0301 坑实录「钩子污染角层」配方）逐部件单画取帧 38 张：
  1. 穹顶三件**在绘制集且被画出**（gs[14] 单画 t=110000 全帧覆盖 81.7%/t=0 67.7%）——第 42 轮「穹顶 GPU 零贡献」判读作废；
  2. **压暗源=角层两模型全屏幕面板叠画**（TopLeft 79 件中 73 件带 KGAO 可见度轨、TopRight 57 件中 50 件；SEQS[0] 态应可见 TL 7/TR 11 件）；
  3. **.s2=BGRA**（WINDOW 行补 surface=Bgra8Unorm 实证）——第 39..42 轮读数 R/B 对调成系统性误读（SKY2 均值 (78,81,100) 冷色与我方穹顶「暖色」互换 R/B 后同域=互证）。
- **落码（9 文件）**：`render/geoset_anim.rs` 新模块（按序列分帧采样+㉗位型量化+绘制门；边界=半透明施加未消费〔语料键值仅 {0,1}〕/序列 end 时刻键归属未证/回绕插值未建模）+`model3d.rs`（渲染器逐部件门控+near 文件域+`ndc_z_unit_range` z 域适配+`diag_part_filter` 转正+诊断行）+`model.rs`（Camera 字段改名 far_clip/near_clip）+`render/mod.rs` 登记+测试 3 件（geoset_anim_e0235 新 5 测/render_e0295 勘正 10 测/model_mesh_segments_e0285+model_mdlx_e0235 字段名同步）。`CAMERA_NEAR_RUNTIME_100` 退役。
- **补录循环（E-0290 未决①收口）**：共享热桥 3 job（`job-e0290{a,b,c}-*.json`→raw×3 入库）——fmt→混合档链定谳：`FUN_6f704950(fmt)`→`6f704970`（DAT_6fbedb1c=fmt）→槽38 `6f0e5840`（记录第 6 dword→ctx+0x3a0）→`eb230`（glBlendFunc(SRC[mode],DST[mode])）；13 调用站全反编译=fmt 恒常量 2/参数/查表 DAT_6fa585d0={2×6}——**观测面零 filter 派生值**；菜单带精确绑定站未及（0x6f13 带无直呼，疑经趟+0x4 对象虚表）=沿留，本窗不改现行剥位管线（不写猜测）。
- **D 验收（判读规则预登记如实判）**：t=110000×5 上带 **103.95/86.71/57.18**（真序 BGRA；门槛「全部 ≥100」c0 过/c1/c2 未达）；中行首格 (61.2,64.3,80.3) B>G>R 转冷✓；t=0×5 上带 **74.79/27.11/56.74**（第 42 轮 A2 区间之上=修复引入的 Stand 相位可见变化：穹顶入画+隐藏面板退场+近裁剪归位——原版行为对读：装载态 SEQS[0]（E-0302）+穹顶几何盖带（GPU 实证）+Death 态角层件集，证据链在案；**参考图相位来源问句就此消解**——参考图与 Stand 相位自洽，无需 Stand Alternate，E-0295 ㉓「形态吻合 Stand Alternate」判读降级）。**判定=部分达标**：残差（上带 1.3..2.5×）归三洞=趟色/基色/标量/帧字节亮度链（E-0274 B-窗接口+E-0233② Background alpha 0.5 逆数候选）+菜单路径灯光值（E-0274⑥）+混合档菜单绑定站（E-0290 增补）。按任务书「不硬凑」停轮交裁决。
- **㉓ 探针勘正**：`probe_e0295_sky_phase_coverage.py` PTYP=4 按三角带滑窗展开（契约=列表，E-0285e）——对拍=穹顶结论不敏感（Stand 0%/Alt 100% 两口径同值）、其他 geoset 占比与三角计数受染；近平面「整片丢弃」致 Stand 相位穹顶覆盖被记 0%——「Stand 相位穹顶不可见」行作废；near=100 取旧误读（不影响几何）。
- 验证：隔离树定向 9 套件全绿（geoset_anim_e0235 5/5+render_e0295 10/10+model_mesh_segments_e0285 10/10+drawpass_e0274 5/5+model_anim_e0276 6/6+model_palette_e0260 5/5+render_frame3d 8/8+model_layer_audit 2/2+game_client_menu 9/9）；**全量门=隔离树 `cargo test --workspace`=288 套件 2919/0 EXIT=0**（主目录他窗红树不可用，第 40 轮隔离树配方）；`evidence_index_format` 5/5（主目录）。构建：隔离树 release `84a239a4…b1b86f`（dist 手工更正待提交后重打）。
- 卷入实录（双窗双向，如实记档）：①**EVIDENCE.md 四 token 被字体窗 7d7decaf 卷入**（其 E-0294 消费刀经工作树路径提交时扫入我在途的 E-0295/E-0297/E-0235/E-0290 四行 token——内容已入库无损，本窗不重提不回滚，本笔提交不含 EVIDENCE.md）；②**TRACKS.md 混对局窗 R31 在途两行**（TR-BATTLE 前沿行+battle 台账索引行）——本笔走 BLOBFILE（HEAD+仅本窗两处）。
- 坑实录：①Edit 工具插行继承 CRLF 但 heredoc/python `<<PYEOF` 写 Rust 源会吞反斜杠转义（两次撞网：char literal `''`/raw string）——批量写源一律 Write/文件级脚本；②`grep "a\|b"` 在 Git Bash 双引号下管道歧义致漏检（model_mdlx_e0235 旧字段名漏扫→全量第一轮红）——用两次独立 grep；③隔离树 `git archive` 不带 `.cargo`？带（HEAD 内）；但 testdata 须 Junction（`mklink /J`，清理只可 `.Delete()`）；④war3rs.ps1 target2 失配仍在（dist 手工更正配方沿第 42 轮）；⑤window_stage 行尾守卫表覆盖本窗全部场景（e0297 混合 blob 走 BLOBFILE）。
- 未决（本轮现行）：①亮度链（趟色基色/标量/帧字节写方=E-0274 B-窗接口+Background alpha 0.5 逆数候选）=下一取证主刀；②菜单带混合档精确绑定站（E-0290 增补沿留）；③GEOA 半透明施加/KGAC 色轨（语料外）；④用户裁决：D 部分达标收口口径（含 t=0 读数变化接受度）与亮度链开窗。
- 产物留存：`.local/menu-sky43-20261124/`（gpu1..gpu-fix 帧+日志、probe-out 探针产物、readfix.py/partcov.py/corner_vis_table.py 等读数脚本、iso 隔离树、iso-test*.log/iso-fulltest*.log/iso-build-*.log）。
## 第 45 轮（2026-11-25，菜单像素面亮度链取证窗——E-0303·纯取证零码：六问按价值序，前三问全闭+后三问闭至负结论/单静洞；判读=静态面收口，残差归因转运行期探针班）

- 任务：用户令（任务书=菜单台账第 45 轮取证窗提示词）。基点 29173344（=origin/main，开工 fetch 核）；双哈希逐位符；工作树仅 .gitignore 一处他窗在途（不碰）；号位 E-0303 起（开工索引最大=E-0302）。共享热桥 driver pid 26348 零切桥。
- **E-0303 登记（8 job 26 调用全零 isError+零桥复读约 25 体；摘要 41 断言双跑同 sha256 `c6f58431…`）**。六问结果：
  - **Q1 色基条目写方**：条目=[node+0x20]+趟*0x10 {BGRA 基色 dword，×B/×G/×R 标量}；**初始化=FUN_6f12ae10 {0xffffffff,0xffffffff,1.0f,1.0f}**（标量缺省恒等）；逐帧写方=四记录环族（回调式，callers 九站全空=E-0285④ 族）：c3d0→a520→b710/b7a0 写 KGAC 色轨 RGB 字节+基alpha×KGAO 的 A 字节；c360→c700→d290/d330/cf60 写另一 0x10 步带 @[ctx+0xc4]（对接未拼死=未决②）；c4f0→c730 写调色板带（单位阵初值）。**菜单语料=恒等白（KGAC 3 件除外），色基面不是第 44 轮 1.3–2.5× 残差来源**。
  - **Q2 帧字节数组写方**：**FUN_6f77c440**（E-0235㉗ asm 互证）=KGAO 采样（无轨缺省 1.0）→clamp→`(v*255+512)>>14`→写 `[[ctx+0x48]+0x38]+8+rec[+0x1c]`（与消费端 [node+0x50]+趟+0x1c 同位三重互证）。层 alpha→色基+0xc 浮点（b710 相乘路）；精灵帧 alpha→不经此路（Q3）。KGAO 双重施加（帧字节×基.A）在语料 {0,1} 下不可分辨=登记。
  - **Q3 Background alpha 0.5**：**FUN_6f0a3930 体级定谳=+0x1a4=1 使能、+0x1a8=0.5 原值**——e0233②「1/x 写到 +0x1a8」勘正；**逆数 2.0 候选双否证**（写方体级+读者面：+0x1a4/+0x1a8 disp32 全 .text 扫描 837 命中，模型带零真命中、帧带六命中全为他类 TIMERDATA/TEXTMSG/CTextFrame/CEditBox/CMessageFrame/CParticleEmitter2 ctor 假阳性）——**帧 alpha 0.5 不进模型带亮度链**。残余=精灵态机 (2,0x200)/Color 偏好施加链（运行期面）。
  - **Q4 灯光/雾**：菜单链 17 体全复读断言零灯雾写方集命中；使能差分六段=bit0→GL_LIGHTING/bit1→GL_FOG（+0x388 vs +0x504 影子）；雾差分 +0x374..387 vs +0x4f0..500（+0x500=已施雾色=glLightModel 环境块同源）；设备 ctor 缺省=+0x388/+0x504=0x7f、8 灯镜像 0、清屏 0xff000000、灯源/雾参数/环境块不在 ctor 写集=初值静态不可判。**shading 旗标去向未锚**（注册链 callers 空）=运行期面；探针配方=[DAT_6fbc5420]+{0x388,0x504,0x4c8..0x4e4,0x3ac..,0x374..0x387,0x500..0x503}。
  - **Q5 趟记录对接序**：**FUN_6f12b100=趟记录 append（0x2c 步）**初值 {0,0,0,-1,-1,0,0,0,0,10,10}+FUN_6f1263c0 七域覆写 {+0x00=注册EDX(fmt)、+0x04=param_3 纹理绑定对象、+0x1c=param_2=帧字节偏移、+0x20|=filter&1}；槽带条目（FUN_6f12b040，0x24 步）九域 {+0x04=filter&~1,+0x08=1,+0x10=纹理对象,+0x18=注册EDX,+0x1c=纹理句柄}。**e0290 判读刀「趟记录[0]=帧字节门数组指针」改述**=+0x1c 偏移域；**e0290②「趟记录=注册站 append 的 HMATERIALDATA 七域对象族」改述**=宿主 CMaterialShared（CMaterial+0x38），条目=其带（b100 append），覆写体=1263c0 内联。+0x24/+0x28=10 语义未名=登记。
  - **Q6 混合档绑定站**：**asm 逐指令钉定**（e0274e raw 0x6f13a2db..312）：FUN_6f13a180 逐趟 `ECX=[材质+0x10]+0x4+趟*0x24`→FUN_6f0e34b0；槽38 体=record 六 dword→ctx+0x38c..0x3a0；predraw FUN_6f0eb230=glBindTexture([record[3]+0x30] 直绑)+TexEnv(record[1] 恒1→MODULATE)+glBlendFunc/glAlphaFunc(fmt=ctx+0x3a0=record[5]=条目+0x18=**注册站 EDX**)。**菜单带不经 6f704950/6f737xxx**（13 站=地形域专属）；E-0290①「filter&~1 相邻域直通」改述=filter&~1 落 ctx+0x38c（predraw 纹理域不消费），fmt 与 filter 分立。简路门 FUN_6f1387e0=首可见趟 fmt<2→q2。**唯一静洞=注册 EDX 实值**（注册站 callers 空）→运行期探针=绘制期读 ctx+0x3a0 或材质+0x38→带逐条目 +0x00。
- **落码契约**（e0303.md 末段）：色基恒等承载+标量显式输入位；帧字节无轨缺省 255 显式化；**alpha 0.5 不施加（现行若有 0.5 承载=删）**；现行剥位混合管线降级为「fmt 候选」承载、探针前不落码灯雾/混合档实值；shading 不映射。
- 坑实录：①job b 扫描 200/段截断（0x6f26 处止）→b2 分段补扫全量 837 命中；②disp32 命中大量他类同偏移域假阳性——每命中须 resolve+体级定性（SNDOBJECT/CParticleEmitter2/TEXTMSG 计时链等七类假阳性家族）；③callers 工具在本带九站全空=E-0285④ 族已知行为，改用字段扫描+参数接线；④Ghidra 裸字符串 normalized_result（procedure_assembly）解析走 _text 回退；⑤probe 断言串空格差三次返工——统一 space-strip 双侧。
- 未决（本轮现行）：①注册站调用方=混合 fmt 实值+帧字节偏移分配（运行期探针首选）；②[ctx+0xc4] 带对象图拼接；③标量四环族外写方；④运行期三值班（混合档/灯雾初值/环境块+kgac 色值——只读探针，需用户批准口径）；⑤精灵态机/Color 偏好施加链；⑥趟记录 +0x24/+0x28 与 UV 覆写体。
- 验证：`evidence_index_format` 单套件（见下）；零 `crates/` 改动、零 War3.exe 启动/attach；产物 evidence/{jobs×8,raw×8,parsers/probe_e0303_extract.py,summaries/e0303-brightness-chain.txt}+docs/evidence/e0303.md+索引行+本节+任务记录 `.zcode/plans/menu-evidence45-20261125.md`。
- 第 45 轮收班补记（卷入实录+干净退场，2026-11-25 14:1x）：提交 9868b812 扫入 w43a 在途
  E-0300 行四行（EVIDENCE 一行/TRACKS 三行）——拟 amend 对切时 CAS 前置失败（main 已前移）
  拦住；确认 w43a 自落 030bc9de（消费刀完整成品）后按纪律干净退场。细节入
  `.zcode/plans/menu-evidence45-20261125.md` 卷入实录节。护栏教训=对切 amend 的 CAS 前置
  校验须先于 blob 构造。
- 第 45 轮补刀（收班后静态穷尽，同日）：Q6 唯一静洞升级=注册站 FUN_6f12a6a0 全镜像可达面双零（procedure_callers ∅+地址字节 `a0 a6 12 6f` 三段扫描 ∅，0x6f000000-0x6fe00000）；**xrefs 通道带内不可信对照在案**（对已知直呼 1263c0←a6a0 也返 0，f 发负结果作废）——负结论只认 procedure_callers+search_bytes 双已证工具；静态穷尽，运行期探针=唯一剩余通道。3 job 入档（f/g/h），e0303.md 增补节。
## 第 46 轮（2026-11-25，E-0303 落码契约消费窗——写码窗：四刀零行为变更+语料新事实；全量门 2938/0）

- 任务：用户令「写码窗进行消费」。基点 `6262a4f2`（=origin/main）；零 REA job（写码窗纪律）；任务记录 `.zcode/plans/menu-consume45-20261125.md`（证据契约+验收预登记+回填）。
- **消费前提语料事实（零桥真档探针→永久锚测试）**：菜单 8 模型 GEOA 全记录 **KGAC 零轨**（12/8/67/73/43/51/0/0）⇒ b7a0 无轨不写 ⇒ 色基全部件=FUN_6f12ae10 缺省恒等白；非白静态色（flags=0x2）：MainMenu3d V0=7/exp V1=3/TL·TR 各 1；**穹顶 gs14 静态色=白**（第 44 轮读数一致性互证）；**静态色 [+0x50..] 消费站未注册=新未决**（不落码）。
- **四刀（行为零变更）**：A=`spritelayers.rs` 注记勘正（「1/x→+0x1a8」「×2 倒数存」两条过时注释按 E-0303③ 改正=+0x1a4 使能+0x1a8 原值；alpha 字段=record-only 模型带零读者）；B=`geoset_anim.rs` `FRAME_BYTE_DEFAULT=255` 显式化+`quantize_byte` 别名（b7a0 同式）+模块头写方行（E-0303①②）；C=`model3d.rs` 混合档改述注记（E-0290①「直写」读法→**fmt 候选值承载**=注册站 EDX 静态穷尽+简路门 fmt<2→q2+菜单带直呼槽38）+shader fs「写方未证沿留」过时注释刷新（E-0303①② 已闭）；D=`drawpass.rs` `ColorEntry`+`COLOR_ENTRY_DEFAULT`（ae10 恒等白）+恒等测试。契约 5/6（灯雾零置位/shading 不映射）=核实零改动。
- **新语料锚测试**：`menu_corpus_kgac_zero_anchor`（geoset_anim_e0235 6/0）——KGAC 零轨+计数+非白静态+穹顶白+缺省 255+量化别名，真档跑通。
- 验证：定向套件全绿（lib 582/0+五套件）；**全量门 `war3rs.ps1 test` EXIT=0，289 套件 2938/0**（基线 2919+新锚+他窗落库增量；日志 `.local/fullgate46c.log`）。**LNK1104 新坑**：预热须全 workspace（`cargo test --workspace --no-run` 循环 57 轮收敛；`-p war3` 预热不盖 ps1 的 workspace 首链目标）。
- 未决（沿留+新登）：①GEOA 静态色消费站（原版对 flags=0x2 部件的 tint 施加面——对拍第一候选）；②KGAC dim3 采样与 GPU 基色注入=休眠（语料零触）；③混合档实值/灯雾初值/环境块=运行期探针班（e0303 未决④）。
- 契约记账：落码契约六项中 1（缺省承载+显式输入位）、2（255 显式化）、3（0.5 不施加=注记勘正落位）、5/6（核实零改动）闭；4（混合档）=候选值注记承载，实值探针前不裁决——与契约文字一致。
## 第 47 轮（2026-11-25，E-0303 运行期探针班——未决①②④闭+静态色实测施加；AGENTS 15:58 令口径全守）

- 任务：用户令「继续下一动作」=运行期只读探针班。口径=AGENTS 2026-11-13 15:58 令：窗口模式+移屏外（rect=(0,-30000) 巡视全程离屏）+只读原语（Toolhelp/OpenProcess(VM_READ|QUERY)/ReadProcessMemory 零注入零写零终止）+司机侧外部 taskkill 收进程（pid 38220）。探针/启动器源码留外部工作区 `D:/tools/e0303-probe/` 不入仓；机械观察摘录入 `evidence/experiments/e0303-runtime-probe.md`。
- **方法**：Game.dll 固定全局锚 RVA 法（运行基址 0x7b900000 reloc 实证；reads 24 万+全零失败）——q1 记录带帧收集窗口高频采样顺链（child→geodata→node→色基条目/槽带条目 entry_base=rec[4]−4 校验 head=2 全过）+设备字段 60 快照。四跑迭代（v1 槽带偏移误读→v3 修正→v4 node 键控）。
- **五闭**：①混合 fmt 实值域={0,1}（2880/907）与剥位域 {0,16} 分立——E-0290「恒 2」=地形带专属；fmt 规则=注册链未锚沿留（观测表不硬编码）；②**静态色施加实测**：TL gidx4/TR gidx0 色基条目=(193,193,193,255)=0.7569 静态色量化——静态色问从「未注册」翻案为「已施加」（第 46 轮保守结论被运行期推翻，如实记）；③灯全禁（8×0）+环境黑+雾关+使能 0x7f 恒零差分=菜单零灯雾贡献（契约 5 运行期确认）；④帧字节门互证（隐藏件不入带）；⑤未决②对象图拼接顺带闭（[node+0x20] 直证链）。
- **落码解锁（下一消费刀）**：GEOA 静态色（flags&2）→色基 RGB 施加——runtime 已证、现行全白承载=实存像素差异候选（角层 193 灰件 Title 可见）；混合档修正=需注册链规则（fmt{0,1} vs 现行剥位档分歧=实存差异候选，观测表不硬编码）。
- 相位边界：Title 相位采样（MM 物理键盘门未过）；e0303.md 运行期增补+实验摘录+任务记录 `.zcode/plans/menu-probe47-20261125.md`。
## 第 48 轮（2026-11-25，静态色→色基 RGB 施加消费刀——运行期实证消费；行为变更=受 tint 部件着色；全量门 2938/0）

- 任务：用户令「开始下一刀」=第 47 轮探针班解锁的 GEOA 静态色施加消费。基点 `42eaa66a`；零 REA job；任务记录 `.zcode/plans/menu-consume48-20261125.md`（契约预登记+回填）。
- **落码（5 文件）**：`geoset_anim.rs`（`GeosetAlpha.base_rgb`=flags&0x2 逐分量 quantize_byte+`base_color_at` 缺省白+`COLOR_RGB_DEFAULT`）；`model3d.rs`（BGL binding 3 逐部件基色 uniform+`part_colors` 缓冲+三处 bind group〔单件/实例闭包/重建环〕+shader `texel.rgb×base_col.rgb` GL_MODULATE 语义+fs 注释合并勘正〔46 轮「全部件恒等白」过时句删〕）；测试（合成 flags=2 锚+语料锚扩展）。**行为变更**=受 tint 部件着色（MainMenu3d 蓝/绿件、TL/TR 193 灰件、exp 件；穹顶 gs14 白不影响——上带读数预期不变）；基.A 单路施加政策不变。
- **锚差一坑**：文件存 f32 略低于十进制 129/255 ⇒ floor 级量化真值=[128,203,253] 非十进制四舍五入 [129,203,254]——引擎 FUN_6f77b7a0 同式 f32 运算逐位等价，锚取计算值；TL/TR [193,193,193]=运行期条目实测对合。LNK1104：workspace 预热第 1 轮收敛（57 轮教训生效）。
- 验证：定向绿（lib 582/0+geoset_anim 6/0）+**全量门 EXIT=0 289 套件 2938/0**（GPU 套件运行期编译 shader=管线验证；日志 `.local/fullgate48.log`）。
- 沿留：混合档规则（注册链未锚——fmt{0,1} 观测分歧待规则闭后修正管线）；KGAC 动态色轨休眠；e0303.md 消费注记第 48 轮登记。

## 第 49 轮（2026-11-25，批次 A 运行期探针班——A4 闭+A2 负结论+A1 MM 相位复证；A3 受阻；三启动〔用户批 2+追加 1〕）
- 任务：用户令=批准 runtime-probe-batch-request 批次 A（建议 2 启动/2 按键）；q1 读法 bug 致两跑空手后用户裁决追加第 3 启动重采 A1。摘录=evidence/experiments/menu49-runtime-probe.md；任务记录=.zcode/plans/menu-probe49-20261125.md；产物 .local/menu-probe49-20261125/（探针源码与原始 json 留外部工作区 D:/tools/war3-runtime-ws/，不入仓）。
- 五项结果：
  1. **A4 闭（第 42 轮未决④）**：三跑零键盘输入先行的条件下 scr==2 出现在首个可观测样本（跑 2 自 t+5.4s 激活前起采）——boot 直达 MM 坐实；Title 物理键盘门在 instA/-window/-opengl 配置不设防；MM 相位键盘/回车/空格对屏枚举零效应。
  2. **A2 负结论（E-0297⑤ 终态改写）**：CSpawn 单例在 Title/MM 两相位纯零对象（带指针从未分配；~374+40 采样含 25Hz 突发）——Logo 条目平移值经此带在菜单相位不可得，带空即实测结论（其他相位/通道未排除）。
  3. **A1 MM 相位复证**：q1 材料侧 15 条（head=2 校验全过）——fmt 域 {0:11,1:4}、filt=16 的 3 条全 fmt=1、fmt=1 件纹理全非方形/fmt=0 全方形（15/15 分野）；因果字段未锚（filt=16⇒fmt=1 为 3/3 伴随；非方形=资产族伴随特征候选——加色/覆盖族假说待离线 BLP alpha 普查）。纹理对象布局归纳（+0x14 W/+0x18 H/+0x1c 枚举/+0x30 GL 名）。
  4. **A3 受阻**：SP 导航在本机+离屏约束下不可达——物理游标被 OS 钳制在虚拟屏（游标不可达离屏窗口）+PostMessage/SendMessage 点击 7 映射全灭（命中判定疑用真实游标）；层数据部分在档（层对象 +0x30=0——E-0270 媒体对象 this 归属待静态）。
  5. 输入通道负观察入档（物理/合成点击对 scr 零效应，供导航域引用）。
- 坑实录：①q1 记录 0x14 步=5 dword 索引（E-0274「5 dword 逐字节」+47 轮「rec[4]」互证）误作字节偏移——两跑材料数据尽毁，跑 2 诊断（计数直方图+全局区 raw 快照）定位后跑 3 修正（seen=15/rejected 全零）；②客户端矩形 1520×764 非默认 800×600（注册表无 Video 键）——预置点击坐标全打偏，四映射补救仍无效（见④判读）；③GetKeyboardState 反映调用线程消息队列（焦点在游戏侧）——按键仪器化改 GetAsyncKeyState 轮询；④引用基险情——e0303/EVIDENCE 尾部读到他窗在途未提交内容（零桥增补⑦–⑩/fmt=filter_mode 重读）一度按在档定谳引用，共享文档收档前须对 HEAD 核对引用基，本窗共享增量按 HEAD 重建（e0303/EVIDENCE/e0297 走 BLOBFILE）。
- 未决（现行）：①混合档消费刀（契约 4 更新版=filter_mode 直映+filter 1/3 部件档修正）=写码窗口入口；②A3 SP 相位输入通道裁决（窗口在屏授权/他机/静态链三向，归用户）；③纹理 alpha 有无×fmt 离线普查（8 模型 LAYS×BLP——geoset_anim_e0235 锚测试为底座，免启动）；④child 侧色基链 MM 相位未接通（部分 child +0x11c=堆指针非小索引，与 47 轮 Title 相位差异未逐）；⑤趟记录 +0x38/+0x10 链未验证。
- 验证：进程外观察零码改，全量门不适用（沿第 48 轮 2938/0 基线）；三启动收班=taskkill 三发皆中、War3.exe 残留零、注册表 InstallPath 复原同值。

## 第 50 轮（2026-11-25，boot 直达主菜单消费刀——A4 运行期实证消费；行为变更=菜单相位 boot 入屏 2）
- 任务：用户令「结合取证进行修改」→消费第 49 轮 A4（boot 直达 MM：三跑零键盘先行+scr==2 首样本）。任务记录=.zcode/plans/menu-boot50-20261125.md（契约预登记）。
- 落码（4 文件）：`menuflow/assemble.rs` boot 缺省 `unwrap_or(0)`→`unwrap_or(2)`（注释按 A4 改写；boot-entry 单一路径，user-override 分支并入）；`bin/menu_preview.rs` 显式 `Some(2)` 退役（2026-11-20「默认就显示按钮」由缺省承载，单一源）；`bin/game_client/main.rs` 头注/用法三处更新；`menuflow.rs` 测试助手 `to_main_menu` 改断言直达+`mouse_title_is_inert` 改走 `boot_screen: Some(0)` 覆写门（Title/E-0126⑩ 建模存活的证明面）；`tests/game_client_menu.rs` 三测改写（纵向去 Title 首键、退出链 Tab×6、boot-only 停驻 2）+头注证据面更新。
- 行为变更：菜单相位 boot 直达 MainMenu（原先 Title 屏 quads=0 空白停驻等按键——与原版零输入即达 MM 的运行期实证直接冲突的用户可见差异就此消除）。不变面：屏 0 支持与 title-case1 建模（覆写门可达）、FIRST_BATCH 装配、E-0029 音频表。
- 边界（如实）：全屏配置 boot 面未证（本刀只消费窗口态实证）；「直达」与「Title 短暂自进」两机制观测不可分——取最小建模不发明停留时长。
- 验证：定向 game_client_menu 9/9+preview_runtime 7/7+lib 582/582；全量门（回填见任务记录）。
- 未决：全屏 boot 面（归后续取证/他机）；Title 屏装配面（quads=0）不因本刀改变。

## 第 51 节·残差·取证窗（2026-11-25 执行；2026-11-26 文档账目窗代录补立——E-0303 增补·模型路径材质注册链＋混合档实参；纯零桥取证零码：加色部件暗斑根因定谳）

> **账目窗代录**（2026-11-26）：本节非该窗自录——该窗收班时台账未立节；事实出处=`docs/evidence/e0303.md`「增补·模型路径材质注册链＋混合档实参」，窗记录=`.zcode/plans/menu-residual-evidence-20261125.md`，落库提交=`16abe04f`（该提交同时带回 E-0303/E-0290 索引增补与 e0303.md 增补节）。

- 任务：用户令（2026-11-25）目测第 44/48 轮代码的新预览包「与 war3 还是有差距」→「先把这次修改（提交），再次取证再进行修改开发」。窗=纯零桥字节直读＋我方自产程序确定性像素统计（零视觉判读、零行为代码、零 REA job、零 War3.exe 启动/attach；本机共享桥冷未启动）。Game.dll sha256 `e04d1716…` 与登记一致。
- 消费侧诊断（自产程序分层取帧）：上方中部暗区=gs6（Blue_Glow2，覆盖 6.6%，均色 (0,0,7)）与 gs7（lensflare1Ax，4.6%，(8,8,8)）盖在天穹 gs14（(80,83,101)，覆盖 71%）上；我方根因定位=`render/model3d.rs` `stripped = filter_mode & !1`——filter 1→档 0（不透明）、filter 3→档 2（alpha 混合），辉光贴图＝暗底高 alpha，alpha 混合把天空压成黑斑；原版应为加色。
- 取证定谳（E-0303 增补事实⑦–⑩；摘要 `evidence/summaries/e0303-model-matreg.txt` 362 行双跑同哈希 `6cfbfd93…`）：
  1. **事实⑦**：a6a0（FUN_6f12a6a0）的 fmt＝第 8 栈参（EDX 隐参→`FUN_6f1263c0` in_EDX→槽带条目 +0x18／趟记录 +0x00）；filter 旗标＝第 9 栈参→条目 +0x04（&~1）／趟记录 +0x20 bit0。E-0290② 读法成立、此前缺 fmt 一支。
  2. **事实⑧**：a6a0 直接调用方=12 调用点/4 函数（背景片×9/UI 片/悬崖瓦片带/地面网格），均非 MDL 模型路径；此前「callers 空／静态可达面双零」＝共享桥引用库假阴性；地形两站点实参与运行期 `ctx+0x38c/+0x3a0` 对逐对吻合。
  3. **事实⑨**：模型路径材质注册＝`FUN_6f133a20`（新定名；arg2=fmt→条目 +0x18、arg3=旗标→条目 +0x04）；调用链 133a20←183c40←(回调)1333f0←186220←{0x6f6a53ad, 0x6f6bd78f}，两直接调用点 fmt＝常量 3。**未闭**＝逐层 `filter_mode`→条目 +0x18 的写入点。
  4. **事实⑩**：背景模型材质表（语料锚测试 `crates/war3/tests/menu_bg_material_table_e0303.rs`）：加色（filter 3）5 件=gs6/7/8/12/13（层 alpha 0.72/0.23/0.35/0.55/0.39）；GEOA 仅 8 条、Stand 相位无 KGAO 隐藏件。**勘正第 47 轮**：探针样本带缺席的 {6,7,8,12,13} 是加色件、不是隐藏件；13/13 非加色部件 fmt＝filter_mode。
- 落码契约影响（供写码窗，本窗零行为代码）：现行「`filter_mode&!1`→档」承载（filter 1→档 0、filter 3→档 2）与「13/13 非加色部件 fmt＝filter_mode」直接矛盾＝契约 4 修正待写码；加色 5 件 fmt=3 为同表推断未直接观测。
- 未决四项（该窗登记）：①加色件 fmt 与基 alpha 未直接观测（运行期只读探针〔Title 相位不按键启动 1 次〕或热桥反编译 FUN_6f6a5310/FUN_6f6bd6f0 上游，二选一均须用户点头）；②条目 +0x04 建后写站（运行期 gs9/gs15=16）＋LAYS 层 alpha→色基 +0xc 的装载写方；③逐格对照另一半——右下/左下我方偏亮（参考 16:9 vs 取帧 4:3＋gs0 Albatross 不透明整块域）未归因；④Logo 未绘（LOGO-EMIT-SKIP，E-0297⑤ 运行期值）与取帧比例=既有沿留。
- 验证：零桥扫描/反汇编/提取三脚本 v1 入 `evidence/parsers/`，摘要双跑逐字节相同；新测试 `menu_bg_material_table_e0303` 2 测含于 HEAD `16abe04f` 全量门并通过（2026-11-26 本机 291 块 2942/0/0、EXIT=0——账目窗代录回填，回填口径详见任务记录「验证结果」）。

## 第 52 轮（2026-11-26，菜单加色档与层 alpha 取证窗——E-0303 增补⑪–⑮：任务书三问写方体级全闭+事实⑨勘正定稿；纯零桥零码，通道 (b) 未获批未执行）

- 任务：用户令（任务书=W1 取证窗提示词）——把「菜单背景模型加色部件的设备混合档与层 alpha」两处没被直接观测的事实闭掉，交给写码窗修混合管线；零行为代码、零 `crates/war3/src` 触碰。任务记录=`.zcode/plans/menu-matfmt-evidence-20261126.md`。基点=工作树 main（16abe04f 后）；Game.dll sha256 `e04d1716…d0c3a` 开工实测同值；共享 REA 桥 `binary_session open=false`（冷，按纪律不单开冷桥）⇒ 全程零桥。
- **三问结果（全部写方体级；详 e0303.md 增补节）**：
  1. **Q1 闭**：模型路径材质创建链=FUN_6f13c3e0→FUN_6f13c890→**FUN_6f13ca00**（CMaterial vftable 0x6f9616cc/CMaterialShared 0x6f9616ac 全 .text 写站扫描穷尽 6/4 处，0x6f13ca34/80=模型路）；**fmt=跳转表 M(filter_mode)={0→0,1→1,2→2,3→3,4→3,5→4,>5→0}**（@0x6f13cc04 六 dword 字节级；eax=5 死臂）；加色 5 件（filter 3）⇒ **fmt=3**＝E-0234 档 3（SRC_ALPHA/ONE，ref 4）——「同表推断」升级为写方体级+跳表字节级，并与第 47/49 轮 13/13 非加色件 fmt=filter_mode 运行期互证。
  2. **Q2 闭（勘正通道）**：LAYS 静态层 alpha=doc 层 +0x44（FUN_6f8280a0 `fstp` 直写，有轨走 +0x2c）；**FUN_6f13c890 第二循环=逐层帧字节初始化** `band[趟记录+0x1c]=quantize([layer+0x44]×255.0f+512.0f)`（C1/C2 钉值、f32 bits>>14 与我方 quantize_byte 逐位同形；模型实例 +0x38 自指 +0x48 容器=与 FUN_6f77c440 消费端同带缝合）——**层 alpha 走帧字节通道，色基 +0xc 恒缺省 1.0（FUN_6f12ae10 全库零写方）**；E-0303②「LAYS alpha→+0xc」假设勘正；有效顶点 alpha=层 alpha×KGAO 正交积。残差=可见度记录带种群（c440 @ctx[1]+0x88 构建体未逐；推断级=仅 KGAO 有轨件、加色 5 件 init 存活；运行期单点=[ctx[1]+0x8c] 应=5）。
  3. **Q3 闭**：条目 +0x04=**创建即写** f(filter)|f(shading)（filter 2→8、3..6→0xA、其余 0；shading 0x10/0x20/0x40/bit31→|0x10/|2/|4/|8）——gs9/gs15=0x10=16 运行期对合；设备消费=使能差分 FUN_6f0eaa60/ef940 对 (ctx+0x38c,+0x508) 位抽取 bit0..4→GL_LIGHTING/GL_FOG(值=NoFog 偏好)/glDepthFunc(1=LEQUAL,0=ALWAYS)/DepthMask/CULL_FACE（e0234m raw 在库全体复读+连线）。事实⑨「+0x04 模型路创建恒 0」勘正=只在 133a20 指示环路成立。
  4. **事实⑨勘正定稿（⑮）**：FUN_6f6a5310/6f6bd6f0 调用方=FUN_6f363650（E-0264 指示环）+FUN_6f3702a0——**133a20 链=选中圈/纹理施加路径非 MDL 模型路**；迭代器 FUN_6f1333f0 五调用点回调全表（a6a0→FUN_6f12dde0/186220→183c40/186130→183bb0/6f6ece50→709b20/185480 透传）；「filt=16⇒fmt=1」「fmt=1⇔非方形纹理」两伴随假说作废（=shading 0x10 与 filter 1 在 Chains_silver 共现/Transparent 图集条带）；E-0303④「doc 材质 @ctx+0xdc8=悬崖专属」改述=通用 MDX doc 材质带。
- 产物：`evidence/parsers/zero_disasm_func.py` v1（capstone 线性反汇编，替代本机缺装的 w64devkit objdump 通道）、`evidence/parsers/e0303_matfmt_extract.py` v1（**38 断言全 PASS**）→ `evidence/summaries/e0303-model-matfmt.txt`（**双跑同 sha256 `dd3999cdb46ab8b3f3340f0293cd7ee56303a5ef70db6a6b4e7b102f4997b48d`**）；e0303.md 增补节（⑪–⑮+契约 4 定稿+契约 7/8 新增+「可直接落码清单」五条）；EVIDENCE E-0303 行 token；TRACKS TR-RENDER 前沿指针。零 REA job、零 War3.exe 启动/attach、零 crates 改动。
- 契约记账：**契约 4 定稿**（fmt=M(filter_mode)，现行 `filter_mode&!1` 剥位管线废除——filter 1→档 1、filter 3→档 3）；**契约 7 新增**（层 alpha→帧字节 init，现行若把层 alpha 写进基 alpha 的承载=删）；**契约 8 新增**（+0x04 渲染态旗位映射——菜单语料=非加色件 DepthFunc ALWAYS+DepthMask 关+CULL 关、加色件 DepthMask 开）。写码窗入口=e0303「可直接落码清单」。
- 未决（现行）：①可见度记录带种群（运行期单点或静态构建体定位）；②FUN_6f13c1b0/c270+拷贝算子族细面（非阻塞）；③加色 5 件 q1 带缺席机制（非阻塞）；④第 51 节未决③④原样沿留。
- 验证：`e0303_matfmt_extract.py` 断言 38/38 PASS、`--summary` 双跑逐字节相同（哈希在档）；零行为代码故全量门不适用（沿第 48 轮 2938/0 基线）；evidence_index_format 5/5（提交后复跑）+摘要三跑同哈希 dd3999cd…；落库提交=b38258d0（TRACKS 走 BLOBFILE 保他窗 R33 两行在途不卷入）。
- 坑实录：①heredoc 截断复发（e0303.md 补节被截半行）——按既知纪律改 Write 工具+python 拼接，截回 180 行原基再追加；②台账文件为纯 CRLF、e0303.md/EVIDENCE/TRACKS 为纯 LF——补节须按目标文件行尾分别写入（python newline='' 直写）；③capstone rel32 扫描基址用错 ImageBase（应减节 VA）——zero_scan_callers 口径（绝对 VA 条件）为准；④disasm 早停在首个 ret（多臂跳转表体须 stop_at_ret=False）；⑤capstone 小立即数渲染为十进制（or dword ptr [x],2 非 0x2）——断言期望串按渲染形态构造。

## 第 53 轮（2026-11-26，E-0303 菜单材质消费窗）

- 契约 4/7/8 落码：背景/左右角层改用设备混合档、LAYS 与 KGAO 帧字节调制、逐部件深度和剔除态；对局模型不改。补 `menu_preview` 第 50 轮漏填的 boot 默认字段；零新 REA、零原版启动/attach。
- 验证及范围见 `.zcode/plans/menu-material53-20261126.md`。下一步为相同相位和宽高比的原版机械对拍；E-0303 可见度记录带种群/UV/q1/Logo 与下角亮度沿留，E-0302 时钟契约仍待写码。

## 第 54 轮（2026-11-26，菜单像素面同口径读数与新预览包窗——第 53 轮落码后复测·只验证/量化/出包：零码）

- 任务：用户令（任务书=M 窗两步走第一步）——第 53 轮 `89722cbd` 落 E-0303 契约 4/7/8 后取同口径确定性读数、与 11-25 记载值并列、出新预览包并先报；不做视觉判读、不为凑数调参数、取帧比例不改。零 REA job、零 War3.exe 启动/attach、零 `crates/` 触碰。任务记录 `.zcode/plans/menu-readout54-e0302-20261126.md`。
- 基点：开工 fetch 后 HEAD=origin/main=`89722cbd`，工作树干净⇒主目录直做（未用隔离树）；两次打包前后 HEAD=`89722cbd`、`crates/` 在途=空。轮中他窗落 `acc9f60f`/`335db76f`（纯文档）。基准身份 War3.exe/Game.dll 双哈希逐位符。机器=Intel Arc 130T/Vulkan（开发机）。
- **读数口径缺口补写**：`--dump-frame` 落盘=呈现面原始字节（`Bgra8Unorm` 面=B,G,R,A），在盘 `gapgrid.py` 恒按 RGBA 读（第 39–42 轮 R/B 对调误读），11-25 的 `readout_preview.py` 在他机——新脚本 `.local/menu-readout54-20261126/readout54.py` 以运行日志 `DUMP-FRAME` 行自报通道序为准，其余算术同 `gapgrid.py`；bright=第 42 轮定谳 `[::2,::2]`。校准：第 44 轮旧帧 `fix-t0-{1..5}` 上两口径两通道序逐位复现当轮 `readfix.py`。
- **打包**（`war3rs.ps1 package-milestone`，主目录）：run1 EXIT=1（与旧基线 `489997c9…`〔盘面第 44 轮包 ef81d3f8〕不一致，预期；103 crate 冷编 54.11s）→ run2 EXIT=0 `match`（**0 行 Compiling，同一文件空比对**）。终态 `dist/menu-preview/menu_preview.exe` sha256 `2fb7e2b4aafb0036c0a4769e27f01917a2e1848d76bb62f638b794ad9dec7262`（9,435,648B），manifest `source-commit=89722cbdd36480153afbb7a76da0195eda4ffee1`。
- **读数（真 RGB 序；新包 10 跑 t=45–90ms ‖ 同机对照=盘面旧包 ef81d3f8〔第 44 轮代码〕5 跑 ‖ 11-25 记载值〔他机 RTX 3060，44/48 轮包〕‖ 参考〔台账在档〕）**：
  - 上带三格 luma601：**88.8/95.6/71.9** ‖ 74.8–75.2/27.3–27.6/56.7–57.0 ‖ 71–77/23–25/57–60 ‖ 135.3/173.4/140.9
  - 中行首格 RGB：**(89.8,97.2,111.3)** ‖ (88.6–88.7,94.5–94.8,101.8–102.7) ‖ (87–89,93–96,100–107) ‖ (153,153,176)
  - 全帧均 RGB：**(71.8,75.9,89.6)** ‖ (66.7–67.0,70.1–70.5,79.7–80.5) ‖ (66,70,78–81) ‖ (102.5,106.8,126.8)
  - bright：**17,750–17,764** ‖ 23,120–23,438 ‖ 23,092–23,468 ‖ 238,508
  - 附：按钮列全高 luma 59.7（r0/r1/r2=61.4/43.6/74.1）‖ 61.6–62.2（62.7–63.0/39.7–41.7/82.1）‖ — ‖ 53.3（78.6/35.4/45.9）；alpha==0 像素 0‖611–614；组内两两像素差 0.00–0.61%‖0.00–14.98%。
- **方向**（对 44/48 轮包）：上带三格全亮并向参考靠拢——c0 +18.5%（差 1.81×→1.52×）、c1（上方中部暗区）**+248%**（27.5→95.6；差 6.32×→1.81×）、c2 +26.4%（2.48×→1.96×）；中行首格 +1.3/+2.7/+8.9%（基本持平）；全帧均 +7.4/+7.9/+11.9%（差 1.53/1.52/1.58×→1.43/1.41/1.42×，仍约 1.4× 偏暗）；**bright −23.7%**（差 10.25×→13.43×，**背离**）。宏格定位：bright 净减 5,502=中带列1（x200–400,y200–400）−2,506＋底带四格 −755/−1,608/−742/−756＋上带列3 −90＋中带列3 −114，上带列0–2 +873 抵一部分；底带四格 luma 同步降 7.6–18.5。同机对照旧包读数落回 11-25 记载区间（上带 c1 随首帧相位波动）⇒ 两机差别小、变化可归代码。
- **判读**：第 51/52 轮定位的上方中部暗区量级差已消（c1 6.3×→1.8×）；全帧约 1.4× 偏暗未闭；bright 与底带亮度变化方向与参考相反——是否为原版同相位应有结果本窗无法判定（参考图不在本机、无同相位对拍），**登记未决、不调参数**。
- **附带事实**（「首帧 dump 非确定」待裁决项）：同 `t` 两帧文件 sha256 逐位相同（新包第 4/10 帧 t=65ms→`da9c54f4…`；对照第 2/4 帧 t=59ms→`51d66e59…`）⇒ 帧面非确定=首帧动画 `t` 随墙钟变化，内容是 `t` 的确定函数；新包 t=45–90ms 内两两差 ≤0.61%（旧包 t=50–65ms 内达 14.98%）。
- 旁证：台账第 44 轮所记中行首格 (61.2,64.3,80.3) 在本机第 44 轮旧帧上按 `readfix.py` 真序复算不出现（五帧+final 帧=88/94/101）——11-25「比第 44 轮所记亮，未归因」三候选中「第 48 轮静态色施加」「机器」在本机证据下不成立；来源未追。
- 产物：`.local/menu-readout54-20261126/`（`readout54.py`/`capture.sh`/`readout-step1.txt`/帧与日志/校准输出/打包日志；旧包另存 `ctrl-dist-ef81d3f8.exe`）。

## 第 55 轮（2026-11-26，E-0302 时钟契约消费窗——写码刀：时间面落码＋采样核键范围构造未落登记；隔离树全量门 295 块 2996/0/0）

- 任务：用户令（任务书=M 窗两步走第二步）——消费 E-0302 落码契约。开工基 `89722cbd`，写码基 `335db76f`，验证基 `a518cb72`（他窗 w44④ 落库后）；零 REA job、零 War3.exe 启动/attach；认领块与消费注记在 `e0302.md`，任务记录 `.zcode/plans/menu-readout54-e0302-20261126.md`。
- **落码（时间面全量）**：新 `render/anima_seqclock.rs`（`SequenceSpan`／`true_mod`=FUN_6f77be00 逐式／`wrap_core`=FUN_6f77ba30／`SeqClock`=CAnim::Reset＋FUN_6f77a1e0）；`model3d.rs::render_animated_in_sequence`（骨架求值时刻=区间起点＋帧内时间）＋`sequence_span()`；`geoset_anim.rs::sequence_span`（只读访问器）；`menuflow/window.rs`——每呈现帧取一次帧钟 `now_ms`，背景与角层各模型实例各持序列钟，建渲染器同帧 Reset＋推进⇒首帧 dt=0，重配重建沿用旧钟；`--time-offset`=序列钟初相。旧入口 `render_animated`、`Skeleton::build`/`period_ms`、对局实体路径、`frame3d` 零改动。
- **写码前语料普查改方案**：菜单 8 模型 SEQS[0]＝背景 `_exp` Stand [0,33333) 循环／角层四档 Death [0,667) 非循环／Logo 两档 Birth [0,500) 非循环。原拟把「区间外键不采样」落成采样器侧键范围过滤，普查证其读法在语料上互异且后果可见——角层 Death 内无键节点轨（TopLeft 位移 15／旋转 66，TopRight 位移 10／旋转 51）若取缺省姿态，Death 态**可见部件**顶点位移 0.19–0.27（TopLeft）／1.57–1.67（TopRight）归一化域；端点键（时刻==end）归属两向语料相反（齿轮双键轨与基档待机环尾段 vs TopRight 六条 KGAO 键）——E-0302 未决④未证，**本刀不落**，只落时刻域（采样时刻恒在 SEQS[0] 内＝事实④「结构性不可达」）。
- **行为变化**：①背景相机轨不再吃裸经过时间（旧路径 33s 后进入飞行段键，与 E-0297 运行期注记三「234s 恒 Stand」冲突）；②首帧 dt=0（旧=窗口建立后墙钟 45–90ms）；③角层 Death 0–667ms 播一遍后钳尾（旧恒取 t≈0；Death 内可见齿轮/导轨位移 0.02–0.09）；④`--time-offset` 下 Stand Alternate 相位不再可达（事实③）。
- 验收：新套件 `tests/anima_seqclock_e0302.rs` 11 测（合成向量＋WARP 新旧入口帧字节对合＋菜单 8 模型 SEQS[0] 语料锚＋`_exp` 帧钟 300s 相机恒在 Stand 包络）；首跑 1 红＝预登记向量手算错（70000 mod 33334 误记 36666，真值 3332），正向量后 11/11。
- 验证（隔离树＝`git archive HEAD`＋本窗文件面；主目录当时有他窗在途 `crates/`）：基 `335db76f`＋本窗——全量 EXIT=0 294 块 2981/0/0、build EXIT=0、`cargo check -p war3 --features "win32 fontraster" --bins` 通过；终态 `a518cb72`＋本窗——全量首跑 LNK1104×1（`installroot_e0218`，EXIT=101）→`--no-run` 预热 5 轮收敛（4 轮各 1 个、名单各异）→复跑 **EXIT=0 295 块 2996/0/0**（零 FAILED、零 LNK1104；＋1 块 15 测＝他窗 `render_terrain_model_load`）；build EXIT=0；bins 检查 EXIT=0。对局侧回归套件全绿（`model_anim_e0276` period_ms 33_333／`entity_render_e0235` 1200 锚不变）。
- **落码后同口径读数**（提交 `4f776526` 后主目录重打包：`package-milestone` EXIT 1→0〔第二跑空比对〕；`dist/menu-preview/menu_preview.exe` sha256 `b74b734fddb14a62e21fc7efb3bf357c9daee3c184c016afe3a6f8ce56822e77`，manifest `source-commit=4f776526…`）：首帧 `t=0.0ms`×10、**帧文件 10/10 逐位相同**（`03ab3363…`）；上带 88.8/95.6/71.9、中行首格 (89.8,97.2,111.3)、全帧均 (71.8,75.9,89.6)、bright 17,763——与第 54 轮包一位小数下相同（两包帧面两两差 ≤1.63%）。**首帧 dump 非确定在默认路径上消失**（首帧 dt=0⇒恒为 SEQS[0] 相位 0）。`--time-offset` 前后对照（各 2 跑，新包逐位相同）：50000 相位——旧包相机进飞行段（eye≈(25969,414,7036)，两跑两帧），新包 `t=16667ms` 恒在 Stand（eye=(4204.58,506.31,414.76)）；667 相位（角层 Death 播完）——左下格 luma 86.46→109.95、bright 全帧 17,765→19,298，全帧均 (75.0,79.4,93.1)；稳态样本（16667 相位）对参考：全帧均约 1.33–1.35×、中行首格约 1.50–1.63×、bright 11.9×。
- **第二笔提交（文档回填＋未决④语料约束锚）**：消费注记引用的普查数字原只指向本机日志，补三测钉值（`corpus_unresolved4_*`：角层 Death 内无键节点轨计数 TopLeft KGTR 15/7·KGRT 66/4、TopRight KGTR 10/7·KGRT 51/0；缺省读法下可见部件位移 max 0.223／1.666；`_exp` Stand 内节点轨 KGTR 103／KGRT 157／KGSC 6 全非空、端点键同前一内键）。验证口径＝聚焦：定向 `anima_seqclock_e0302` 14/14＋`cargo check --workspace --all-targets` EXIT=0；**全量门未重跑**（不改 `src/`；隔离树重解包后 `--no-run` 预热 55 轮 LNK1104 未收敛〔208 个、名单流动〕，如实登记）。
- 未决：①采样核键范围构造（E-0302 未决④；取证入口=装载期帧范围构造站〔0x8c 区间记录→`[ctx+0xc]+seq*8={首帧,帧数}`〕＋定位体 FUN_6f789eb0 对区间端的使用；语料约束已钉锚）；②E-0302 未决①（sprite 旗标两支）不建模；③第 54 轮 bright 与底带亮度反向是否原版应有；④第 55 轮引入的可见变化（菜单打开约 0.67s 后左下角格变亮、`--time-offset 50000` 相机恒在 Stand）原版应有与否待对拍；⑤本机隔离树 LNK1104 风暴成因未定（现象实录）。

## 第 56 轮（2026-11-26/27，菜单像素面纯取证窗 T3——第 54 轮读数未决的解释＋E-0302 采样核键范围构造：E-0303 事实⑯–⑳＋E-0302 事实⑥–⑩；纯零桥零码）

- 任务：用户令（任务书=T3 取证窗提示词）——Q1 可见度记录带的构建体与种群（E-0303 未决①，对契约 7 下「维持／反转／仍待运行期」结论）；Q2 采样核键范围构造（E-0302 未决④：序列内无键取什么／t==end 端点键归属／早于首键晚于末键取什么，须对上第 55 轮 `corpus_unresolved4_*` 三条语料约束）；Q3（余量）加色 5 件 q1 带缺席机制、趟记录 +0x20/+0x24 两体。零 `crates/` 触碰、零 War3.exe 启动/attach、零预览包重打、零视觉判读。任务记录 `.zcode/plans/menu-evidence56-20261126.md`；原始跑出与 scratch 曾在 `.local/menu-evidence56-20261126/`（不入库；收尾清理可再生中间产物＝raw 文本抽取件、各轮跑出、与入库摘要逐字节相同的副本，留 scratch 脚本与提交／验证记录）。
- 基点：开工 HEAD=`ad0a5eae`（`git fetch` 经代理两次 TLS 断开；收尾前按直连口径 `git -c http.proxy= -c https.proxy= fetch` 取到 origin/main=`586723d9`〔他窗对局 R36〕，任务书引用提交均在 main 可见）。基准身份 War3.exe/Game.dll 双哈希逐位符。共享 REA 桥冷（驱动未运行）⇒ 全程零桥 capstone、零 job；Ghidra 伪码只取在库 raw。他窗在途（`e0250.md`／`e0300.md`／若干 w44e 文件）零触碰。
- 查库先行（零重投）：FUN_6f77c440／c3d0／c360／c4f0／a940／789eb0／9830／9960／9940／e30／a720 等在 e0276j/k/l/m/n/q/t、e0282h/i、e0299c、e0302b/d/f、e0303a、e235al/an 已有体；真空洞=记录带构建体、帧范围构造体、采样器无键支路、提交分拣门读法——零桥直取。
- **Q1 定谳（E-0303 事实⑯–⑱；对契约 7 的结论＝维持）**：「可见度记录带」＝`CAnimData+0x88` 的 **CAnimMaterialLayer[]**（分配器类名 `.?AUCAnimMaterialLayer@@`、0x20 步），**每个带 KMTA 键轨的 LAYS 层一条**（预计数 FUN_6f775c90→工厂 FUN_6f7855c0→编排 FUN_6f774a60→层遍历 FUN_6f776790→追加体 FUN_6f785260，门=`[层+0x30]≠0`，记录 +0x1c=层全局序号=帧字节偏移）——**与 KGAO／GEOA 无关**。KMTA＝层 alpha 键轨（二进制读体 FUN_6f828c60：KMTA→层+0x2c，与 KGAO 同读体 FUN_6f826dc0；静态 alpha→层+0x44）。⇒ **勘正 E-0303 事实②**：`FUN_6f77c440` 写帧字节的是**层 alpha 动画轨**，不是 KGAO；KGAO 只经 `FUN_6f77b710` 写色基条目 +3。语料：背景两档＋角层四档 KMTA 层数=0（带计数=0），Logo 两档各 1 层（7 键 lt3，Birth 0→1 淡入）⇒ **层 alpha 静态 init 对无 KMTA 的层永久有效**，事实⑬残差与「KGAO 双重施加」作废。
- **Q2 定谳（E-0302 事实⑥–⑩；未决④闭，落码契约定稿五条）**：帧范围构造体 `FUN_6f78a090`＝**闭区间 [start,end]**（全轨族共用：直呼站 11 处；t==end 的端点键计入）。采样支路：**节点轨（KGTR／KGRT／KGSC）序列内无键＝不施加＝绑定姿态**；n=1 键值；n≥2 末键后沿回绕段向首键插值、首键前 a=末键帧内分=(t−t(首))/回绕跨度；标量轨（KGAO／KMTA）n=0→缺省 1.0（Reset 后首遍写定）、尾保持无回绕。**四元数分量序＝(x,y,z,w) 实部在末**（施加原语 FUN_6f1aac70：q3 只以交叉项出现；引擎恒等常量 (0,0,0,1)；语料恒等键 (0,0,0,1) 而 (1,0,0,0) 零次）——E-0235 落码注记「wxyz 承载」定谳为反。**全局序列钟＝独立累加钟**（FUN_6f77b8a0：`time_g=(time_g+delta) mod dur`，旗标 0x80 支），非「区间时刻 mod dur」。选择入口 FUN_6f12fa10 零直呼在零桥 E8/E9 通道复核成立。
- **Q3 定谳（E-0303 事实⑲⑳）**：加色 5 件「q1 带缺席」＝**提交分拣使然**——`FUN_6f1375c0` 以门 `FUN_6f1387e0`（首可见趟 fmt<2？）分拣：真→逐趟带 DAT_6fbc6bb0（0x14 步，第 47/49 轮探针所读），假→`FUN_6f137af0`→距离带 DAT_6fbc6bc0（0x18 步，键=到视点距离平方）；事实⑥「<2→q2 简路 else q1」两臂勘正。趟记录 +0x20＝Unshaded 位、+0x24∈{11 SphereEnvMap, 12 层+0x24≠−1, 10}（FUN_6f13c1b0／c270＝模式码非 UV 体；+0x20 消费站 FUN_6f13aba0 按位改写材质色通道取向）。两项与全帧偏暗：**无写方体级关联证据**（如实登记，不是否定）。
- **对第 54／55 轮读数未决的证据级回答**：(i) 第 55 轮登记的「缺省读法位移 0.22／1.67」**不是面板位移**——是现行产品把角层齿轮骨 Death 内无键的 KGRT 首键 (0,0,0,1) 按首键保持、再按 wxyz 读成绕 z 180°（TopLeft gs0／gs1 点镜像、TopRight gs9／gs10 镜像到 x<0 出屏）；引擎规则下 Death 首帧＝绑定姿态，齿轮在屏底角，尾帧 TopLeft 七件全部滑出正交域、TopRight 留右导轨＋Plane21——「0.67s 后左下格变亮」与引擎规则一致（左缘件退场露出背景）。(ii) 全帧约 1.4× 偏暗与 bright 反向：本窗**无归因证据**；新登记两处产品≠引擎的姿态面——四元数序（`_exp` 首帧 gs0／gs2／gs10／gs11 落位不同：gs0 产品假设下横跨全宽 x[−142,805] y[185,248]，引擎序下仅左缘 x[−142,11]；形态与第 51 节未决③「gs0 Albatross 不透明整块域」相容＝**候选根因，未做像素归因**）与键范围／回绕读法、全局钟（`--time-offset 50000` 稳态相位在全局轨上非引擎等价相位）——像素后果归写码窗落码后同口径读数。
- 产物（`evidence/`，双跑同 sha256）：`parsers/e0303_keyrange_extract.py` v1→`summaries/e0303-keyrange.txt`（**320/320**，`3de9e73187e28bb09ddd598aa9b48f29ac3c963bee405dccab145e7401c3a4f0`）；`parsers/probe_e0302_keyrange_corpus.py` v1→`summaries/e0302-keyrange-corpus.txt`（**18/18**，`e1bd8d9590fd1aacae5450be9edd4270a1492e9b1d9dde4aaa00aa692f5e8fff`）；`parsers/probe_e0302_corner_death_pose.py` v1→`summaries/e0302-corner-death-pose.txt`（**27/27**，`4be94a87624f8ec2cddb4abed4cab9f873f470645add66cc72773a11620411a6`）。登记面：`e0303.md`／`e0302.md` 增补节＋认领块、EVIDENCE 两行 token、TRACKS TR-RENDER 三行＋范围行、TR-HARNESS 前沿行、本节。
- 契约记账：E-0303 契约 7＝**维持**（范围修注）；新增契约 8（KMTA 层 alpha 动画，菜单语料生效面=Logo）与契约 9（提交带归属附注）；E-0302 落码契约新增五条定稿（帧范围／节点轨／标量轨／四元数序／全局钟）；勘正候选五条在 `e0302.md`「勘正候选」节（`anima.rs::quat_to_mat3` 序、`sample_track` 节点轨用法、`geoset_anim.rs` 闭区间与缺省、全局轨时间基、E-0276② 已求值旗）〔补记 `f05570a2`：本处与任务记录「后续消费接口」原误写「六条」，按证据档订正为五条〕。
- 未决（本轮现行）：①节点动画对象 +0x54 bit0x80 置位条件（cab0/cc30 支、全局钟适用面）＝运行期单点；②距离带排序与逐件绘制归属；③趟记录 +0x24 消费站；④第 51 节未决③④与第 54 轮未决（全帧偏暗／bright 反向）无归因证据，四元数序＝候选；⑤原版同相位、同宽高比机械对拍未执行。
- 下一窗入口：**写码窗**——消费 E-0302 第 56 轮落码契约与勘正候选（首刀建议=四元数分量序 xyzw，一处 `quat_to_mat3` 即改变背景四几何集与角层齿轮的落位；落码后重取第 54 轮同口径读数再归因）。
- 坑实录：①heredoc 内嵌中文字面量的 python 替换脚本在 Git Bash 下匹配失败（源码按本地码页解码）——含中文的替换／拼接改走 Edit／Write 工具或 `\u` 转义；②capstone `disasm` 的切片末尾指令被截断时**静默少一条**（线性反汇编窗口须留足尾量，断言前先看末地址）；③函数名望文生义一次（把 FUN_6f775c00 当骨步，asm 核为 GEOA 步 0x60 步记录）——入档前按 asm 重核；④E-0303② 的「KGAO→帧字节」是靠量化式＋写位对合推的归因，本窗证明同一环体服务的是另一条轨（KMTA）——**写位对合≠写方归属**，须以构建体种群里外互证；⑤基座 `read_track` 回 (time,value) 二元组丢切线——FK／基表求值须用带切线的读法；⑥`cut -c` 截 UTF-8 行显示乱码（已知坑，复现一次，无实害）。
- 验证：零行为代码不跑全量（聚焦口径，全量未跑）；`cargo test --workspace --test evidence_index_format` **5/5 EXIT=0**（日志 `.local/menu-evidence56-20261126/evidence_index_format.log`）；三脚本断言 320/320＋18/18＋27/27 双跑同哈希。

## 第 57 轮（2026-11-27，菜单像素面取证窗 T3 续作——第 56 轮手写公式的机械执行对拍＋未决①／T·R·S 序／PIVT 闭；纯零桥零码）

- 任务：用户令「继续」（同窗续作）——按项目通用纪律（2026-11-27：读 asm 手写的公式须让机器从同一段指令流重新导出并对拍）复核第 56 轮事实⑥–⑨，并闭第 56 轮未决①（bit0x80 置位条件）、②（T·R·S 施加序与 PIVT）。零 `crates/` 触碰、零 War3.exe 启动/attach、零 REA job、零预览包重打、零视觉判读。任务记录 `.zcode/plans/menu-evidence56-20261126.md` 续作节。
- 基点：HEAD=`76994d80`（=origin/main，他窗四笔已入；本窗文件未被他人改动）。共享 REA 桥冷（驱动未运行）⇒ 全程零桥、零 job。
- 方法：新建零桥执行通道 `evidence/parsers/uc_emu32.py`（unicorn 2.1.4，装在仓库 `.local/pylib`，不动全局 Python；Game.dll 按首选基址直映射＋合成对象＋导入拦截〔Storm!#401/#403 分配器、MSVCR120 `_libm_sse2_*`、x87 `_CIatan2` 调用点〕；标定自检 10/10），在合成对象上执行真实函数体，与两套独立模型（M1＝第 56 轮登记原式逐条转写、M2＝修正式）逐点对拍。查库先行：E-0235 ㉕㉘ 的在库伪码（e235al／e235an／e0276k／e0276l）已有拓扑，本窗只做执行验证。
- 产物（双跑同 sha256）：`probe_e0302_sampler_emu.py`→`e0302-sampler-emu.txt`（**28/28**，`3ec72dad7e96780dbf783a1e8f177d9a2f5c63603f508352e8a5bd5d19b02ee1`）；`probe_e0302_pivot_trs_emu.py`→`e0302-pivot-trs-emu.txt`（**10/10**，`5f0a01770742970f2256e708180c553f4ee1dbe07d753680c15e89d45d90496b`）；`probe_e0303_modecode_emu.py`→`e0303-modecode-emu.txt`（**3/3**，`e700aa9ef98c01c6c7355d4371f54a3b6e13837133e70239e451d6dd889a3cb9`）；姿态探针 v3→`e0302-corner-death-pose.txt`（**34/34**，`1118d83bdc33a97b31dffafd03aae081f8f8f5e33162f10b11ec802a84ce70f3`；v1 `4be94a87…411a6` 作废）。
- **对拍结果**：修正式与引擎 0 不符（采样三族两支 18000 例＋帧范围 3000 例＋枢轴/T·R·S 2700 例）；登记原式 3933 点不符——即**第 56 轮文字勘正六条**（详 `e0302.md` 第 57 轮「勘正」）：①帧范围共享端点键只归前驱序列（键游标跨序列单调）；②标量轨末键后回绕首键插值（非尾保持）；③全局支回绕跨度加节点当前序列长（非全局时长）、重扫后帧内分取首键时刻；④定位槽钳位在旗清首遍（旗置位后信任缓存），全局支不钳位；⑤四元数施加 this←S·this、this＝12 浮点行主序 3×4（事实⑨结论不变、表述补强）；⑥姿态探针 v1 两处模型缺陷（squad 退化式、全局支）。F 节三个读数更新为 3976.58／4710.27／4427.22，其余 310 行逐字不变。
- **未决①闭（事实⑪）**：动画对象（分配类名 HANIM）`+0x54 bit0x80`＝构造期常量——主工厂返回对象无条件经 `FUN_6f7811a0`（0x80）构造、全 .text 无 or 写站、Reset 只清 0x41 ⇒ 全局钟对菜单模型恒适用（条数 0 时空转）。
- **未决②闭（事实⑫⑬）**：T·R·S 施加序＝平移→旋转→缩放左乘（`M = D·S·T(t+P本−P父)·M父`，行向量；12 浮点行主序 3×4；子以父终值为基）；**PIVT 消费＝局部位移含枢轴差（无位移键亦加）＋BONE 调色板 T(−P)·世界矩阵**（蒙皮 v'＝Σw·W·(v−P)）——E-0235 自 11-16 的沿留闭。
- **语料对合**：角层 Death 引擎真式首帧＝文件原位、尾帧＝产品现行（角层纯平移＋恒等旋转，枢轴不参与；第 56 轮 G 节落位读数不变）；Logo 同。**E-0301「PIVT 补偿证伪锚」数值（TopLeft 360/1256·996.5；TopRight 172·2.77）逐数复现为「整轨首键保持＋四元数 wxyz 读＋无补偿」的位移**（全在 Death 态不可见件；加回滚试验式反降到 0.11）⇒ 该锚量的是四元数序缺陷，不是枢轴的否证；「补偿后面板离位」的像素观察未在文件域复现＝未决。**枢轴对背景是实质项**：`MainMenu3d` Stand 引擎真式对产品 max 13171（位移顶点至 5465/9307）、`_exp` Stand 序列中段 3032–3828（3629/15979）。
- 契约记账：E-0302 落码契约第 57 轮修订八条（帧范围游标单调／节点轨／标量轨回绕／四元数序／全局钟适用恒成立／**局部位移含枢轴差**／**骨调色板 T(−P)·W**／KGRT 插值）；E-0303 事实⑳ 执行确认、未决① 销、契约 8 采样规则改读；E-0301 注记二加限定；E-0235 ㉕ 沿留闭。
- 未决（本轮现行）：①看板臂（0x38 位组、FUN_6f77c7f0／d560）与不继承臂（b4c0/b470/b450/b4a0、6f87dce0）——菜单 7 个看板节点；②非骨类型节点的几何集矩阵来源（FUN_6f77db20 类型 1/2/4..7 臂）；③locator 缓存瞬态与全局支首遍槽初值；④E-0301 像素观察未复现；⑤全帧偏暗无归因——候选＝四元数序＋枢轴；原版同相位对拍未执行。
- 下一窗入口：**写码窗**——按 `e0302.md` 第 57 轮「落码契约」1–8 与「勘正候选」：①四元数序（`quat_to_mat3` 一处）；②采样核键范围（帧范围游标单调、标量轨回绕、全局支跨度）；③枢轴式（局部位移 +ΔP、调色板 ×T(−P)——**非** 11-20 回滚的 `T(p)·W·T(−p)`）。验收向量在两份执行摘要 F 节；落码后重取第 54 轮同口径读数再归因。
- 坑实录：①unicorn 里改 EIP 的调用点替身须对准「call 的下一条」，原指令流的 `fstp` 弹栈要单独跳——两次画错区间各出一类假读数（slerp 全零／权重减半）；②矩阵 `this` 是 12 浮点行主序 3×4，按 16 浮点列主序造单位阵会让除恒等四元数外的对拍全错；③字节级回扫找 push 实参会把别的指令里的 0x6a 当 push——改 capstone 回溯反汇编；④`Machine.secs` 的节地址是 RVA，扫描须加基址；⑤探针自检报红先核自己的钉值：本轮十余处红回 asm 核后全是探针自身问题（节点族无键规则抄成标量的、vec3 缺省参是标量、无键例引擎不碰槽却比了槽、数值阈值随手定……），没有一处靠改引擎事实转绿；⑥姿态探针 v1 把 squad 写成 slerp 退化式——差值读数两侧同函数所以不敏感，上轮没暴露。
- 验证：零行为代码不跑全量（聚焦口径）；`cargo test --workspace --test evidence_index_format` 结果见任务记录；四探针双跑同哈希。

## 第 58 轮（2026-11-27，菜单像素面写码窗 T3——E-0302 第 57 轮落码契约消费：四元数序／采样核＋全局钟＋KGAO／枢轴式三刀；聚焦验证三刀＋收班全量门）

- 任务：用户令「那开始进行写码」——消费 `e0302.md` 第 57 轮「落码契约」1–8 与「勘正候选」，按「先写证据契约与验收向量、后写行为码」推进。零 REA job、零 War3.exe 启动/attach、零视觉判读（像素只做确定性数值统计；menu_preview 为我方自产程序）。任务记录 `.zcode/plans/menu-consume58-e0302-20261127.md`；认领块与消费注记在 `e0302.md`／`e0303.md`。
- 基点：HEAD=origin/main=`4b75fe08`（第 57 轮登记提交）；工作树无他窗在途改动 ⇒ 主目录直做。
- **验收先行**：新套件 `crates/war3/tests/anima_sampler_e0302.rs`（14 测）先于行为码写就，实现前编译红 24 处；向量取自在档摘要的引擎真实执行读数（`e0302-sampler-emu.txt` B／F 节 29 条、`e0302-pivot-trs-emu.txt` E／F 节）与姿态探针语料读数（`e0302-corner-death-pose.txt` B／D／E／F／I 节）。
- **刀① `7b4ad0ab` 四元数分量序（契约 4）**：`anima.rs::quat_to_mat3` 改读 (x,y,z,w)、恒等常量 (0,0,0,1)（共享代码全域生效，含对局实体路径）；第 55 轮锚 `corpus_unresolved4_default_reading_displaces_visible_parts` 改名并翻转（0.22254／1.66627＝齿轮骨恒等首键被读成绕 z 180° 的指纹）。
- **刀② `a272dcb9` 采样核＋全局序列钟＋KGAO（契约 1／2／3／5／8）**：新子模块 `render/anima/sampler.rs`（`frame_ranges`／`locate`／`eval_*`／`sample_scalar`／`Skeleton::evaluate_in_sequence`——菜单路径求值入口；旧整轨入口 `evaluate`、`sample_track` 与对局实体路径不动）；`SeqClock` 增逐全局序列累加钟（FUN_6f77b8a0 逐式）；`geoset_anim.rs::alpha_at` 改经 `sample_scalar`（闭区间、末键后回绕、域内无键取 1.0f、全局轨取 time_g）并更正头注对 E-0303 的引证；`Model3dRenderer::render_animated_in_sequence(frame_ms: i64, global_times)`、`menuflow/window.rs` 钟随模型建。
- **刀③ `3427e040` 枢轴式（契约 6／7）**：`evaluate_in_sequence` 局部位移＝KGTR 采样＋P本−P父；菜单路径调色板＝`build_bone_palette_band`（逐节点 `T(−P)·W`→逐组等权平均）；2026-11-20 回滚的试验式函数族加注「非引擎式、不在渲染路径上」。
- **验收结果（产品对引擎执行读数与探针语料读数，14/14）**：sampler-emu F 节 29 条零不符；`_exp` Stand `max|ENG−旧整轨|` 279.57053／60.95298／659.42108（登记 …6.95296／…9.42108）；四元数序敏感 4720.58008／8398.03125、受影响几何集逐个相同；全局钟口径差 3976.58496／4710.26953／4427.21533（登记 …58422／…26885／…21535）；角层 Death 可见件 AABB 18 件×2 帧；**枢轴 I 节十六个 max 与八个位移顶点计数逐数等于登记值**（MainMenu3d 86.24／994.24／556.45／500.61、对旧整轨 13170.83、759／5465／5465／4747；`_exp` 41.33／3824.19／3233.85／4041.98、1733／3629／3629／3629）；e0301「证伪锚」经置换模型法复现 360/1256·996.52、172/780·2.83 ⇒ 产品≡修正式 M2≡引擎执行（文件数据域）。
- 验证：三刀聚焦口径（新套件＋lib 单测 20／0＋触及域回归 23 套件 139／0／0＋`cargo check --workspace --all-targets` EXIT=0＋rustfmt 单文件）；收班全量门（主目录，HEAD=`3427e040`＋本窗文档在途，无他窗在途改动）：预热 `cargo test --workspace --no-run` 1 轮即 rc=0（无 LNK1104）→ `war3rs.ps1 test` **EXIT=0，301 块 3052 passed／0 failed／0 ignored**（含新套件 `anima_sampler_e0302` 14/0、`evidence_index_format` 5/5）；`war3rs.ps1 build` **EXIT=0**（release 43.63s）；10:24:30–10:30:36。基线对照：`ad0a5eae` 296 块 3026/0/0 → 第 55 轮 295 块 2996/0/0 → 本轮 301 块 3052/0/0。
- **落码后同口径读数**（`package-milestone` EXIT 1→0〔第二跑空比对 REPRO match〕；`dist/menu-preview/menu_preview.exe` sha256 `b4521f8e1765580f63ff62f99a5ed32b0ce873de5cdf4f2803b055771a3066d8`，manifest `source-commit=3427e040…`；对照＝第 55 轮包帧 `new55*`〔两包间菜单代码零变化〕；脚本 `readout54.py`；产物 `.local/menu-consume58-20261127/readout/`）：
  - 首帧 `t=0.0ms`×10、帧文件 **10/10 逐位相同**（`8318bd89…6f3281`）；`DUMP-CAM` 与 `SUBMIT-AUDIT screen=2` 十跑同、与对照同。
  - 读数表（真 RGB 序）：上带 88.8／95.6／71.9、中行首格 (89.8,97.2,111.3) **不变**（上带、中带 8 个宏格逐位同对照）；**全帧均 (71.8,75.9,89.6)→(83.5,88.9,103.2)**〔+16.3／+17.1／+15.2%；对参考 (102.5,106.8,126.8) 的差距 1.43／1.41／1.42×→**1.23／1.20／1.23×**〕；**bright 17,763→25,118**〔+41.4%；原始计数对参考 238,508＝13.43×→9.50×——**计数比含分辨率因子，不是面占比差距**：参考图 1999×1125 的 `[::2,::2]` 采样数 563,000 是我方 800×600 的 120,000 的 4.69 倍；按面占比＝参考 42.4%、我方 14.8%→20.9%，差距 **2.86×→2.02×**（第 44 轮包 19.4%＝2.18×）；台账此前各轮「bright 差 N×」均为计数比，同含该因子〕〕；alpha==0 像素 0。
  - 宏格差（4×3）：变化全在**底带四格**——bright +1502／+3282／+2542／+29（3531→5033、1796→5078、2391→4933、2762→2791），luma 85.50→115.83、58.90→126.58、68.29→121.50、83.92→85.16；上带／中带 0。按钮列 r2 luma 74.1→85.4（参考 45.9——我方高于参考，比值 1.61×→1.86×）。
  - `--time-offset` 对照（各 2 跑、逐位相同）：50000 相位（t=16667ms）全帧均 (76.2,80.6,94.6)→(86.9,92.5,107.2)〔对参考 1.35／1.33／1.34×→1.18／1.15／1.18×〕、bright 20,039→26,860〔面占比 16.7%→22.4%，对参考 42.4% 差 2.53×→1.89×；原始计数比 11.90×→8.88×〕、中行首格 (94.1,102.0,117.1) 不变；667 相位全帧均 (75.0,79.4,93.1)→(86.9,92.6,107.2)、bright 19,298→27,045；变化同样全在底带。
  - **判读（按数字如实）**：第 54 轮登记的两项未决——全帧约 1.4× 偏暗、bright 反向——在落码后同向收敛（偏暗差距 1.42×→1.22×；bright 由低于第 44 轮包转为高于并靠拢参考），与第 56／57 轮「候选根因＝四元数序＋枢轴」的证据级回答一致；残差（全帧 1.22×、bright 面占比约 2×、按钮列下段 luma 高于参考、中行首格 1.5–1.6×）**无归因证据**，是否原版同相位应有须由原版同相位、同宽高比机械对拍裁定（他机／用户手动），本窗不调参数。
- 未决（本轮现行）：①看板臂与「不继承」臂（菜单 7 个看板节点）、非骨类型节点矩阵来源、locator 缓存瞬态（e0302.md 第 57 轮未决 1–3）；②相机键轨 TRS 记录采样路 `FUN_6f77d460` 未做执行对拍（沿旧整轨采样）；③E-0303 契约 8（KMTA 解析与消费）；④对局实体路径的键范围与枢轴（路由对局线）；⑤全帧偏暗与 bright 的剩余差距、按钮列下段偏亮——待原版同相位对拍；⑥全局序列时间数组构造期初值取 0（契约 5 累加式隐含）。
- 下一窗入口：原版同相位、同宽高比机械对拍（他机／用户手动，新预览包在档）；或沿留取证班（看板臂 `FUN_6f77c7f0`／`FUN_6f77d560`、相机轨 `FUN_6f77d460`、KMTA 解析）。
- **用户目测回执（2026-11-27 上午；进度分析窗代录，纯文档零码零 job）**：用户回报「我上午打开看了，还是有差距」。对象=第 58 轮包（`dist/menu-preview/menu_preview.exe` sha256 `b4521f8e…`，manifest source-commit `3427e040`，10:18 出包；判包依据=本机该程序当日末次启动记录 10:41，晚于出包）。判读：菜单像素面 D2 维持**未通过**（用户目测连续第三次未过：11-22「还是不对」→11-25「与 war3 还是有差距」→本次），与第 58 节落码后同口径读数同向（全帧均对参考约 1.22× 偏暗、bright 面占比约 2×、按钮列下段偏亮）。用户未描述差距部位，本回执不作任何观感归因、不据此改码或调参。下一刀不变=原版同相位、同宽高比机械对拍（他机／用户手动）；本机可先行=沿留取证班（看板臂／相机轨 TRS 采样路／KMTA）。
- 坑实录：见任务记录（`--no-fail-fast`、`GeosetAlphaTable` 部件下标≠geoset id、CRLF blob 源文件跑 rustfmt 须恢复行尾、共享工作树禁 `git stash`）。

## 第 59 轮（2026-11-27，菜单像素面取证窗 L2——E-0302 第 57 轮沿留项闭证：看板臂／「不继承」臂／旗标位 0x40／相机键轨采样路＋E-0303 契约 8 消费侧；零桥执行对拍，零行为码）

- 任务：用户令「开始L2的取证」——任务书 `.zcode/plans/parallel-development-prompts-20261127.md`「L2」段（纯取证：闭 `e0302.md` 第 57 轮未决仍开项，给下一刀写码窗补落码契约修订稿与验收向量）。零 REA job（共享桥冷 ⇒ 零桥：capstone 逐指令断言＋`uc_emu32.py` 真实字节执行；每条读 asm 手写的式子先过执行对拍再入档）、零 War3.exe 启动/attach、零 `crates/` 触碰、零视觉判读、不改参数不重打预览包。任务记录 `.zcode/plans/menu-residual-ev-20261127.md`；认领块与增补节在 `e0302.md`（事实⑭–㉓）／`e0303.md`（事实㉑–㉕）。
- 基点：HEAD=origin/main=`2c9644ca`；Game.dll sha256 `e04d1716…09d0c3a`（三探针逐跑断言）。查库先行：任务书全部目标函数的 Ghidra 伪码已在库（零重投）；伪码隐去 ECX／EDX 隐参与栈布局处回零桥 asm 裁定。
- 产物（三探针双跑同 sha256；`uc_emu32.py --selftest` 10/10）：`probe_e0302_billboard_emu.py`→`e0302-billboard-emu.txt` **43/43**；`probe_e0302_camera_emu.py`→`e0302-camera-emu.txt` **15/15**；`probe_e0303_kmta_emu.py`→`e0303-kmta-emu.txt` **12/12**。
- **结论①看板臂（可落码）**：节点旗标字节 `&0x38` 四臂——`0x08→FUN_6f77e650`、`0x10→e830`、`0x20→ea10`（旋转体之后）、`0x38→e5a0`（旋转体之前），只换 3×3、平移行保留，结果＝`N·diag(|行0|,|行1|,|行2|)`；参考向量＝`target − eye`（`ctx+0x4c`，`|v|²≥2⁻²²` 才归一化；上游实参序为指令钉值、未做跨函数执行对拍）。门 `FUN_6f77c7f0` 的门一（动画对象 `+0x54` bit 0x100）置位途径两通道均为空 ⇒ `c7f0`／`d560` 在 1.27 静态面不可达，菜单看板节点只走位组臂。**语料影响面＝`MainMenu3D_exp` 6 个节点全为 0x08（根 `Dummy01`＋`Plane26／27／01／28／32`），只绑 gs7（20 顶点）**；其余 7 模型零个。
- **结论②旗标位 0x40（可落码）**：消费体 `FUN_6f77e210`（`db20` BONE 臂，`T(−P)` 之后、调色板拷贝之前）——三行 ← `normalize(根行)_i×|当前行_i|`，平移行 `x／y −= c×10`、`z ← 根平移行z − c.z×10`。语料 1 节点＝`MainMenu3d` 的 `Elwynn_Poppy_04`（gs19，5 顶点）。
- **结论③相机键轨（现行承载等价，不改）**：`FUN_6f77d460` 是 TXAN 旋转轨采样体（第 58 轮认领块「相机键轨 TRS 记录采样路」系误称）；真实采样链＝`FUN_6f12f3b0→6f77c1d0→6f77c2f0→6f77c560`，逐相机体 `eye=(position+KCTR(t))·M`、`target=(target+KTTR(t))·M`、KCRL→CCamera 轨 #5；三记录采样体对节点轨规则各 1600 例 0 不符 ⇒ 采样规则＝第 57 轮契约 2／3／5。**`MainMenu3d.Camera01`／`MainMenu3D_exp.Camera02good` 在 SEQS[0]（Stand）全部采样时刻引擎值＝旧整轨路径，最大 |Δ| 3.4e-10** ⇒ 该范围内登记「现行承载等价」。KCVS 缺席 ⇒ 可见度＝状态槽构造初值 1.0（门开）。
- **结论④「不继承」臂与类型分派（登记不落码）**：四体 `b4c0／b470／b450／b4a0` 公式与三施加体触发条件执行对拍（`fb40` 旗标字节 `0x00..0x7f` 全枚举 3072 例 0 不符）；菜单 8 模型节点旗标低字节只出现 bit3／bit6 ⇒ 该臂零触。节点类型号 RTTI 对合（1 Light／2 Model／3 Bone／4 Emitter／5 Emitter2／6 Ribbon／7 Event；HELP＝基类 typeId 0 ⇒ `db20` 空返）；非骨类型臂只登记适用范围（不写调色板）。
- **结论⑤E-0303 契约 8（KMTA，解析侧＋消费侧可落码）**：追加体 `FUN_6f785260`（`[层+0x30]!=0` 才入带）、帧字节写方 `FUN_6f77c440`（采样返 0 不写；否则 `v` 钳 `[0,1]`、`((v×255+512)>>14)&0xff`）各 200／800 例 0 不符；验收向量＝Logo 两档 Birth 帧字节 t=0／100／250／400／499／500 → **0／75／165／228／254／255**（带切线 Bezier；无切线读法 0／2／31／130／253／255 是错的）。新读数：层 `+0x24`＝纹理动画号（文件域对合）；`MainMenu3D_exp` 有 KMTF 层 13（30 键）与 TXAN 1 条。
- **仍阻塞**：KMTF 消费体（契约 10——`MainMenu3D_exp` 层 13 逐帧换贴图，产品现行恒用层静态纹理号＝实存差异候选）；TXAN 矩阵对 UV 的作用方式（契约 11）；看板参考向量的运行期取值与宿主矩阵来源；locator 槽初值；非骨类型臂体级。目标⑥（locator 缓存瞬态／全局支槽初值、E-0301 面板离位未复现）本窗未做，原样沿留。
- **勘正（含当面向用户更正的两处）**：①手算 `and …,0xfb` 的位读错（实为清 bit2 而非 bit1），一度误报「`c7f0` 恒返回 0、`d560` 是死代码」——执行对拍当场证伪，正确结论是「门一恒关」（两通道）；②参考向量方向口头说成「位置−目标」，按 asm 压栈序核实为 `target − eye`。另登记：`FUN_6f77d460` 误称（上）；E-0276 事实⑤ `FUN_6f7637e0` 实参序读反；第 57 轮事实⑬ `b470` 的直觉读法。
- **落码契约修订稿**：`e0302.md` 第 59 轮修订（6 维持；7 修订＝`L·T(−P)·W`，`W=D(s)·[BB]·S(q)·T(t)·W父`；新增 9 看板、10 旗标位 0x40、11 相机轨、12 不进菜单契约的两支）＋验收向量 `e0302-billboard-emu.txt` J 节 9 条／`e0302-camera-emu.txt` F 节 14 条；`e0303.md` 契约 8 写全＋验收向量 `e0303-kmta-emu.txt` G 节 12 条。
- 验证：零行为代码不跑全量（聚焦口径）。`cargo test --workspace --test evidence_index_format`（主目录，工作区 `docs/EVIDENCE.md` 含本窗两 token）**EXIT=0，5 passed／0 failed**，19:48:51–19:48:52（热态 0.28s）。三探针双跑同 sha256。
- 未决（本轮现行）：`e0302.md` 第 59 轮未决 1–8（看板参考向量运行期取值与宿主矩阵、看板／0x40 位对菜单残差的像素后果〔落码后同口径读数判定〕、locator 槽初值、E-0301 面板离位未复现、非骨类型臂体级、相机轨 Stand 外差异）；`e0303.md` 第 59 轮未决 1–5（KMTF／TXAN 消费端、层 `+0x24` 装载站、`FUN_6f13c890` 执行对拍）；第 58 轮未决④⑤⑥沿留（对局实体路径键范围与枢轴归对局线、全帧偏暗与 bright 残差待原版同相位对拍、全局序列时间数组初值）。
- 下一窗入口：**写码**——看板 0x08 臂＋旗标位 0x40（`e0302.md` 契约 7／9／10、验收向量 J 节）＋KMTA 层 alpha（`e0303.md` 契约 8、验收向量 G 节），落码后同口径读数；或**原版同相位、同宽高比机械对拍**（他机／用户手动）。KMTF／TXAN 消费端待取证窗。
- 坑实录：见 `e0302.md` 第 59 轮坑实录（位掩码不心算、capstone span、heredoc 吃 `\0`、Ghidra 伪码栈布局）；另：heredoc 内 `"\\n"` 被转义致 `str.index` 失败——长文本一律走编辑工具写片段文件再脚本拼接；行尾敏感的读写字节级做（`Path.read_text(newline=)` 不支持）。

## 第 60 轮（2026-11-27，菜单线取证窗 L1——Logo 可见绘制路径复核：帧树域定谳「CSpriteFrame 帧路可画出 Logo」＋Logo 落屏落码契约；E-0297 增补注记六／E-0295 增补注记九；零桥 capstone＋uc_emu32 真实字节执行，零 REA job，零行为码）

- 任务：用户令「开始L1的取证」——任务书 `.zcode/plans/parallel-development-prompts-20261127.md`「L1」段（纯取证：复核主菜单 Logo 的可见绘制路径。Q1 `+0x108` 这道门谁创建、背景/角层与 Logo 帧分别由谁创建；Q2 尺寸因子 `+0x58/+0x5c` 写方与 autosize；Q3 若帧路径可画出 Logo——帧矩形怎么来、`FUN_6f190000` 正交支视口、模型顶点在 UI 域的落位→定稿「Logo 落屏落码契约」）。零 War3.exe 启动/attach、零 `crates/` 触碰、零视觉判读、不改参数不重打预览包。任务记录 `.zcode/plans/menu-logo-framepath-20261127.md`；增补节在 `e0297.md`（增补注记六：事实㉓–㉙＋契约＋勘误＋勘正候选＋未决）／`e0295.md`（增补注记九）。
- 基点：开工 HEAD=`2c9644ca`（会话内他窗续提四刀至 `53066fe6`，落档前重取）；Game.dll sha256 `e04d1716…09d0c3a`（探针逐跑断言）。查库先行：E-0293②／E-0295③④⑤⑥⑩⑫／E-0297⑩⑬⑲／E-0140①②／E-0143／E-0222／E-0097／E-0268／E-0166／E-0052／E-0190② 在库零重投；正交支 `FUN_6f0a27a0`、CSpriteFrame 布局次表 `0x6f95a994` 槽 6/7 覆写体、槽 46/47 基体、槽 9 视口调用序与槽 11 实参序、相机附着体 `FUN_6f0956b0`、失效环泵 `FUN_6f0bd6b0/6f0bd280/6f0bd240`、哨兵初始化桩 `0x6f002f30` 在库为零——零桥直读。
- 产物：`evidence/parsers/probe_e0297_logo_framepath.py`→`e0297-logo-framepath.txt` **61/61**（哈希核对 1＋标定自检 1＋结构断言 22＋负结论双通道 9＋语料位型 3＋执行台 24＋对照 1），双跑同 sha256 `283a822476ee854fe13689744803c0dccb37f9b08bd59e480072684dfccc2de3`。执行台＝unicorn 跑真实构造体→真实 SetAllPoints/SetPoint→真实内容安装（尾调槽 57 入环）→真实失效环泵→真实槽 9 绘制链至 `FUN_6f12f0a0` 根基截取，设备挂真实 vtable `0x6f95d960`、OPENGL32 导入实参捕获；桩面与合成输入如实列于探针头注。
- **结论①（Q1）`+0x108`＝布局子对象（frame+0xb4）的 +0x54 有效标志**，不是命中区对象指针（`FUN_6f0a22b0` 先 `add ecx,0xb4`；`FUN_6f0bd460` 判 `[ecx+0x54]`）；写方＝`FUN_6f0bd920`（提交置 1）／`FUN_6f0a2730`（＝`FUN_6f0a1600` 与屏求交结果）／`FUN_6f0bd7e0`（尺度变化清 0）。E-0295 未决②销案。背景/角层与 Logo 帧同为 FDF 构造的 CFrame/CSpriteFrame，门同一体。
- **结论②（Q2）CSpriteFrame 尺寸＝内容包围盒自动定尺寸**：布局次表槽 6/7 覆写 `FUN_6f0a3320/6f0a3260`（`scale×因子` 为 0/NaN 时回退 `FUN_6f185880→6f1392d0`→CModelData +8/+0x14＝文件 MODL min/max）；因子构造初值＝0（`FUN_6f0bc420`），FDF Width/Height setter＝`FUN_6f0bd960/6f0bd7c0`。内容安装前矩形零尺寸于锚点、`+0x108`=0；安装尾槽 57 入失效环→求值得 {0.5285, 0.13, 0.6, 0.35355}（W=0.22355 H=0.1115，上沿 0.64 钳到屏 0.6）。E-0295③「静态退化」只对无内容态成立。
- **结论③（Q3）落位**：FDF 帧 flags2 bit0=0（真实构造体读数；bit0 置位站仅 CScreenFrame 构造体与相机附着体 `FUN_6f0956b0`〔门 精灵+0x98〕，帧带内两通道 38 站一致）⇒ 槽 46/47 返回 0 ⇒ 视口不收窄（glViewport/glScissor 全屏，屏帧所设）、正交盒＝屏矩形；正交支原点对＝**本帧布局矩形左下角** `(c1,c0)+裁剪原点` ⇒ 模型点 p 落 UI 域 (p.x+0.13, p.y+0.5285)；800×600 四顶点 x∈{17.91, 241.46}、距顶 y∈{18.20, 129.70}，NDC x∈[−0.9552, −0.3964] y∈[0.5677, 0.9393]（**Logo 完整可见**；包围球剔除门=1）。本窗此前按「视口＝本帧矩形」读出的「只见右上四分之一」建立在错误前提上，经重读槽 46/47 与执行台对照（bit0 强制置位才收窄到 [130,528,223,72]、仅 1/4 顶点在内）作废。战役屏 `CampaignMenu.fdf` TOPRIGHT 0.08,0.04 同机制：矩形 {0.5285, 0.65645, 0.6, 0.8}、顶点 x∈[544.36, 767.91]。
- **落码契约**：`e0297.md` 增补注记六「Logo 落屏落码契约」12 条（输入／尺寸／锚点／矩形／相机／位姿／落屏／视口／剔除／战役屏样本／不覆盖面／验收向量）＝写码窗消费入口；`menuflow/runtime.rs` 的 `LOGO-EMIT-SKIP reason=band-basis-writer-pending` 理由作废（勘正候选，未改）。
- **勘误（判读层，字节事实不变）**：E-0297 事实⑩「帧路死透定谳」、未决⑤ 终态「平移值=运行期观察面」、增补事实⑲「定位非零平移只能来自装载记录或相机取景」；E-0295 开发解锁判定 4、事实③④、事实①「双泵＝纯事件泵非 rect 写方」。勘正候选（未改，归归属窗）：E-0166「`DAT_6fbe55a8!=0 → vt+0xd0 显示`／=TFT=true 承载」极性（`vt+0xd0`＝隐、`DAT_6fbe55a8`＝`-loadfile` 暂存）；`fdf/layout.rs` 头注「构造初值未证」；`glue/builders.rs` 版本戳段注释；`evidence/harness/menu-acceptance-20261119.md` 差异报告行 6／第三节真机项 5；`docs/P0_EVIDENCE_GAPS.md` E-0297 行。
- 验证：零行为代码不跑全量（聚焦口径）。`cargo test --workspace --test evidence_index_format`：`cargo test --workspace --test evidence_index_format`（主目录；工作树 `docs/EVIDENCE.md` 含本窗两行增补 token）→ `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`，EXIT=0（表结构／标题状态日期／行序／开发增补单段上限／链接五项全绿）。。探针双跑同 sha256。
- 未决：`e0297.md` 增补注记六未决 1–7（内容模型文件身份＝`MainMenuLogo_V%d` 版本化名解析；基档贴图 `Textures\WarcraftIII-logo-alpha.blp` 本件 MPQ 解压失败；精灵 +0x98 置位条件；槽 55 实参 param_3；非 4:3 宽高比 UI 域换算；帧带外写站；Title 屏徽标是否同帧路）。
- 下一窗入口：**写码**——消费 `e0297.md` 增补注记六「Logo 落屏落码契约」（SPRITE 帧布局求解接内容界回退→帧路绘制：原点=帧矩形左下角、全屏视口、屏矩形正交盒；验收向量=契约 12）；内容模型与贴图资产身份先由资产窗定档。
- 坑实录：见任务记录（OPENGL32/CRT 导入桩清栈口径、`or` 立即数编码是 `/1` 非 `/7`、真实内容安装与 Draw 需模型动画对象的两个桩、共享档 HEAD blob 直造）。

## 第 61 轮（2026-11-27 晚，菜单像素面取证窗 L2 续班——E-0303 契约 10（KMTF 层纹理翻页轨）消费链闭证＋采样核三条补证；零桥执行对拍，零行为码）

- 任务：用户令「继续」（L2 班收口后续做阻塞项，拆两次提交推送；本节为第一批）。任务记录 `.zcode/plans/menu-residual-ev-20261127.md` 续班节。零 REA job（桥冷走零桥）、零 War3.exe 启动/attach、零 `crates/` 触碰、零视觉判读、不改参数不重打预览包。
- 基点：HEAD=origin/main=`53066fe6`；Game.dll sha256 `e04d1716…09d0c3a`（探针逐跑断言）。
- 产物（双跑同 sha256）：`evidence/parsers/probe_e0303_flipbook_emu.py`（sha256 `7e6fa107…2f0006`）→ `evidence/summaries/e0303-flipbook-emu.txt` **50/50**（sha256 `5161a3d1…3bc14`）。登记：`e0303.md` 事实㉖–㉝＋契约 10 写全（验收向量 L 节 14 条）；`e0302.md` 事实㉔–㉖＋契约 5 修订稿＋契约 2／3 前提注记。
- **结论①契约 10 闭（可落码）**：KMTF＝纹理翻页轨。类名 `CAnimFlipbookObj`（记录带）、`CAnimFlipbookStatus`（状态带）。启用门＝模型含 KMTF 键轨 ⇒ 工厂实参 3＝总层数 ⇒ `[动画对象+0xc8]` ⇒ 层遍历逐层追加记录 i＝层序号 i。每帧：行走器 `FUN_6f77c360` 采样进节点更新经全局 int 栈取的临时块（先置 −1）→ `FUN_6f12ede0` 逐层「槽值≠−1 且与当前贴图对象不同才换（Release 旧／AddRef 新／节点纹理表按纹理号取）」。采样＝整数轨：域内 n>1 取帧 A 键值、n==1 取该键、n==0 取 0、无键不写；线型不进记录（构造体硬写 0）、整数插值体是 `ret 0x10` 空桩。装载期组记录的初始贴图＝层静态纹理号。
- **结论①波及面（文件数据域，分量重）**：`MainMenu3D_exp` 仅层 13 含翻页轨（全局序列 21＝1290ms，30 键＝纹理号 18..47）；层 13＝材质 13 的唯一层，**被几何集 2（5285 顶点，全模型最大）使用**，静态 alpha 1.0、Stand 内缺省可见。层静态纹理号 0＝`Iceberg_New.blp`；翻页键值 18..47＝`ocean_h.01..30.blp` ⇒ 原版该面逐帧翻 30 帧海面贴图，产品现行恒取静态纹理号 ⇒ 贴图不同的实存差异（像素后果落码后同口径读数判定）。引擎采样验收向量（Stand，全局钟＝t mod 1290）：t=0→18、43→19、86→20、214→22、258→24、645→33、689→34、1289→47、1290→18、1333→19、6449→47、33332→43。
- **结论②采样核三条补证**（`e0302.md` 第 61 轮）：(a) 置序列体 `FUN_6f77b8e0` 收尾 `and [+0x54],0xfffffffa` 清已求值旗——写站普查：带内清 bit0 的只有 Reset 与置序列体两处，序列号 byte 写站只有四处 ⇒ 换序列必经置序列体 ⇒ 首遍旗清、定位槽重新钳位；(b) 定位体 `FUN_6f789eb0` 缓存语义逐指令转写对拍 7200 帧 0 不符，**第 57 轮无状态规则在引擎不变量下同样 0 不符** ⇒ 产品无状态 `locate` 与引擎等价、无需建模缓存；(c) **记录族构造体对全局轨把键时刻减首键时刻**（标量构造体执行读数：500／1000／2000→0／500／1500；九个构造体同式钉值）⇒ 契约 5 修订稿；菜单 8 模型全局轨 523 条首键时刻全为 0 ⇒ 菜单读数不变，归对局线。
- **勘正（含当面向用户更正的一处）**：一度只查 Reset 的调用站就断言「已求值旗只在 Reset 清、切序列后定位缓存沿用旧槽」并播报，查全 `+0x54` AND 站后作废（置序列体也清旗）；`e0302.md` 第 57 轮④「旗置位后信任缓存」改读为「缓存只是前向搜索起点」。第 52 轮未决②（`[ctx+0xc4]` 带与色基带拼接）销案（该带＝翻页轨状态带）。
- **仍阻塞**：契约 11（TXAN 矩阵对 UV 的作用方式）；绘制期经虚表追加的组记录是否改变槽位与层的对齐；翻页换贴图的像素后果（待落码）。
- 验证：零行为代码不跑全量（聚焦口径）。`cargo test --workspace --test evidence_index_format`（主目录）**EXIT=0，5 passed／0 failed**。探针双跑同哈希。
- 未决（本轮现行）：`e0303.md` 第 61 轮未决 1–6；`e0302.md` 第 61 轮未决 9–11（对局线全局轨波及面、节点姿态槽带、置序列体 +0x70 数组语义）；第 59 轮未决 1／2／4–8 沿留。
- 下一窗入口：**写码**——KMTF 翻页轨（`e0303.md` 契约 10＋验收向量 L 节；波及面＝`_exp` 几何集 2）＋看板 0x08 臂＋旗标位 0x40＋KMTA 层 alpha；或原版同相位、同宽高比机械对拍（他机／用户手动）。取证侧第二批：TXAN 消费端、E-0301 面板离位未复现、看板参考向量跨函数对拍。
- 坑实录：见 `e0303.md` 第 61 轮坑实录（负结论须扫全字段写站、合成输入照引擎内存格式、解析器复用前核结构、全局序列表预留、heredoc 吃 `\0`）。

## 第 62 轮（2026-11-27 深夜，菜单像素面取证窗 L2 续班第二批——E-0303 契约 11（TXAN 纹理动画矩阵消费端）闭证＋看板参考向量上游跨函数对拍与相机宿主来源＋E-0301「补偿后面板离位」复核；零桥执行对拍，零行为码）

- 任务：续第一批（用户令「继续」，拆两次提交推送；本节为第二批）：TXAN 消费端（契约 11）、E-0301「补偿后面板离位」未复现、看板参考向量跨函数对拍＋宿主矩阵来源。任务记录 `.zcode/plans/menu-residual-ev-20261127.md` 续班第二批节。零 REA job（桥冷走零桥）、零 War3.exe 启动/attach、零 `crates/` 触碰、零视觉判读、不改参数不重打预览包。
- 基点：HEAD=origin/main=`2d2a7c71`；Game.dll sha256 `e04d1716…09d0c3a`（三探针逐跑断言）。
- 产物（各双跑同 sha256）：`evidence/parsers/probe_e0303_txan_emu.py`（sha256 `050b3c8f…fc9fb`）→ `evidence/summaries/e0303-txan-emu.txt` **22/22**（sha256 `b94b9c1b…b244a`）；`evidence/parsers/probe_e0302_billboard_chain.py`（sha256 `9f1465b7…67939`）→ `evidence/summaries/e0302-billboard-chain.txt` **12/12**（sha256 `b42b2cb5…48ffd`）；`evidence/parsers/probe_e0301_pivot_panel.py`（sha256 `dfa035d3…670a`）→ `evidence/summaries/e0301-pivot-panel.txt` **7/7**（sha256 `17cd6b05…e4a7`）。登记：`e0303.md` 事实㉞–㊺＋契约 11 写全（验收向量 L 节 15 条）；`e0302.md` 事实㉗–㉛＋契约 9 取值来源补全；`e0301.md` 勘正注记二。
- **结论①契约 11 闭（可落码）**：TXAN 矩阵 i（i＝层 `+0x24` 纹理动画号；第 59 轮矩阵环输出）写在每帧 3×4 环表（`FUN_6f138ff0`，30000 槽、与骨矩阵共用）该实例环块第 i 槽。每趟逐层：`n=1` ⇒ 纹理单元 0；层标签＝(旗标 bit1 ? 11 : 10+2×[有纹理动画])，标签≥12 取矩阵、否则恒等（通道缓存只是 GL 状态管理）。**UV 作用式**＝`s' = m0·s + m3·t + m9`、`t' = m1·s + m4·t + m10`（GL：展开 16 浮点 `glLoadMatrixf`＋`glTexCoordPointer(2,…)`，行向量 (s,t,1)·M3×4 取 x,y）。KTAT＝纹理坐标平移。
- **结论①波及面**：3 层——`MainMenu3d` 层 3／27（`cloudstile2.blp`，几何集 13／27）与 **`MainMenu3D_exp` 层 12**（`SKY2.blp`，几何集 14；不是翻页的层 13）：全局序列 0／20 的慢漂移（145s 漂 −3.995、999s 漂 −16 个贴图宽度），TEXS 旗标 3 双轴 wrap ⇒ 周期性滚动。产品现行不应用纹理矩阵 ⇒ 实存差异（像素后果落码后同口径读数判定）。验收向量 15 条（`MainMenu3d` TXAN0／TXAN1、`_exp` TXAN0 各 5 个全局钟时刻）。
- **勘正（入档的旧读数两处）**：第 59 轮「运行期索引＝`0xc+纹理动画号`」不成立——`0xc` 是标签比较值、矩阵下标＝纹理动画号本身（E-0274 同句）；第 59 轮／E-0274「0 路把两对象指针当 vec3、无几何意义」不成立——0 路＝控制器两个局部向量 eye=(0,0,1)、target=(0,0,0) ⇒ 参考向量 (0,0,−1)。
- **结论②看板参考向量上游（`e0302.md` 事实㉗–㉚）**：整条链按真实字节执行——`FUN_6f2d8110 →(有 CAMS) FUN_6f76f9b0`〔相机轨 #8→target、#7→eye〕`→ FUN_6f7637e0 → FUN_6f12f0a0 → FUN_6f12e900 → FUN_6f77c260 → 行走器`：三站实参恒为两出参原指针、帧带 `+0x30／+0x34`＝eye／target、看板体实读＝normalize(target−eye)、骨调色板与直调行走器逐位相同（48 例＋反向对照 12 例）。相机宿主两条：精灵路 `FUN_6f12f3b0`（在用两站＝精灵绘制体，实参＝精灵局部矩阵；`FUN_6f12f410` 不可达）与带渲染路 `FUN_6f12f7e0 → FUN_6f12ec90 → FUN_6f77c280`（栈顶＝条目基；菜单背景 CAMS 在用）。
- **结论③E-0301 面板离位（`e0301.md` 勘正注记二）**：回滚试验式对引擎真式的可见顶点偏差 ≤0.024（角层四模型 62 序列逐 100ms）⇒ 不是「传送离位」；审计大数 997＝「无补偿读法把绕远枢轴（z≈498.5）单键 180° 旋转件转离原位」的量（TopLeft 两档 4 节点、4 几何集，补偿后回原位 0.02，菜单态不可见）；分量序修正后 TopRight 两档归零。与同档「黑顶唯一因果＝混合趟深度写关门」相合。
- 验证：零行为代码不跑全量（聚焦口径）。`cargo test --workspace --test evidence_index_format`（主目录）见任务记录实际输出。三探针双跑同哈希。
- 未决（本轮现行）：`e0303.md` 第 62 轮未决 1–7（纹理矩阵像素后果、`[实例+0x58]` 写方、第二通道字段写方、D3D 路径、同层 KTAT＋KMTF 并存、纹理坐标数组模式）；`e0302.md` 第 62 轮未决 12–14（参考向量运行期数值、带渲染路逐相机体 `FUN_6f77cdd0` 体级、精灵路宿主矩阵生产体执行）。
- 下一窗入口：**写码**——KMTF 翻页轨＋TXAN 纹理平移（`e0303.md` 契约 10／11）＋看板 0x08 臂＋旗标位 0x40＋KMTA 层 alpha；或原版同相位、同宽高比机械对拍（他机／用户手动）。取证侧：带渲染路逐相机体 `FUN_6f77cdd0` 对拍（菜单背景相机在用体）。
- 坑实录：见 `e0303.md`／`e0302.md` 第 62 轮坑实录（合成对象字段偏移、比较值与加数、旗标数组越界、L1 Rig 的预挂替身、调用站点实参在被调方入栈）。

## 第 63 轮（2026-11-28，菜单像素面写码窗 M2——E-0303 契约 8／10／11 与 E-0302 第 59 轮修订契约 7／9／10＋第 62 轮增补 9 消费：KMTF 翻页轨／TXAN 纹理平移／看板臂＋0x40／KMTA 层 alpha 四刀；聚焦验证四刀＋收班全量门）

- 任务：用户派工「M2 窗：纯消费写码，菜单像素面——把 L2 取证窗（第 59／61／62 轮）闭证的五项落进菜单渲染路径」，按价值序四刀各自提交，连带勘正层 `+0x24`／`+0x28` 读法；落码后同口径读数、出新预览包并报用户。零 REA job、零 War3.exe 启动/attach、零视觉判读（像素只做确定性数值统计；menu_preview 为我方自产程序）。任务记录 `.zcode/plans/menu-consume-anim-20261128.md`；认领块与消费注记在 `e0303.md`／`e0302.md`。
- 基点：HEAD=`3b38219c`（origin/main `15c8fbcf`＋两笔派工档纯文档提交）；工作树无他窗在途改动 ⇒ 主目录直做。
- **验收先行**：四个新套件先于行为码写就，预期值由测试直接解析在档摘要（不手抄）：`menu_layer_flipbook_e0303.rs`（刀①）、`menu_texanim_e0303.rs`（刀②）、`anima_billboard_e0302.rs`（刀③）、`menu_layer_alpha_e0303.rs`（刀④）。
- **刀① `f508821f` KMTF 层纹理翻页轨（E-0303 契约 10）＋连带一**：解析（`model/layer_tracks.rs`）／启用门／采样（`render/layer_anim.rs`）／渲染器逐帧换绑；翻页候选贴图 30 张进纹理表走既有装载链。连带一＝`locate` 全局支比较前减首键时刻（E-0302 第 61 轮修订稿契约 5）——旧锚 `anima_sampler_e0302`「全局·首键前」是第 57 轮探针手造记录上的读数，改以新探针 `probe_e0302_gseq_firstkey.py`（真实记录构造体＋真实采样体，摘要 `e0302-gseq-firstkey.txt` 5/5）的读数改写（任务书「只有两处旧锚」之外的第三处，如实登记）。
- **刀② `9e884fd3` TXAN 纹理动画矩阵（E-0303 契约 11）＋连带二**：采样核 `render/anima/texanim.rs`、逐部件 UV 矩阵写回顶点缓冲（不挂 `animate` 的无骨架提前返回之后）。连带二＝层 `+0x24`＝纹理动画号、`+0x28`＝UV 集号读法勘正（`MainMenu3d` 几何集 27 顶点 UV 由 (0,0) 改取 UVAS[0] 实值、越界计数全 0；E-0274「原版数据怪癖」勘正候选记入 e0303.md，不改 e0274.md）；旧锚三处改写（任务书点名两处＋同族派生 `menu8_mesh_index_counts_no_strip_expansion` 的越界计数）。**范围纠正（针对刀①）**：刀①把层动画表建在通用构造 `ModelMesh::build` 上、对局实体路径（`entity_render`／`game_frame`）受波及，违反「只接菜单路径」；本刀改 `build` 恒空表、新增 `ModelMesh::build_menu`，加守卫测试。
- **刀③ `6e51769a` 看板四臂＋旗标位 0x40＋参考向量（E-0302 第 59 轮修订契约 7／9／10、第 62 轮增补 9）**：新探针 `evidence/parsers/probe_e0302_billboard_fixed.py`→`evidence/summaries/e0302-billboard-fixed.txt`（7/7，双跑同哈希；B／C／D／E 节 51 条固定向量，任务书许可的新文件）；`render/anima/billboard.rs`＋`sampler.rs::node_step`／`Skeleton::evaluate_facing`／`bone_palette_band`；渲染器 `set_facing`、`menuflow/window.rs` 每帧交入相机对。契约 10 文字「normalize(根行)_i×|当前行_i|」与执行读数（矩阵积 `{根单位行}·D`）在根行非轴对齐时不同，作勘正候选入 e0302.md。
- **刀④ `a0fe6bdf` KMTA 层 alpha（E-0303 契约 8）**：解析（层子块分派增 KMTA）＋`LayerAnimTable::layer_alpha`（`sample_scalar`＋`visibility_byte`）＋渲染器层字节状态；语料带 KMTA 的层只在 Logo 两档、Logo 像素面仍 LOGO-EMIT-SKIP ⇒ 对现行菜单画面零影响。
- **验收结果**：四套件 9／6／8／4 全绿——`e0303-flipbook-emu.txt` L 节 14 条、`e0303-txan-emu.txt` L 节 15 条（直调采样核与经装载链两路）、`e0302-billboard-emu.txt` J 节六条、固定向量 B4／C7／D32／E8、chain C 节三条样例（按打印舍入区间核对）＋`C_REF` 逐值、`e0303-kmta-emu.txt` G 节 12 条，均对引擎真实执行读数逐值相同；WARP 接线四条（逐帧换贴图／逐帧 UV 平移／看板朝向相机／逐帧层字节）。
- 验证：四刀聚焦口径（新套件＋触及域回归 23／25／26／27 块 802／812／820／824 passed、0 failed、0 ignored；`cargo check --workspace --all-targets` 与预览包特性集 check 各 EXIT=0；rustfmt 单文件）；收班全量门（主目录，HEAD=`a0fe6bdf`，无他窗在途改动）：预热 `cargo test --workspace --no-run` 1 轮即 rc=0（无 LNK1104）→ `war3rs.ps1 test` **EXIT=0，302 块 3079 passed／0 failed／0 ignored**（同法数第 58 轮门日志＝298 块 3052/0/0；差＝本窗四个新套件 +4 块 +27 测；含 `menu_layer_flipbook_e0303` 9/0、`menu_texanim_e0303` 6/0、`anima_billboard_e0302` 8/0、`menu_layer_alpha_e0303` 4/0、`evidence_index_format` 5/5）；`war3rs.ps1 build` **EXIT=0**（release 40.09s）；16:52:09–16:58:03
- **落码后同口径读数**（`package-milestone` run1 EXIT=1〔与旧基线哈希不一致，预期〕→ run2 EXIT=0〔空比对 REPRO match〕；`dist/menu-preview/menu_preview.exe` 9,534,976B，sha256 `a1f7af6928ccb1f86e08d6d52f683766fab4daba9b5f5ae6f14122f6e3bb76de`，manifest `source-commit=a0fe6bdf…`；对照＝第 58 轮包帧 `post58*`；脚本 `readout54.py` 逐字节未改；产物 `.local/menu-consume-anim-20261128/readout/`）：
  - 首帧 `t=0.0ms`×10、帧文件 **10/10 逐位相同**（`a41639ef…d5671b`）；`DUMP-CAM` 与 `SUBMIT-AUDIT screen=2` 十跑同、与对照同；日志差异只在 `MODEL3D-*` 行（`tex=42 flipbook=on flip_tex=30`，`tex_fail=0`）。
  - 读数表（真 RGB 序）：上带 88.8／95.6／71.9、中行首格 (89.8,97.2,111.3) **不变**（上带、中带 8 个宏格逐位同对照）；**全帧均 (83.5,88.9,103.2)→(74.1,81.0,97.0)**〔−11.3／−8.9／−6.0%；对参考 (102.5,106.8,126.8) 的差距 1.23／1.20／1.23×→**1.38／1.32／1.31×**〕；**bright 25,118→18,065**〔−28.1%；面占比 20.9%→15.1%，对参考 42.4% 的差距 **2.02×→2.81×**〕；按钮列全高 luma 63.5→61.3（参考 53.3）、r0／r1 不变、r2 85.4→78.9（参考 45.9）；alpha==0 像素 0。
  - 宏格差（4×3）：首帧像素差 37,775/480,000（7.87%），**全在底带四格**——bright −1203／−3282／−2471／−97，luma 115.83→99.69、126.58→80.58、121.50→87.18、85.16→83.75；上带／中带 0。
  - `--time-offset` 对照（各 2 跑、逐位相同）：50000 相位（t=16667ms）全帧均 (86.9,92.5,107.2)→(76.0,83.1,99.6)〔对参考 1.18／1.16／1.18×→1.35／1.29／1.27×〕、bright 26,860→20,539〔面占比 22.4%→17.1%〕、上带 88.8／95.6／71.9→78.3／86.8／60.4、中行首格 (94.1,102.0,117.1)→(101.7,109.9,124.7)，像素差 62.94%；667 相位全帧均 (86.9,92.6,107.2)→(77.0,84.2,100.6)、bright 27,045→19,472〔−28.0%〕、上带→86.7／95.2／72.1、中行首格 (94.0,101.9,117.0)，像素差 57.42%。
  - **判读（按数字如实）**：五项落码后，首帧全帧均与 bright **低于**第 58 轮包、离参考更远（第 58 轮为靠拢）；首帧变化全在底带四格；稳态相位两包差异遍布各宏格。残差（全帧约 1.3–1.4×、bright 面占比约 2.5–2.8×）**无归因证据**，本窗不解释、不调参；是否原版同相位应有须由原版同相位、同宽高比机械对拍裁定（他机／用户手动）。
- 未决（本轮现行）：①原版同相位、同宽高比机械对拍（他机／用户手动）与用户对新包的目测回执；②`e0303.md` 第 62 轮未决 2–6（环块槽数写方、第二通道字段、D3D 路径、同层 KTAT＋KMTF 并存序、纹理坐标数组模式）与 TEXS 其它 wrap 旗标、层旗标 bit1 支；③`e0302.md`：「不继承」臂、门二支、相机锚定位 0x80、非骨类型臂、locator 缓存瞬态不建模；带渲染路逐相机体 `FUN_6f77cdd0` 体级（未决 13）、参考向量运行期数值与宿主矩阵非恒等（未决 12、14）；运行期旗标字节与文件旗标的装载对应站未逐；④对局实体路径的键范围／枢轴／层动画（归对局线）。
- 下一窗入口：原版同相位、同宽高比机械对拍（他机／用户手动，新预览包在档）；取证侧候选＝`FUN_6f77cdd0` 对拍、参考向量运行期数值（未决 12）、残差的原版同相位读数。
- 坑实录：见任务记录（带点旧工具链目录事件、解析失败即 skip 让新套件空转通过、契约「不接／不变」须有代码门、摘要样例按 4 位有效数字打印不能按 1e-5 复算、heredoc 吃反斜杠）。
- **补记（2026-11-28 17:10，用户令「编译新包看看」）**：本节读数所用包＝16:48 出的 `a1f7af69…`（source `a0fe6bdf`）。17:10 强制真重编后重出包（代码面未变）：`dist/menu-preview/menu_preview.exe` sha256 `2209f66af7ce640f6b6395ca04cfd8303ecf7507176f277ac0fe255ab9f67392`，manifest `source-commit=bc58490d…`；与前一包只差 24 字节链接元数据，headless 装配日志零差异，首帧×3／offset 50000／667 的帧与本节帧逐位相同——读数不变。`dist/` 里的包当时以 `2209f66a…` 为准（其后见下三条）。
- **用户目测回执（2026-11-28 17:33；对象=17:10 重编包 `2209f66a…`）**：「中文文字还是方块」。运行日志（约 21 秒、主菜单停屏、无点击）无报错、`CJK-FACE ok`、`font-hooked=8`。
- **追刀⑤（同窗，提交 `da7a5c5e`；纯消费零 REA job）**：根因＝`render/atlas.rs::AtlasGlyphProvider::slot_of` 的图集 miss 支用主 face（FRIZQT）缓存打包、且只按不带面标记的键登记放置（`git blame`：该支属 `0984e29a3`〔2026-11-13〕，接管提交 `61ccc79d`〔2026-11-19〕只加了键标记与度量路由）⇒ 接管帧的汉字＝dfst 的字宽＋FRIZQT 的缺字方块——**自接管生效起即如此**（接管生效前按代码走 FRIZQT 回退，同样取不到汉字；本窗未回放旧包验证）；在档验收 `menu_cjk_font_takeover` 只断言日志计数（度量面），且在 `fontraster` 门内、不在默认门。修正＝miss 支按 face 路由取缓存＋`GlyphAtlas::ensure_glyph_keyed`（带面标记的键入图集）；依据＝`e0275.md`「基准裁决注记（2026-11-19）」，注记补见该档。验收：新套件 `font_cjk_atlas_e0275` 先红（`单`@16 的 CJK 槽图集像素矩形 (7,12)＝FRIZQT 缺字尺寸，dfst 位图 (16,17)）后绿 3/3；`fontraster` 门内 14 套 137/0/0；默认特性回归 27 块 824/0/0。
- **修正后出包（`ed7034ac…`，source `da7a5c5e`）**：headless 日志同前（图集条目数、页数、计数都不变——每个字原本也占一个图集位置）；首帧 10/10 逐位相同；相对修复前变化像素 0.99%（文字区域：4×3 宏格 c3 三格 992／2374／589、外接框 x[61,719] y[137,526]）；上带不变；中行首格 (89.8,97.2,111.3)→(89.7,97.2,111.2)；全帧均 (74.1,81.0,97.0)→(73.9,80.9,97.0)；bright 18,065→18,073；按钮列全高 luma 61.3→61.0。offset 50000／667 的变化像素各约 0.99%。新包已为用户打开；用户复看回执未到。

## 第 64 轮（2026-11-28，菜单像素面写码窗 M2 追刀⑥——用户回执「天空把水面罩住了了」：数据定谳＋E-0303 事实⑲／契约 9＋E-0274 事实④＋E-0291 事实① 提交带刷新序落码；逐趟带带内序登记未决）

- 任务：用户 2026-11-28 目测修正包（`ed7034ac…`）后报「天空把水面罩住了了」。回执本身不作归因——先用确定性数据判定现象、引入轮与证据闭合面，再只按闭合面落码。零 REA job、零 War3.exe 启动/attach、零视觉判读（自产 `menu_preview` 消融取帧，像素只做数值统计）。任务记录 `.zcode/plans/menu-consume-anim-20261128.md`「追刀⑥」节；消费注记在 `e0303.md`／`e0274.md`。
- 基点：HEAD=`ec2592db`（=origin/main）；工作树无他窗在途 `crates/` 改动 ⇒ 主目录直做。
- **数据判定（消融取帧：`WAR3_EXP_PART` 白／黑名单，角层压掉 `WAR3_EXP_PART_TL/TR=999`，UI 四边形照画；脚本 `.local/menu-consume-anim-20261128/abl.sh`、`ablan.py`）**：
  - 产品绘制序＝几何集登记序；契约 8 深度态恒过不写 ⇒ 重叠处后画件覆盖先画件。
  - `ed7034ac…`：水面（几何集 2）画到 **140,873 px**（行 411–599），最终留存 **39,470 px**（28%）；行 411–489 零留存（天穹〔几何集 14〕30,784／其他后画件 33,189）；水面×天穹都画到的 63,973 px 无一由水面留存。CPU 光栅（产品求值链，近面裁剪）：水面足迹 149,652、被后画件盖 105,746。
  - 旧包同法：第 58 轮包 `pkg58-3427e040.exe` 足迹 140,920／留存 39,502——**覆盖在本窗之前已存在**（当时该几何集贴静态 0 号贴图 `Iceberg_New`，刀①换上翻页贴图后才显形）；第 53 轮包 `pkg54-89722cbd.exe` 留存 **25**／35,755、第 44 轮包 `ctrl-dist-ef81d3f8.exe` **4,034**／35,755 ⇒ **自第 53 轮起**（契约 8「ALWAYS＋不写深度」落码、排序路未落；事实⑭「ALWAYS＋排序路自洽」只落了前半）。
- **证据复读（raw 在库）**：提交体 `FUN_6f1375c0`＋门体 `FUN_6f1387e0`（首个帧字节≠0 的趟 `槽条目+0x18`<2 ⇒ 逐趟带，否则距离带）；刷新 `FUN_6f139800`＝逐趟带 walker→距离带 walker；逐趟带 walker `qsort(FUN_6f137d50)`＝槽条目 +0x10 **纹理对象指针**→0x14 字节→`[child+0xc]`；翻页换贴图体 `FUN_6f12ede0` 逐帧改写该键。运行期对合：第 49 轮 MM 相位逐趟带计数 13＝`_exp` 的 fmt<2 件数。
- **落码 `eb946421`**：`drawpass::submit_band`／`draw_order_bands`；`Model3dRenderer::set_queue_bands`（构造缺省关，只给主菜单背景模型渲染器开启——角层与对局路径不变）；`q1_compare` 按 raw 勘正（纹理对象指针先于逐字节、非 bit1 组终判渲染对象指针；E-0274 事实④ 勘正记入 e0274.md 消费注记）。新套件 `menu_queue_bands_e0303` **5/5**（接线前 4/5 红：带序开启后中心仍＝不透明色）。
- 验证（聚焦口径，全量门未跑）：默认特性回归 **13 块 743／0／0**（lib 657＋`anima_billboard_e0302` 8＋`anima_seqclock_e0302` 14＋`drawpass_e0274` 5＋`menu_bg_material_table_e0303` 3＋`menu_layer_alpha_e0303` 4＋`menu_layer_flipbook_e0303` 9＋`menu_queue_bands_e0303` 5＋`menu_texanim_e0303` 6＋`model_coverage_audit` 3＋`model_mesh_segments_e0285` 10＋`render_e0295` 10＋`render_frame3d` 9）；fontraster 门内 `game_client_menu` 11＋`game_client_menu_mouse` 9＋`menu_nav_e0270_e0271` 9＋`preview_runtime_e0008_e0094` 7＝**36／0／0**；三种 `cargo check` EXIT=0；`evidence_index_format` 5/5。
- **落码后同口径读数**（`package-milestone` run1 EXIT=1〔与 `ed7034ac…` 哈希不一致，预期〕→ run2 EXIT=0；`dist/menu-preview/menu_preview.exe` 9,536,000B，sha256 `697a1ad73c2915b7153beed9616aab6cf8e327932d3f5510088b21bacbf28173`，manifest `source-commit=eb946421…`；对照＝`ed7034ac…` 帧 `postK5*`；headless 装配日志零差异）：
  - 首帧 `t=0.0ms`×10、帧文件 **10/10 逐位相同**（`8cf77f82…`）；offset 50000／667 各 2 跑逐位相同（`df0ca6ce…`／`fabfb1f5…`）。
  - 读数表：上带 88.8／95.6／71.9→**88.9／98.1／72.2**；中行首格 (89.7,97.2,111.2) 不变；全帧均 (73.9,80.9,97.0)→**(74.1,81.1,98.8)**〔对参考 (102.5,106.8,126.8) 差距 1.39／1.32／1.31×→1.38／1.32／1.28×〕；bright 18,073→**18,261**〔面占比 15.1%→15.2%，对参考 42.4% 差距 2.81×→2.79×〕；alpha==0 像素 0。
  - 变化位置：首帧变化像素 51,800（10.79%；>8 差 18,251）——宏格 c1 r0（24,949 px；luma 95.6→98.1、均 RGB 的 B 111.5→123.5、bright 951→1045）、c1 r1（21,533 px；luma 84.0→85.3、B 100.4→109.5）、c2 r0 3,846、c0 r0 1,078（>8 差 0）、c0 r1 48、c2 r1 346；**底带四格与 c3 r0／r1 零变化**。offset 50000：变化 60,222（12.55%）、全帧均 (75.8,82.9,99.6)→(76.0,83.1,101.6)、bright 20,547→20,745；offset 667：65,423（13.63%）、(76.9,84.1,100.7)→(77.0,84.3,102.8)、19,480→19,679。
  - 消融复测（`697a1ad7…`）：「全不画」帧与 18 张逐部件单画帧同上一包**逐位相同**（部件自身的画法未变）；三件加色件的最终帧贡献——修前 **0／0／0 px**（`!6`／`!7`／`!8` 消融帧与全帧逐位相同＝三件在最终帧零贡献；其足迹被天穹覆写 42,566／11,761／145 px，另链 216、冰山 25）→修后 **42,849／11,761／145 px**（逐通道均差 6.61／3.97／33.50）。水面读数**不变**：画到 140,873／留存 39,470，行 411–489 零留存。
- **未落／未决（如实）**：逐趟带带内序——比较器主键＝纹理对象指针（运行期堆地址），天穹与水面同带、先后正落此项 ⇒ **用户回执所指现象本刀不改变**。取证向量＝主菜单相位读排序后指针表 `DAT_6fbc6be8`（条数 `DAT_6fbc6ba0`）逐条记录→槽条目→纹理对象（详 `e0303.md` 消费注记追刀⑥）；在档先查第 49 轮跑 3 原始采样（他机）；替代通道＝原版同相位帧（4:3 进菜单首帧）与消融帧做区域统计对拍。距离带带内序（键 `[渲染对象+0x120]`）未承载——语料域距离带全为档 3 加色、深度恒过，绘制可交换。
- 坑实录：见任务记录追刀⑥验证节（rustfmt 把纯 CRLF 盘面改成 LF、提交前按字节还原；`cut -c` 截中文行成乱码；旧包对照须用留存副本——`dist/` 出新包后旧路径即指向新包）。

## 第 65 轮（2026-11-28，菜单像素面写码窗 M2 追刀⑦——用户回执「还是盖住的啊」：E-0303 事实⑭设备态极性勘误＋E-0274 事实④带内序落码）

- 任务：用户 2026-11-28 目测第 64 节包（本机重出 `9ea69a91…`，source `636d5c0d`）后报「还是盖住的啊」——与第 64 节预登记一致（带内序未落项）。从第 64 节闭合路径 (a) 入手：第 49 轮跑 3 原始采样**实为本机在档**（第 64 节记「他机」——11-26 起开发在另一台机器做，本机 reflog 只有 `pull: Fast-forward`、dist 停在 11-25 旧包，已先按用户令重出作修前基线）。闭合带内序证据时回 raw 核比较器方向，暴露矛盾（升序下天穹后画会盖冰山）⇒ 追到设备态机四体逐指令核，定谳**事实⑭极性读反**。零 REA job、零 War3.exe 启动/attach、零视觉判读；取证＝在库 raw 复读＋零桥 capstone。任务记录 `.zcode/plans/menu-depth-polarity-20261128.md`。
- 基点：HEAD=`636d5c0d`（=origin/main，pull 而来），工作树干净、无他窗在途 ⇒ 主目录直做。
- **证据定谳**（`evidence/summaries/e0303-devstate-polarity.txt` 90/90；`evidence/summaries/e0274-menu49-q1-texorder.txt` 62/62；详情 `e0303.md`「勘误·事实⑭设备态极性」事实㊻–㊽、`e0274.md` 增补节、`evidence/experiments/menu49-runtime-probe.md` 补读节）：
  - CGxDeviceOpenGl 逐 draw 渲染态＝基态 `[ctx+0x388]`（基类构造 `FUN_6f0e3ee0` 置 0x7f；此后只有位 0 经全局包装 `FUN_6f0e3480` 被 2D 绘图临时关／还原）∧ ¬槽条目 +0x04 旗（槽 38 暂存 0x14 字节的首 dword；模型路两条喂入路径首域同此）。差分体 `FUN_6f0eaa60` 位值＝`bit(基态)∧¬bit(旗)`、**有变化才发射**——Ghidra thiscall 折叠藏了 `FUN_6f0ea2a0`／`FUN_6f0eb3c0` 的 ECX/EDX 隐参，第 52 轮据此读成「位→使能」的绝对映射。
  - **旗标是关闭掩码**：旗 0（filter 0/1 无 shading 位，含水面、天穹、冰／岩件）＝LEQUAL＋写深度＋CULL 开；旗 0xA（加色）＝关雾＋关深度写；旗 0x10（TwoSided）＝CULL 关。第 53 轮契约 8 落成「恒过不写／加色写深度／TwoSided 剔除」——全反。
  - 带内序：比较器 `FUN_6f137d50` 非 bit1 组＝纹理对象指针无符号升序、同指针按渲染对象指针（壳 `FUN_6f1378b0` 真→−1；walker `FUN_6f1380a0` 升序走表）；第 49 轮跑 3 的 13 条记录解码：child 下标＝几何集下标、纹理对象地址≡`0x24bf0110`＋TEXS 下标×0x40（静态 10 格点零失配、水面当时格点 37）⇒ 文件域代理＝部件本帧有效纹理 TEXS 升序；采样序＝[4,16,5,17,1,3,9,15,10,0,11,14,2]，水面恒为逐趟带末位。
  - **作废**：事实⑭结论句「ALWAYS＋排序路自洽」、第 52 轮契约第 8 条「菜单语料承载」、第 64 节归因前提「契约 8 深度态恒过不写」。改述＝菜单背景走 LEQUAL＋写深度的深度测试路；排序路只决定等深度件与不写深度件的先后。
- **落码 `b1376463`**：`render/model3d.rs`——`DepthCompare`／`PartDepthState`／`menu_effective_state(flags)`、`PartPipeline` 菜单支改经该式（对局支不变）、`part_tex_ids`（翻页每帧改写）、`render` 在 `queue_bands` 开启时走 `draw_order_bands_sorted`、审计面 `part_depth_states`／`part_texture_ids`；`render/drawpass.rs`——`q1_proxy_record`＋`draw_order_bands_sorted`；`render/layer_anim.rs`——`static_texture_id`；新套件 `menu_band_order_e0274` 11 测；`render_frame3d::menu_material_blend_alpha_depth_and_culling` 旧锚三条按勘正改写。产品承载差：CULL 仍关（正面绕序未取证）。
- 验证：新套件两条 WARP 行为测试在旧实现上先红 0/2→绿 11/11；`war3rs.ps1 test` 首跑 EXIT=101＝`evidence_index_format`（本窗索引行超字数，已修）→ 正式口径 **EXIT=0，305 块 3095 passed／0 failed／0 ignored**；`war3rs.ps1 build` EXIT=0；特性门 `cargo test -p war3 --features "render fontraster win32" --no-fail-fast` **EXIT=0，307 块 3044／0／0**。
- **出包与同口径读数**（本机 RTX 3060；修前 `9ea69a91…`→修后 `c15e774bf6bee2d4c705185ef0c954d7f1bcd9208b1b3c6d0719a03315ed3e76`〔9,574,912B，source `b1376463`；run1 EXIT=1 对修前基线、预期 → run2 EXIT=0 `match`〕；脚本 `.local/pkg-analyze-20261128/readout.py`／`readout54.py`／`probe_wyrm.py`）：
  - 方法校准：修前包水面画到 140,873／留存 39,470／首留存行 490／重叠归属 30,784·0·33,189——与第 64 节逐项相同；角层开亮度 88.9/98.1/72.2、(74.0,81.1,98.8)、18,258 ↔ 在档。
  - 消融（角层关）：水面留存 **39,470→74,755 px**（28.0%→53.1%），首个留存行 **490→411**；水面×天穹 63,973 px 归属 天穹 30,784／水面 0／其他 33,189 → **天穹 0**／水面 22,453／其他 41,520。其余件留存：天穹 273,913→224,243、gs1 0→24,743、gs3 16,513→21,268、gs4 10,638→14,603、gs16 61,796→48,860、gs17 7,352→5,094、gs9 0→726、gs10 4,334→2,742、**gs11 3,852→0**、加色 gs6 52,573→41,763。
  - **gs11（FrostWyrm 贴图几何集）t=0 全没入**：屏幕右下（x 559–644、y 497–599），绑定姿态高度 z∈[−241,78] 而水面 z∈[68,149] ⇒ 大部分在水面之下；相位 2,000／5,000／10,000／16,667／25,000ms 留存 0／0／1,125／0／0。修前被「后画覆盖」整片画在水面之上；修后水面按深度遮挡水下部分＝引擎深度测试路的行为。**是否与原版同相位一致＝几何／姿态面未对拍**（需原版同相位帧）。
  - 亮度（第 54 轮配方，角层开）：上带 **88.9/98.1/72.2→88.9/103.8/72.4**〔参考 135.3/173.4/140.9〕；中行首格 (87.9,92.6,109.2)→(87.8,92.4,109.1)〔参考 (153,153,176)〕；全帧均 **(74.0,81.1,98.8)→(74.7,84.0,102.5)**〔对参考 1.385/1.318/1.284×→1.372/1.271/1.237×〕；bright **18,258→22,500**〔面占比 15.2%→18.75%，对参考 42.4% 差距 2.79×→2.26×〕；首帧 5/5 逐位相同（`14bf7711…`→`b8546621…`）。
- 判读：只报数与方向——在档三项残差（全帧均、上方中部、bright）全部向参考靠拢；第 54 节登记的「bright −23.7% 背离」自本轮回转，与「第 53 轮契约 8 极性反」相容。是否即原版应有结果待原版同相位、同宽高比机械对拍与用户目测。底带四格方向不一（−4.5／+5.9／−11.9／−3.9），未归因、未调参。
- 坑实录：①读数脚本路径多打一层目录写到仓库外（已挪回并逐级 `rmdir`）；②`--dump-frame` 落盘自动加 `.s2` 后缀；③新套件断言三处自错（水面静态 TEXS 号是 0、末位指逐趟带内、对照序漏距离带件）——改断言不改行为码；④验证期改源文件注释会触发 lib 重编；⑤本机＝第 49 轮运行期采样所在机。
- 未决（现行）：①CULL 开（正面绕序／glFrontFace 调用站）；②GL_DEPTH_TEST 使能切换站；③距离带带内序；④同纹理件终判的渲染对象指针序（推断级）；⑤多层层材质趟≥1 暂存地址与槽条目步长 0x24 错位；⑥gs11 等件的原版同相位几何对拍；⑦沿留：第 64 节余项（原版同相位对拍与残差归因、e0303.md 第 62 轮未决 2–6、e0302.md 未决 12–14）。
- **用户目测回执**：2026-11-28 目测新包 `c15e774b…`（source `b1376463`，本窗打开）报「**现在很好了**」——回执对象＝该包整体（含追刀⑤ CJK 修正、追刀⑥ 带序、追刀⑦ 深度态极性＋带内序），未分项；本窗报告已点名 gs11 没入水面与 CULL 未开，用户未单独裁决 ⇒ 上条未决①–⑦沿留，销项待用户令。

## 第 66 轮（2026-11-29，菜单像素面取证窗——用户令「推送后继续分析」：模型光源链定谳＋库内勘误登记 E-0304；纯取证零码）

- 任务：推送 `636d5c0d..af04cc3b` 后继续分析第 65 节包（`c15e774b…`）的残差（首帧全帧均仍偏暗 1.372/1.271/1.237×、bright 面占比差）；入口=同一设备态机的光照位（bit0→GL_LIGHTING）与 E-0303 事实④「菜单零灯雾」旧读法。
- 基点：HEAD=`af04cc3b`（=origin/main），工作树干净、无他窗在途 ⇒ 主目录直做；零 `crates/` 改动、零 War3.exe 启动/attach、零 REA job（零桥 capstone 直读盘面 Game.dll，未动共享桥）。
- **证据定谳**（摘要 `evidence/summaries/e0304-model-light-chain.txt` **236/236**，sha256 `48f422bf…fea20` 双跑同值；详情 `docs/evidence/e0304.md`）：
  - **引擎灯对象→全局灯表→选灯堆→设备八灯环全链闭**：LITE 创建体 `FUN_6f13d9c0@0x6f13d9c7` 直调 CreateLight `FUN_6f0cc450` 入全局灯表 `[0x6fbba150/154]`；逐物体选灯 `FUN_6f0cc650(ecx=8, 物体位置)`（模型批带调用站 `0x6f13a547`）按格键缓存、权重=`强度/(1+d·a+d²·b)+环境强度`（a/b=设备衰减对，设备初始化一次性设 **线性 0／二次 0.0005**），入二叉堆（方向光在前、点光按权重降序），**上传 `n=min(候选灯数−1, 上限)` 盏**（上限=设置值 0→1／1→4／其余→8，静态缺省 8），余槽补禁用；逐灯增量环 `FUN_6f0ead80` 发 `glLightfv(GL_POSITION／GL_AMBIENT／GL_DIFFUSE)`（色=字节×强度×1/255）与两衰减系数。`ctx+0x4c8` 域=**逐灯脏旗**（非使能镜像）。
  - **LITE→灯字段映射闭**：类型 Omni⇒点光；漫反射色=int(节点色×255) 字节、强度=节点 +0x11c 原值（240/280/170/265/240）；环境强度=节点 +0x15c（0）；创建即禁用，逐帧步 `FUN_6f77f2d0` 置 `使能=(可见>0)`（无轨缺省 1.0）并写世界平移为位置 ⇒ 模型灯逐帧在施。
  - **带色顶点格式恒开 `GL_COLOR_MATERIAL`**：交织绘制站 `FUN_6f0f1a40`（`[ctx+0x228]==3`）与起收站 `FUN_6f0f12f0／6f0f1730` 均 `glEnable(0xb57)`，初态重放 `glColorMaterial(GL_FRONT, GL_AMBIENT_AND_DIFFUSE)` ⇒ 逐顶点色接管材质环境/漫反射，引擎 `glMaterialfv(AMBIENT_AND_DIFFUSE)` 对此类几何无合成效果（EMISSION 仍有效）。
  - **语料**：解密档 `MainMenu3D_exp`（sha256 `d974d486…b8ec`）LITE 5 条全 Omni 无键轨（枢轴/色/强度逐值在档）；18 几何集**受光 13／Unshaded 5**，每集仅 1 套 UV＝**无逐顶点色数据**（色字节必为逐几何集展开）。
  - **运行期旁证**：第 47 轮探针原始采样 `light_src_head2` 槽 0/1＝点光、x=343.514／−306.761＝Omni01／Omni03 ⇒ 菜单相灯在施；两槽均点光 ⇒ 场景缺省方向灯未使能 ⇒ 候选 5 盏、上传 4 盏。
- **库内勘误（登记于 e0304.md，索引行与 e0235/e0303 尾注同步）**：①E-0235 增补 bb「模型 LITE 带与 CGxuLight 队列无直接对接」负结论不成立；②E-0303 运行期注记「8 灯镜像全 0＝灯全禁 ⇒ 菜单零灯贡献」不成立（雾零贡献不受影响）；③E-0022/E-0234 GL 枚举标名错一位（0x1200=AMBIENT／0x1201=DIFFUSE／0x1208·0x1209=LINEAR·QUADRATIC_ATTENUATION）；④E-0235 scene_lights 四处注记（权重 f32／方向光支=强度+环境强度／n 式／`FUN_6f0e3390`=雾设置）。
- 判读（只报事实与方向）：受光层加光照后输出 `色基×Σ(灯色·强度/255·att·max(N·L,0))`，逐顶点钳 [0,1] ⇒ **只会 ≤ 现行「受光层当 Unshaded 全亮」**，不能单独解释「我方偏暗、bright 偏少」——第 54 节残差归因保持开放；本灯链是正确性缺口（产品零灯承载与原版不符），落码后预期受光件远灯面/背光面变暗、近灯面持平。
- 未决（现行）：**E-0304 五项**——①选灯物体位置来源字段与菜单背景实例世界位置（决定 4 盏取舍）；②场景缺省灯 ApplyLight 虚调用站；③灯色超 1 的驱动行为（glLight 参考页=不钳制）；④色字节缓冲构建体与色基/帧字节对接（Unshaded 层 `EMISSION+色基×Σ灯` 落码前置）；⑤雾使能偏好门。第 65 节未决①–⑦沿留。
- 下一入口：取证窗先闭未决①④ → 写码窗「受光层光照消费刀」（契约三项见 e0304.md；验收=同口径读数方向性校验＋权重/堆序/衰减逐值单元例；原版同相位机械对拍仍不可用）。
- 登记：EVIDENCE 索引 303 条（E-0304 行）；TRACKS 台账行／范围／可写刀／待取证四处；`docs/evidence/e0235.md`、`e0303.md` 尾勘误注记；README 菜单像素面段一句；任务记录 `menu-light-chain-20261129.md`。
- **续作（2026-11-29 同窗取证·E-0304 增补一；脚本 v2 362/362、摘要重生成双跑同哈希 `883a8a16…c03d`）**：
  - 选灯位置调用形闭：`FUN_6f13a0e0(精灵, 对象)`→`FUN_6f13a510` 以 `M([精灵+0x64]) × [对象记录+0x10c]` 调 `FUN_6f0cc650(8, 位置)`；精灵类 RTTI 定名 `CSpriteMini_`（`+0x64`＝3×4 位置/朝向基，E-0274 在库的每帧写方），同一式也喂视锥剔除；对象记录枢轴 `+0x10c`＝逐子对象累加÷子数（调用方只对子数>1 的表项调）⇒ 未决①收窄为①′（每几何集所属对象记录的类属与叶子枢轴取法）。
  - **勘正本节「带色顶点格式恒开 GL_COLOR_MATERIAL」的适用域**：色材只随奇数档（带顶点色 1/3/5）开；设备五个独立顶点缓冲槽（含色槽）全镜像只有构造清零与释放、无喂数站；交织 Begin 唯一调用方是精灵四边形发射带 ⇒ **MDX 模型批不走带色格式（强推断），材质路径成立，Unshaded 层仅 EMISSION=趟色**——v1 未决④销案、消费契约 3 改订；受光层公式不变（趟色×Σ灯·att·max(N·L,0)）。
  - 雾门闭（未决⑤）：`GL_FOG 使能＝状态位 ∧ (注册表键 Gfx NoFog==0)`。设备 vtable：基 `0x6f95d738`／派生 `0x6f95d960`（覆写槽 26–32，33–38 同体）。
  - 现行未决：①′②③④′⑥（详 e0304.md 增补一）；下一入口不变＝受光层光照消费刀（前置①′④′）。
- **续作二（同日·E-0304 增补二；脚本 v3 389/389、摘要 `493158a6…e32b` 双跑同值）**：未决④′闭——模型批顶点流格式＝材质槽带条目首 dword 常量 2（`FUN_6f1263c0@0x6f12644e`，E-0303 事实⑥与运行期原文同值），「模型不开色材」升为事实级；未决①′收口——对象记录枢轴构造清零、模型带唯一写方只做子对象累加÷子数、无 PIVT 种子 ⇒ 恒零，精灵 `+0x64` 即模型世界矩阵 ⇒ **选灯位置＝模型实例世界原点**。写码刀前置已闭；余①″＝菜单相世界原点与第 47 轮槽序（Omni01→Omni03）的对合留写码窗互证（按模型空间原点算的序是 Omni03→Omni04→Omni01→Omni05，对不上）。
- **续作三（同日·开写码窗即遇证据洞；E-0304 增补三，脚本 v4 476/476、摘要 `2e1b0ec5…5111` 双跑同值）——受光层光照消费刀标阻塞，零行为代码**：写码前复核前提时发现引擎有场景灯系统——`CLight::ApplyLight`（vtable 槽 3/9）即把灯置使能并带环境 (1,1,1)·强度 1.0、漫反射 (1,1,1)·强度 1.0、方向 (1,1,1)；缺省 CLight 一旦在主菜单施加，受光面＝趟色×clamp(1+N·L)，**比现行无光照还亮**，恰是「我方偏暗」的形状。这与第 47 轮镜像（槽 0/1 为模型点光，似无方向灯）冲突；镜像的类型/位置是可残留字段、使能位未采。场景灯未定前写光照方向可能整个相反 ⇒ 不写。原版 74 档 FDF 全文零灯语句（胶合灯来自代码建帧/场景类）。下一取证窗＝胶合场景灯面（收集器 +0x154 链消费体、菜单相活跃场景对象、精灵帧灯描述写方、CLight 设态 kind 语义；必要时运行期读八槽全量须用户批准）。前笔「受光层加灯只会更暗」的判读随之作废（前提未闭）。
- **续作四（同日·取证窗；E-0304 增补四，脚本 v5 812/812、摘要 `20cce319…714e` 双跑同值）——场景灯冲突闭、写码刀阻塞解除，零行为代码**：本机原版只读探针三跑（AGENTS 15:58 口径；跑 1 脚本崩溃致自动收进程未执行、窗口可能短暂在屏；跑 2 读数失败且旧判据在屏目击为真；跑 3 有效）。读得：场景缺省灯全程禁用、八槽零方向型记录 ⇒ 菜单相只有本模型五盏 Omni 在施且**全上传**（堆下标 0 为占位槽，v1「候选数−1」读错；5≤8 时求和与序无关）；**模型批雾开**＝线性／起 0.0／终 7000.0／色 (178,178,204)＝`UI\MiscData.txt` `[MenuZFog]` 第 2 组（装载器 `FUN_6f2c2d10`→场景雾类 CFog），UI 象限＝`[DefaultZFog]` 且雾关——第 47 轮「雾不生效」读于 UI 象限；雾字段按 glFogf 实参定名（起/终/密，E-0022／E-0234 旧标勘误、产品 `FogParamsE0234` 待正名）。「参考更亮」的来源＝雾（远处暗面被拉向雾色）而非场景灯。契约 v4：受光层逐顶点光照且 alpha 同受光照（v3 勘正）、Unshaded 仅 EMISSION、雾混 RGB 于纹理之后；验收输入/预期已列。现行未决（不阻刀）＝③灯色超 1 驱动行为、⑩雾因子逐片元/逐顶点、⑪进菜单瞬态、⑫槽带条目逐层写方。下一入口＝写码窗「模型批光照＋雾消费刀」（待用户发话）。

## 第 67 轮（2026-11-29，菜单像素面写码窗——模型批光照＋雾消费刀；E-0304 契约 v4；用户令「继续」）

- **任务**：落 E-0304 增补四契约 v4 第 1–7 条（主菜单背景模型批逐顶点光照含 alpha＋线性雾）；证据 ID＝E-0304（事实㉓–㉘、契约 v4），引用 E-0234（混合档／alpha 测试门）、E-0303（渲染态旗式、层 alpha、Unshaded）、E-0022/E-0056（雾字段名）。开工核对：Game.dll／War3.exe 哈希＝基准、解析器静态跑 783/783。零 REA job、零 War3.exe 启动。
- **落码**：新模块 `crates/war3/src/render/model_shading.rs`（引擎灯值域 `EngineLight::from_lite`、选灯稳态 `min(上限,候选)`、衰减 `1/(1+0.0005·d²)`、逐顶点灯项 RGB＋alpha 两路、`SceneFog::from_miscdata`（`UI\MiscData.txt` `[MenuZFog]` 第 `SPRITE_LAYER_VERSION` 组）、片元合成纯函数、LITE 灯表）；`render/model3d.rs`：顶点流 {pos3,uv2,light4} 36B（法线 NRMS 经调色板线性臂 CPU 蒙皮）、档 uniform 112B（雾四元＋雾色）、部件旗标四元（Unshaded／光照开／雾开——按渲染态记录 bit0/bit1，加色件与 Unfogged 件关雾）、`set_scene_shading`；`menuflow`：`load_menu_fog`＋`MenuRuntime.model_fog`＋背景支 `set_scene_shading(self.menu.model_fog)`（**只开背景渲染器**；角层与对局实体路径不动，着色未开时像素逐位不变）；`FogParamsE0234` 字段名按 `glFogf` pname 正名（数值不变）；`MenuMaterial.unshaded`、`ModelMesh.normals`／`lights`。
- **契约对照（如实）**：雾门改述为逐部件记录 bit1（契约 1/5 原写「模型批雾开」）；契约 3 alpha 条款在混合档的后果（透明受光件 alpha 测试门 192/255——灯项 <0.75 的片元整件丢弃；加色量随灯 alpha 缩放；不透明受光件帧缓冲 alpha＝灯项，上屏 blit 不混合）；契约 7(a) 光照例 d=0 为退化 ⇒ 测试取 d=1/300/1000。详 e0304.md 消费注记。
- **验证 (a)**：新套件 `menu_shading_e0304` **9/9**；定向回归 11 套件 94 项全绿；`cargo check -p war3 --all-targets`（默认与 `render fontraster win32`）rc=0；clippy 本刀文件零新增（既有红项在 trigger_host／anima／ground_pass／drawpass／terrain_model_load，不在本刀文件）。
- **验证 (b) 首帧同口径读数**（第 54 节配方；`dist/menu-preview/menu_preview.exe` sha256 `fc29030dca5682d9ff462f92f29c297945ef3cc584e4830b3b1d1479c0bbcfb0`，首帧 5/5 逐位相同 `e3f989951850335d`；产品日志 `MODEL3D-BG-FOG ok … index=1 mode=0 start=0 end=7000 density=1 color=(178,178,204)`）：上带 165.9/169.0/139.3〔参考 135.3/173.4/140.9；第 65 轮包 88.8/95.6/71.9〕；中行首格 (169.6,170.2,194.8)〔参考 (153,153,176)；改前 (90,97,111)〕；全帧均 (111.5,116.3,136.7)〔参考 (102.5,106.8,126.8)；改前 (74.7,84.0,102.5)〕；bright 61,098〔面占比 50.9%；参考 42.4%；改前 18.75%〕。
- **判读（按数字如实）**：预登记预期两条成立（全帧均值差收敛：偏暗 1.24–1.37× ⇒ 反超 1.08×；亮像素上移：面占比对参考 0.44× ⇒ 1.20×）。消融（临时构建「仅灯无雾」、已撤）：全帧均 (48.8,57.6,71.8)、bright 3,846 ⇒ **灯单独使画面变暗，雾是主要提亮源**；中行首格读数≈0.953×雾色（参考≈0.86×雾色）＝两侧该格都是「雾主导的天穹」，系数差与对拍相位差（第 42 轮候选⑤）相容。残差（全帧反超约 8%、亮面占比 1.20×、上带首格 1.23×）**无归因证据**，本窗不调参数；候选（均未证）＝对拍相位／`FUN_6f2c2d10` 尾段 Color 偏好三通道施加链（E-0303 残余，同一装载器）／雾求值粒度（逐片元 vs 逐顶点、|z| vs 径向）／参考图分辨率宽高比。
- **门禁**：`./war3rs.ps1 test` **EXIT=0，306 块 3104 passed／0 failed／0 ignored**（日志 `.local/pkg-analyze-20261128/gate-test-67b.log`；首轮 `gate-test-67a.log` 在 `game_client_entry` 三测红后中止——见门禁实案）；`./war3rs.ps1 build` **EXIT=0**（日志 `.local/pkg-analyze-20261128/gate-build-67b.log`）。出包：`war3rs.ps1 package-milestone` 首跑 EXIT=1（对第 65 轮包 `c15e774b…` 的 REPRO 失配＝代码已变，预期）→ 第二跑 REPRO match EXIT=0；dist／target 哈希一致。
- **未决**：e0304.md 未决③⑩⑪⑫ 沿留；新增 ⑬Color 偏好三通道施加链、⑭同相位同宽高比机械对拍（他机／用户手动）。
- **用户目测回执**：2026-11-29 目测第 67 轮包（`dist/menu-preview/menu_preview.exe` sha256 `fc29030dca5682d9ff462f92f29c297945ef3cc584e4830b3b1d1479c0bbcfb0`，source `f94fc02f`；用户以 `--datadir … --prefs-store memory` 自启）报「**现在的效果很好了**」＋「**取消和确认的按钮还是往左偏移了**」。回执对象＝该包整体（光照＋雾）；新报缺陷＝选项页右下「确认／取消」位置（推断＝选项页 OKButton／CancelButton——用户当轮在主菜单目测后进入的页；按名同带 KEY_OK／KEY_CANCEL 的屏另有自定义战役(6)／局域网装载(10)／观看回放(13)／载入存档(14)，面矩形同形右缘 773–774；通用对话框 DialogWar3 无标签文字、OptionsConfirmDialog 未渲染）。
- **机械核查（2026-11-29，零 REA job）**：产品布局矩形（800×600、UI_SCALE=1000）：OKBackdrop [545,785]×[462,526]、CancelBackdrop [545,785]×[513.5,577.5]（底板 240×64）；OKButton／CancelButton 面 [605,773]（宽 168），标签字形中心 689＝面中心；页签底板 [529,785]、面 [594,773]（标签中心 683.5）；主菜单列面右缘同 773、底板右缘同 785。FDF（`War3Patch.mpq!UI\FrameDef\Glue\OptionsMenu.fdf`，27371B，sha256 `9fbd1b7013d0d33b…`）：OK／Cancel 底板 `SetPoint BOTTOMRIGHT,"OptionsMenu",BOTTOMRIGHT, -0.015, 0.074／0.0225`＋`Width 0.24`、按钮 `TOPRIGHT 底板 −0.012, −0.0165`＋`Width 0.168`——与产品逐值一致（页签同锚 `TOPRIGHT −0.015`）。引擎 `FUN_6f2902c0`（FDF 初始化体，9089B）直调面＝23 体／114 站：绑按钮 `FUN_6f2922d0`×5、按名查帧 `FUN_6f09ef40`×39、建帧 `FUN_6f090b00`×7、初值装载 `FUN_6f295030` 等——直调面无对 OK／Cancel 的布局写站（间接／虚调用未排除；库内 E-0289 事实③同证：槽55 尾对控件层仅 `FUN_6f09ca50(0,0)`＝SetAlpha）。
- **续核（同日，零 REA job）**：①FDF 三版本（war3.mpq 24,700B／War3xLocal 26,111B／War3Patch 27,371B）对 OK／Cancel 与三页签的声明逐字相同；语料目录、1.27 安装、1.26 安装三处生效档同为 War3Patch 27,371B 版 `9fbd1b7013d0d33b…`（1.26 安装的 War3xLocal／War3Patch 两档内同此版）。②模板（`UI\FrameDef\Glue\StandardTemplates.fdf` War3xLocal 版 42,243B `5abcba7ab502e5bb…`）：`StandardMenuButtonBaseBackdrop`＝0.256×0.064、`StandardButtonTemplate`＝0.179×0.031、`StandardButtonBackdropTemplate` 角 0.016／底 0.032／内缩 0.004、`StandardButtonTextTemplate` 水平居中——页签不覆写宽度，OK／Cancel 覆写为 0.24／0.168 ⇒ 右缘同列、左缘比页签缩进 16／11 px 是 FDF 原文行为。③**窗口路径实测**（第 67 轮包 `fc29030d…` 原样 exe；窗口首次轮询到即移至 y=−30000，其后 702 次矩形采样零在屏；向本进程窗口投递鼠标消息点「选项」(683,319)→`MOUSE-CLICK-FIRED case=0x4`→`SCREEN-SWITCHED 2→3`，逐屏首帧落盘）：主菜单首帧 sha256 `e3f989951850335d…` 与无头路径同值；选项页首帧 sha256 `9c219c2aae7f2b1b…` 的数值定位——确认面 x∈[605,774) y∈[478,510)、取消面 x∈[605,774) y∈[530,561)、页签面 x∈[594,773)，与无头布局矩形逐值一致（样本 `.local/pkg-analyze-20261128/winpath/`，驱动脚本同目录上级 `drive_window.py`：按本进程 PID 定位窗口，不按标题）。④首跑驱动按窗口类名「winit window」定位失配（本库 winit 0.30.13 类名＝`Window Class`）⇒ 窗口留在屏上约 90 秒后被收进程，在屏时长未量；第二跑误选 winit 辅助消息窗（18×18）；第三跑起按 800×600 客户域筛窗成功。
- **判读**：产品与 FDF 锚式逐值一致 ⇒「往左偏移」不是产品对 FDF 的求值偏差。**不凭观感调位置。**登记未决⑤（本节）：①参照——原版同屏的实测矩形（原版截图做确定性读数，或运行期读帧矩形）；②所指对象——是否即选项页这一对；③引擎侧经虚调用／其他体的改位。待用户澄清后定向取证。
- **未决⑥（新登记）**：选项页背景层显隐——窗口路径选项页首帧 91.8% 纯黑（产品背景层屏域＝`MODEL_BG_SCREENS=[0,2]`，消费期承载）；原版 `FUN_6f2c2d10` 尾段三层精灵显／隐由调用方实参决定（E-0233 事实②），选项页及其余屏在原版是否保留 Background 层**未取证**——与「往左偏移」无直接关联，另列取证候选。

- **未决⑤闭（2026-11-29 续；详第 68 节）**：用户发来产品主菜单截图——所指＝主菜单**左中部**两枚「取消／确定」，非选项页 OK／Cancel（本节上两条对选项页的核查结论不变：「未复现」一句作废）。定址＝RealmSelect 子树（`RealmSelectCancelButton [35,383,114,406]`／`RealmSelectOKButton [215,383,294,406]`）；根因＝原版槽55 构造即隐藏、产品未落；第 68 节落码修复。

## 第 68 轮（2026-11-29，菜单写码刀——主菜单 RealmSelect 子面初始化隐藏＋case 0xe/0xf 显隐；用户截图定址；E-0166 勘误·纯消费零新 job）

- **任务**：用户报「取消和确认的按钮还是往左偏移了」＋产品主菜单截图 ⇒ 修主菜单左中部两枚杂散「取消／确定」。证据 ID＝E-0166（槽55 `FUN_6f2be270` 汇编 raw `out-20261112014252-e166a-bind55-fields-253c.json`）、E-0177（显隐极性）、E-0114（case 0xe/0xf/0x17/0x18）、E-0273 事实②、E-0270（入场布防机制）；字节锚＝零桥直读基准盘面（Game.dll sha256 `e04d1716…b09d0c3a` 开工核）。零 REA job、零 War3.exe 启动。证据契约与验收预登记于任务记录续作七。
- **根因**：原版主菜单初始化体对 `RealmSelect`（+0x220）做 `FUN_6f09ca50(帧,0,0)`＋槽52（＝隐藏，E-0177 极性）；只有 case 0xe（realm 模式进入链布防 tag 0xe 到期）槽53 显示、case 0xf 槽52 再隐藏。E-0166 事实①表当年把槽52 读作「显示」（早于 E-0177 极性定案）⇒ 产品自早期版本起把该子树（18 帧，含两钮与区域列表）常驻画在主菜单左中部（menuflow 档头「RealmSelect 子面」列为结构化沿留）。
- **落码**：新模块 `crates/war3/src/glue/evtrt/realmselect.rs`（锚常量 `realm_va`／`visibility_for_case`／`apply_slot55_init`／`apply_case`／`is_hidden`／`subtree_size`／`EventRuntime::realm_select_visibility`）；`glue/evtrt.rs`（`ActionEvent::FrameVisibility`；`dispatch_main_menu` case 0x0e／0x0f 臂）；`menuflow/assemble.rs`（屏 2 注册后隐藏＋结构化行 `MM-REALM-SELECT-HIDDEN frame=RealmSelect subtree=18 changed=true`；`reapply_main_menu_init`）；`menuflow/runtime.rs`（切入屏 2 重走）。承载＝RealmSelect 自身 `flags_c` 低 2 位（与 `show_war3_dialog` 屏隐同承载），后代经槽9 守卫随子树退出绘制与点击命中。
- **验收**：`tests/menu_realmselect_e0166.rs` 4/4＋`game_client_menu.rs::menu_realm_select_hidden_at_build`；全量 `./war3rs.ps1 test` **EXIT=0（307 块 3109 passed／0 failed／0 ignored**，日志 `.local/pkg-analyze-20261128/gate-test-68a.log`）；`./war3rs.ps1 build` EXIT=0；`package-milestone` 首跑 EXIT=1（对旧包 REPRO 失配＝代码变更后预期）、第二跑 EXIT=0——包 `dist/menu-preview/menu_preview.exe` sha256 `5878bb0a8e1c93277b08024e26f5034bf329c185bef00713330fc70de5ed4acb`。
- **窗口路径数值复核**（离屏驱动：按本进程 PID 定位窗口、首次轮询到即移至 y=−30000，其后 645 次矩形采样零在屏；`--dump-frame` 逐屏首帧）：新包主菜单首帧 sha256 `79fdc3cf7b05ca11…` 对旧包首帧 `e3f989951850335d…`——全帧仅 10,162 像素变化，全部落在 x∈[35,366] y∈[375,415]（两杂散钮范围），其余逐位不变；该窗 luma 最小值 0→77.4。
- **未决**：E-0166 未决⑦（版本文字帧／Logo 的 TFT 门槽52 极性——按 E-0177 字面＝隐藏，与现行「显」承载相反，需运行期读数）；realm 模式进入链本体（case 2/0x12/0x13→`FUN_6f2ec560`→tag 0xe/0xf 定时器泵）沿留；ControlLayer 初始隐＋入场定时 0x18 显示沿留（现行入场即显示，稳态相同）。同轮用户续报「水面一闪一闪」——第 69 节。

## 第 69 轮（2026-11-29，取证＋写码同窗——主菜单水面闪烁：E-0305 BLP JPEG 路四分量分量序定谳＋消费刀；用户令「还有水面会一闪一闪的」）

- **任务**：定位并修主菜单水面单帧闪烁。证据 ID＝E-0305（新登记；取证提交 `0917547c`，事实①–⑦、落码契约 1–4）；勘误引用 E-0235 刀4、E-0051 档头；复用 E-0303 事实㉝、E-0112、E-0057、E-0046。语料哈希＝四 MPQ（探针摘要 A 节逐跑断言）；Game.dll 不涉——零 REA job、零 War3.exe 启动／attach。证据契约与验收预登记于任务记录续作八。
- **根因**：WC3 BLP JPEG 路（kind=0）四分量流的分量原序是 (B,G,R,A)、全库 5,019 件零 Adobe APP14；产品自 E-0235 刀4（2026-11-15）起按 Adobe 反相 CMYK 解（以「与 PIL 对拍零差」为据——通用解码器同样把它当 CMYK，零差只证同错）⇒ 约 79% 贴图红蓝对调、alpha 深度 8 的 1,363 件透明度丢失。主菜单水面翻页轨 30 帧里第 3 帧指向的 `Textures\ocean_h.03.blp` 是 JPEG 路、其余 29 帧是调色板路 ⇒ 每圈（1.290 s）紫闪一帧。定谳手法＝同一画面的两种编码逐像素对拍（映射件差 1.61、旧读法 44.15）。
- **落码**：`crates/war3/src/blp/mod.rs` 四分量分支 `R=255−c2`、`G=255−c1`、`B=255−c0`、`A=255−c3`（c＝`jpeg-decoder 0.3.2` 对无 Adobe 标记流的输出）落 `Pixels::Bgra`；新增 `has_adobe_app14`；带 Adobe 标记的流（语料零样本）沿留 `Pixels::FourChannel`＋拒绝门。
- **验收**：新套件 `blp_jpeg4_e0305` 6/6、`blp_e0051` 旧 PIL 锚替换；全量 `./war3rs.ps1 test` 首跑 EXIT=101（唯一红＝w41 三图帧哈希钉，解码修正的预期后果；`--no-fail-fast` 复核 308 块 3114/1）→ 重钉后 **EXIT=0，308 块 3115 passed／0 failed／0 ignored**（`.local/pkg-analyze-20261128/gate-test-69b.log`）；`./war3rs.ps1 build` EXIT=0；`package-milestone` 第二跑 EXIT=0——包 `42895e32bdd43e8405eb24cd7c336c0a12a1b74ec09f7167bc44f923908b0392` REPRO match。连带：地形三图 w41 帧哈希重钉（E-0300 补记；单变量归因已验）。
- **窗口路径数值复核**（离屏驱动同第 68 轮；抓帧序列 240 张）：水面窗 >6 亮度变化像素占比 >0.10 的抓帧 12→**0**（最大 0.218→0.030）；「蓝降红升」签名消失；**残余**＝同翻页位置仍有单帧变亮 +1.51…+1.67（5 次／240 张）——调色板帧每通道 4 位对 JPEG 帧 8 位（E-0057／E-0046 转写，产品承载同构），原版是否同样未观测 ⇒ E-0305 未决④。
- **首帧读数**（第 54 节配方，5/5 逐位相同，sha256 `bad676d295d9c25ce3ce5c8a8c513e51f7a125121f3837c0a083f5416cc967e9`；修复前包 `5878bb0a…` 首帧 `79fdc3cf7b05ca111e5f14728a656b2a9315f72520502ebc4005ed4262fff649`）：全帧均 RGB (111.5,116.3,136.7)→(114.4,119.5,142.1)（参考 102.5,106.8,126.8：反超 1.08×→1.12×）、bright 61,789→61,960（51.6%；参考 42.4%）、上带三格 165.9/169.0/139.3→165.9/170.4/139.3（参考 135.3/173.4/140.9）、中行首格 (169.6,170.2,194.8) 不变（参考 153,153,176）；变化像素 53,925（11.2%），以蓝通道上升为主、落在含 JPEG 路贴图的格。数据驱动的色相修正，未调参。
- **基线作废**：**此前所有贴图相关像素读数、首帧哈希、对拍基线不再可比**（修复前红蓝分量不可信）——第 39–68 节在档读数只作历史。
- **未决**：E-0305 ①ijl15 内部映射未反编译 ②tag5∧alpha 深度 8 的 21 件 alpha 消费 ③±1 LSB IDCT ④残余单帧台阶需原版观测。用户尚未目测本包。

## 第 70 轮（2026-11-30，菜单像素面取证窗 M3——设备态与装载器沿留闭证：CULL 承载契约／GL_DEPTH_TEST 使能站／基态位 6／槽带条目旗式执行对拍／装载器尾段＝[MenuZFog]＋雾施加时序／三层帧显隐表；纯取证零码）

- 任务：闭第 65／67 节登记的设备态与装载器沿留未决，给下一把菜单写码刀铺契约。六问按值序：Q1「Color 偏好三通道施加链」、Q2 CULL 正面绕序、Q3 GL_DEPTH_TEST 使能切换站、Q4 基态位 6 语义、Q5 选项页背景层显隐、Q6 槽带条目 +0x04 逐层写方。证据 ID＝E-0303（增补节＋CULL 承载契约）、E-0304（增补五）、E-0233（增补节）。任务记录 `.zcode/plans/menu-devstate-ev-20261130.md`。
- 基点：开工 HEAD=`d85ceec7`（续作时 `af3246b7`，B4 两笔已入；工作树有 B4／W7 在途改动，共享文档一律自 HEAD blob 构造提交）；零 `crates/` 改动、零 REA job（共享桥未动）、零 War3.exe 启动／attach、零视觉判读。取证＝零桥 capstone 直读盘面 Game.dll＋`uc_emu32.py`（unicorn 2.1.4）执行真实字节；语料朝向段复用 `probe_e0302_keyrange_corpus`／`probe_e0302_corner_death_pose`／`probe_e0302_camera_emu`。
- **证据定谳**（探针 `evidence/parsers/e0303_devstate_cull_ev_extract.py` v1、摘要 `evidence/summaries/e0303-devstate-cull-ev.txt` **143/143**，带语料与两档 FDF 参数双跑同 sha256 `ac6b3bea78e77cf5abcef96dba54d3a2076da2223c6fb6bd8473ff6a8bfc4977`；不带语料的静态跑 126/126）：
  - **Q1 装载器尾段无「Color 偏好」**：是 `UI\MiscData.txt` `[MenuZFog]` 五键的装载（Style→态 1、Color→态 0、Density／Start／End→态 2／3／4；「态 kind6」是把 float 设态体的值类型标签当成了态号），对象是 CFog，挂到 Background 帧的环境效果链。设备雾期望块的写口唯一＝`FUN_6f0e3390`（直呼恰三＝`[DefaultZFog]` 初始化／CFog 施加／还原）。**时序闭**：三层帧是 CSpriteFrame（虚表 `0x6f95a8a4`），三元组＝槽 11 施加→槽 12 提交并冲刷绘制→槽 13 还原；两走查器只被冲刷体 `FUN_6f139800` 调用，冲刷体在胶合帧路只经 CSpriteFrame 槽 12 进入 ⇒ 背景模型批画在 `[MenuZFog]` 施加与还原之间，角层不受其作用。与 E-0304 事实㉘ 运行期读数相容。
  - **Q2 CULL 承载契约**：导入表（19 DLL）与镜像名串双通道负结论——引擎全程不调 glFrontFace／glCullFace，正面＝GL 缺省 CCW、剔除面＝BACK（Khronos 参考页初值，本窗取阅）。引擎矩阵真实字节执行：透视相机路正面 ⇔ `dot((v1−v0)×(v2−v0), eye−v0)＞0`（NDC 有向面积 ±0.269419）；正交路 ⇔ 绕序法向 z＞0（±0.16）。语料：背景模型全程全背面件仅 gs12／gs13（全程采样均在视点后、不上屏）；含视点前背面三角形的单面件＝gs0/1/2/3/4/5/10/11/16/17；角层可见件与 Logo 全正面 ⇒ 开 CULL 不整件剔除任何在屏件。
  - **Q3**：`GL_DEPTH_TEST` 全 .text 只有重放体尾的无条件 `glEnable`（上下文每次激活），无关站、无逐屏逐趟切换；glEnable／glDisable 调用站全集 31 条已列。
  - **Q4**：基态位 6 是功能位——「投影原样装载／清屏取设备清色」门（GL、D3D 各两读点，`test byte ptr [reg+0x388], 0x40` 恰四站），构造置 1 后无清零写方；产品无需承载。
  - **Q5 三层帧显隐**：写方只有两站——CGlueMgr 构造（无 `-loadfile`→显）与 ScoreScreen 退场族 `FUN_6f2e2790`（当前屏≠7→显）；SetScreen 与各屏代码不触 ⇒ 常规启动下三层在全部胶合屏常显（Title 0、MainMenu 2、OptionsMenu 3 无特殊地位）。选项页 FDF 无满屏不透明底板 ⇒ 原版选项页背景即 3D 背景层＋角层；产品 `MODEL_BG_SCREENS=[0,2]` 是承载差。
  - **Q6**：组记录 +0x04 的逐层写方＝`FUN_6f13ca00` 循环 0x6f13cbb7（层步 0x48／趟记录步 0x2c／组记录步 0x24）；旗式真实字节执行 297 例 0 不符，并**勘正 E-0303 事实㊽**：「bit31→|8」应为「shading 位 7（0x80）→|8」；组记录首 dword＝层 UV 集号≠−1 ? 2 : 0。
- **判读（只报相容／不相容，不归因）**：第 67 节残差候选②「Color 偏好三通道施加链未闭」——不相容，销案；候选①③④沿留。第 67 节未决⑥（选项页背景层显隐）闭。
- **交付分支**：可落码＝CULL 承载消费刀（e0303.md「CULL 承载契约」；wgpu `FrontFace` 枚举须以契约第 3 条两三角形在自家管线数值钉死）、三层背景层屏域扩到全部胶合屏（e0233.md 消费注记）、`MenuMaterial::from_layer` 旗式公式勘正（`render/model3d.rs:102` 的 `(shading>>28)&8` 应为 shading 位 7；菜单语料像素不受影响）。仍阻塞＝逐屏动态显隐（`FUN_6f2e2790` 进入时序）、对局实体路径的绕序与剔除面、D3D 派生体。
- 坑实录：①把 CFrame 基类虚表 `0x6f95a760` 当成 CSpriteFrame，一度得出「雾施加与还原之间无绘制」的错结论——落笔前按 RTTI 复核翻正（帧类一律按 RTTI 串定名）；②从任意地址起线性反汇编「证明」字节不是指令起点，结论不可用（`push 0x901` 站实为 `Ordinal_401` 行号实参）；③GL 枚举标名手写两处错（CW／CCW 对调、0xba1 误标逻辑操作），按 Windows SDK `gl.h` 逐值核对后才入档；④探针自错四处（位移正则、停止地址、调用站集合、输出标签）——均改断言不改事实。
- 未决（现行）：①第 65 节未决③（距离带带内序）与排序指针表 `DAT_6fbc6be8` 的原版运行期取值——纯运行期值，读点配方在 e0303.md 第 70 轮未决项 2，执行须用户另行批准并归他机；②第 65 节未决④⑤⑥沿留；③E-0166 未决⑦（TFT 门槽52 极性）运行期面沿留；④E-0304 未决⑮（背景模型的两条候选提交站与子链序）、⑯（帧路投影 z 域 [−500,+500] 与合成层站 [0,500] 的叠加）；⑤正交路「视图取恒等」前提沿 E-0216④／E-0233 消费注记四，本窗未重证。
- 登记：`docs/evidence/e0303.md` 增补节（事实 A–F、CULL 承载契约、勘正候选、未决项）、`e0304.md` 增补五（事实㉙–㉛、「Color 偏好」消费契约、未决 v6）、`e0233.md` 增补节（事实④⑤、事实②勘误、未决⑤ 闭）；`docs/EVIDENCE.md` E-0303／E-0304／E-0233 三行增补列 token；`docs/TRACKS.md` TR-RENDER 待取证①与前沿①、TR-GLUE 前沿行各一句；本节；任务记录。
- 验证：零行为代码，聚焦口径——仅 `evidence_index_format` 套件（结果见任务记录）；全量门未跑。
- 下一入口：写码窗「CULL 承载消费刀＋背景层屏域扩张＋旗式公式勘正」（三件同窗小刀，开写前先落验收向量）；取证窗候选＝E-0304 未决⑮⑯。

## 第 71 轮（2026-11-30，菜单写码窗 M4——CULL 承载消费刀＋三层背景层屏域扩张＋组记录旗式勘正；E-0303 第 70 轮契约／E-0233 第 70 轮消费注记消费；纯消费零新 job）

- **任务**：落第 70 节交付的三件小刀。证据 ID＝E-0303（第 70 轮「CULL 承载契约」、增补事实 F、勘正候选）、E-0233（第 70 轮增补节事实⑤与消费注记）。开工核对：Game.dll 哈希＝基准（第 70 节探针逐跑断言）；证据契约与验收输入／预期先于任何 `crates/` 改动写入任务记录。零 REA job、零 War3.exe 启动／attach、零视觉判读。任务记录 `.zcode/plans/menu-consume-devstate-20261130.md`。
- **开工复核勘误（第 70 节证据，提交 `3c0748c8`）**：第 70 节探针的透视构造实参取 aspect＝600/800（E-0295 事实⑥旧注），而 E-0295 增补注记五已定谳 800/600、产品 `bg_camera_mvp_e0295` 也按此接线。受影响的只有「在屏」口径数值（在屏顶点数、NDC 有向面积 ±0.269419→±0.284534）；绕序结论不变（符号与 aspect 无关，探针 v1.1 两值同号断言在案）。探针 v1.1／摘要重生成 144/144（双跑同 sha256 `c9975690…f73a`），E-0303 增补节就地改正＋勘误注记。
- **落码 `3687539f`**：
  - `render/model3d.rs`：菜单路径基态 `cull_back=true`（有效态＝基态∧¬组记录旗：非 TwoSided 件剔除背面、TwoSided 件关）；管线保持 `front_face: FrontFace::Ccw`＋`cull_mode: Face::Back`——**枚举钉值**：契约第 3 条两条三角形（透视相机路 `dot(g,eye−v0)＞0`／正交路 `g_z＞0`，引擎真实字节执行读数）在产品管线（WARP）上「引擎正面者开剔除后存活、交换绕序者被剔除」，`FrontFace::Ccw` 即引擎口径，不改枚举；`MenuMaterial::from_layer` 深度写关闭位由 shading bit31 勘正为 shading 位 7（0x80）；过时注记三处同步。对局实体管线不变。
  - `menuflow/window.rs`：`MODEL_BG_SCREENS=[0,2]` 退役，改 `model_bg_layers_visible(current)`＝有当前屏即画（三层同门）；`-loadfile` 隐藏与退场族逐屏显隐不建模（仍阻塞）。
- **验收**：新套件 `menu_cull_e0303` 5 测（有效态表／旗式 99 例／WARP 透视路与正交路验收向量／语料接线：`MainMenu3D_exp` 18 件剔除态＝TwoSided 件 gs8／9／15 关、其余开）**先红 0/5 → 后绿 5/5**；旧锚按契约改写三条（`menu_band_order_e0274`、`render_frame3d`、`menu_bg_material_table_e0303`）；库内单测 `model_bg_layers_visible_on_every_glue_screen` 1/1。
- **验证 (a) 聚焦口径，全量未跑**：`cargo test --workspace --test …` 13 套件 **110 passed／0 failed**（`menu_cull_e0303` 5／`menu_band_order_e0274` 11／`render_frame3d` 9／`menu_bg_material_table_e0303` 3／`menu_shading_e0304` 9／`menu_queue_bands_e0303` 5／`menu_layer_alpha_e0303` 4／`menu_layer_flipbook_e0303` 9／`menu_texanim_e0303` 6／`anima_billboard_e0302` 8／`anima_seqclock_e0302` 14／`render_device_e0106` 17／`game_client_menu` 10）；`cargo check --workspace --all-targets` EXIT=0（触及文件零警告）；rustfmt 触及文件 `--check` 全过。
- **验证 (b) 首帧同口径读数**（第 54 节配方，`readout54.py` 未改；本机 Intel Arc 130T／Vulkan，窗口 800×600；修前＝HEAD `3c0748c8` 包 `c37e28a9…`、修后＝包 `dc0a8189…`，各 5 跑逐位相同——首帧 sha256 `603dcd77…205f09e`→`d32c4d8c…cc6f86`）：

| 读数 | 修前 | **本刀** | 台账在档参考 |
|---|---|---|---|
| 全帧均 RGB | (114.5,119.7,142.3) | **(114.4,119.6,142.2)** | (102.5,106.8,126.8) |
| 中行首格 RGB | (156.9,156.8,180.8) | **(156.9,156.8,180.8)** | (153,153,176) |
| 上带三格 luma | 166.0／170.4／139.4 | **165.9／169.7／139.0** | 135.3／173.4／140.9 |
| bright（luma601>140） | 61,963 | **61,963** | 238,508（面占比 42.4%） |

  逐像素差 11,878／480,000（2.475%），最大通道差 24，变暗 11,724／变亮 154，包围盒 x∈[159,517]、y∈[0,427]（3D 背景区），按钮列零变化。判读（只报数与方向）：与契约第 5 条「开 CULL 只改单面件背面三角形是否提交」相容；真后端与 WARP 的 `FrontFace` 口径一致（无整片翻面）；未做原版同相位对拍。
- **验证 (c) 选项页（屏 3）首帧**（离屏驱动：按本进程 PID＋类名定位窗、首次轮询到即移至 y=−30000〔矩形采样零在屏〕、同步投递鼠标消息点 OptionsButton→`MOUSE-CLICK-FIRED case=0x4`→`SCREEN-SWITCHED 2→3`，`--dump-frame` 逐屏首帧）：纯黑像素 **440,461／480,000（91.76%）→ 8,341／480,000（1.74%）**；非黑像素均 RGB (14.1,14.7,48.0)→(121.4,126.4,151.0)——第 67 节未决⑥的现象（选项页首帧纯黑）在产品侧消除。
- **出包**：`war3rs.ps1 package-milestone`——修前基线 run1 EXIT=1（对旧包失配，预期）→ run2 EXIT=0 `match`；本刀代码提交后 `crates/` 无在途改动出包，run1／run2 均 `REPRO result=match`（二进制与提交前工作包逐字节同）——包 `dist/menu-preview/menu_preview.exe` sha256 `dc0a81890dd99e15319a075002b6e7361d424772b91cec7da1d5713d94839c5e`，manifest `source-commit=3687539f595669622935524e918866691b37a535`。**用户尚未目测本包**（上一待目测包为第 69 轮 `42895e32…`；本包含第 69 轮修复）。
- 坑实录：①开工复核抓出自己上一节的 aspect 勘误（查库只读了事实⑥、没读同档增补注记与勘误候选，也没与产品现行接线对一下）；②离屏驱动两条——本机显示缩放 200%，DPI 不知情的驱动进程看到的客户域是 400×300、跨进程鼠标消息坐标被系统放大 2 倍（实投 (342,160)→产品读 (684,320)）；`PostMessage` 投递不被处理，须 `SendMessageTimeoutW`；③WARP 验收向量的样本像素别取屏心——契约三角形的斜边过视轴，屏心格压边（首跑红在样本点而非绕序）。
- **未决**：第 70 节未决 1–6 沿留（7「产品 `FrontFace` 枚举钉值」闭）；逐屏动态显隐（`FUN_6f2e2790` 进入时序）与 `-loadfile` 启动隐藏仍阻塞；对局实体路径的绕序与剔除面未取证（管线维持不剔除）；E-0166 未决⑦、E-0305 未决④ 沿留。
- 下一入口：用户目测本包（主菜单与选项页）；原版同相位、同宽高比机械对拍（他机／用户手动）；取证窗候选＝E-0304 未决⑮⑯。

## 第 72 轮（2026-11-30，菜单像素面取证窗 M5——提交站与帧子链序／「Background 帧 alpha 0.5」库内相抵裁定／帧路 z 域×合成站／进菜单瞬态／角层光照半边；E-0304 未决⑮⑯⑪处置；纯取证零码）

- **任务**：处置 E-0304 未决 v6 的 ⑮（背景模型提交站与三层帧子链序）、⑯（帧路 z 域与合成站叠加）、⑪（进菜单瞬态）＋角层光照半边；裁定 E-0303 事实③「读者面负结论」× E-0277 事实⑦（槽 11 钳制）的库内相抵；给下一把菜单写码刀铺契约。证据 ID＝E-0304（增补六：事实㉜–㊵、契约 v5、未决 v7）、E-0303（增补节：事实③ 读者面勘正候选）、E-0233（增补节：未决②与第 70 轮未决 4 闭、勘正候选）。任务记录 `.zcode/plans/menu-submit-ev-20261130.md`。
- 基点：开工 HEAD=`e397284c`（收班时 `f69f5c65`）；零 `crates/` 改动、零 REA job（共享桥冷，未动）、零 War3.exe 启动／attach、零视觉判读、零重打预览包。取证＝零桥 capstone 直读盘面 Game.dll（sha256 `e04d1716…09d0c3a`）＋`uc_emu32.py`（unicorn 2.1.4）执行真实字节；语料段复用 `probe_e0302_keyrange_corpus`；运行期只读解析在库 40 样本（不重采）。
- **证据定谳**（探针 `evidence/parsers/e0304_submit_ev_extract.py` v1、摘要 `evidence/summaries/e0304-submit-ev.txt` **132/132**，双跑同 sha256 `cdaa9409…fbcea`）：
  - **Q2 相抵裁定**：槽 11 `FUN_6f0a3680` 首参＝帧时间增量（秒；生产链 `FUN_6f05fc10`〔GetTickCount〕→消息 5→累加器 `0x6fbe3a3c`→`FUN_6f09be30`→帧数据[0]→槽 9→槽 11，静态 35 条钉＋执行四例）；`[帧+0x1a4]`／`[帧+0x1a8]`＝帧步长钳制使能／上限（Background 层 0.5 s；执行 40 例 0 不符）。钳后量只进内嵌子件链、模型附件回调的时间累计与零步长门；模型批零进入（`FUN_6f12f0a0` 等实参不随 dt 变，Draw 体内 21 直呼站无一在颜色写入集）。读者一直在 R45 原始结果里（`0x6f0a3692`／`0x6f0a369d` 均解析到 `FUN_6f0a3680`；R45 解析器只核 6 个手挑站点、结论行无条件 PASS）⇒ E-0303 事实③「零真读者」「E-0070 的读者属他类或经寄存器间接」不成立；**亮度结论不变**（Background 层无 alpha 0.5 链路、无 ×2 补偿），理由改写。事实③末条残余与未决 5 销案：`FUN_6f186590` 请求形＝(精灵, &请求 id 数组, (个数, 旗))，帧路名表为空 ⇒ 恒零匹配。
  - **Q1 提交站与子链序（⑮ 闭）**：三层帧＝CGlueMgr 子链头三个节点（CLayer 构造尾调 SetParent→AddChild 为唯一插入原语；键 0 升序尾插；首建在 CGlueMgr 构造期、此前子链为空；执行三例）；CGlueMgr 槽 11／12 体内零冲刷，模型批只在 CSpriteFrame 槽 12 的冲刷体里绘制。帧×站×雾态表（执行）：Background 槽 11 施加 MenuZFog→槽 12 冲刷（背景模型批）→槽 13 还原；TopLeft／TopRight／屏帧全程 DefaultZFog。与 40 样本相容（带条件：角层模型批窗口占「格式 2 样本」时间比 <12.7%）；可检验预期＝高频采样应出现「格式 2 ∧ 纯 DefaultZFog」且记录旗 ∈ {0x00,0x08,0x0c}。
  - **Q3 z 域（⑯ 闭）**：两站不叠加——帧站（`FUN_6f190000`）在合成站之后完整重装投影与基 A：x,y 与合成站同域，z 方向相反（帧站 NDC z=−z/500，模型 z 越大越近；合成站 z/500）；角层 z∈[497.896,498.621] 在帧站深度 0.0014–0.0021（近端），产品 `ortho_e0233(0,1,0,1,0,500)` 在 0.996–0.997（远端）⇒ 层内 z 遮挡序与引擎相反（消费侧勘正候选，只登记）。设备旗 `[ctx+0x388]` 位 0x40 置位时投影直传（运行期未直读）。
  - **Q4 进菜单瞬态（⑪ 闭）**：建帧体三段各以帧指针为空为门（执行对拍：指针非空 ⇒ 零建帧／零序列请求／零首绘，只走尾段显隐）；序列请求恒零匹配（帧路安装给装载终化的是现建空名表，序列 id 数组全空）；首绘＝序列初始化。⇒ 无 alpha／可见度过渡；序列请求与首绘每实例只发生一次（CGlueMgr 构造期）。进主菜单首帧相位（静态推论）＝角层 Death 尾帧保持态、背景 Stand 非零相位；产品首帧 dump（t=0）对应「首次建帧后第 0 ms」。
  - **Q5 角层光照半边（闭）**：角层四档 SEQS[0]=Death [0,667) 非循环、无 LITE、层层 Unshaded、层 alpha 全 1；旗值全集 {0x00,0x08,0x0c}（逐件表在档）；GL 材质写站全集＝glMaterialfv 恰 2（A&D／EMISSION）、glLightModelfv 恰 1（AMBIENT），镜面与双面光照零写站 ⇒ 灯项恒零；角层绘制时设备雾态 DefaultZFog（线性 20000–50000）下 f=(50000−z)/30000≈1.65→钳 1.0，无雾混合。规范条款（OpenGL 1.2.1）：⑩（雾因子求值粒度）＝§3.10 明示的实现自由，销案；③（灯色超 1）按 §2.13.2／式 2.1／§3.9 是「规范已定、驱动未验」，不登记为实现自由（与任务书口径不同，按条文如实登记）。
- **判读（只报事实与相容性，不归因）**：第 67 节残差候选三项的处置现状——「Color 偏好三通道施加链」第 70 节销案；「雾求值粒度」本轮销案（规范明示的实现自由）；「对拍相位」沿留（本轮给出首帧相位的静态推论作输入）。产品首帧 dump（各实例钟 t=0）与原版常规进主菜单那一帧不同相位，登记为对拍口径候选，未做像素判读。
- **交付分支**：可落码＝契约 v5 第 2 条（序与雾作用域）与第 4 条（角层旗值表）的验收向量；交写码窗定夺的消费侧勘正候选＝第 3 条（角层正交 z 域，候选形 `ortho_e0233(0,1,0,1,500,−500)`）、第 5 条（首帧相位两路对拍口径）、产品过时注记（`glue/spritelayers.rs` 的 alpha／`(个数,旗)` 注记，`menuflow/window.rs` 与 `render/model3d.rs` 的合成站 z 域注记）。仍阻塞＝逐屏动态显隐（`FUN_6f2e2790` 进入时序）与 `-loadfile` 启动隐藏（含隐藏期间序列钟是否推进）、角层层内 z 序的像素后果、灯色超 1 的本机驱动行为。
- 坑实录：①手抄地址与操作数不可靠——探针 pins 一律按函数入口线性反汇编机械核对（504 一致、5 处勘正）；②桩的栈实参数错会破坏调用方寄存器（槽 12／13 无栈实参、槽 11 三实参等逐一核）；③分词替身在串尾须清缓冲，否则真实 `FUN_6f1a16d0` 死循环；④把「第二调用站」当成「重建入口」写进草稿——落笔前回读在库伪码发现建帧体三段以指针为空为门（E-0233 事实②早已记「按需三段…幂等建」），补执行对拍与指针写站扫描后改述；⑤`entry_by_cc`（int3 回扫入口）对函数内 int3 对齐填充会误锚——站点归属以「自真实入口线性解码」为准。
- 未决（现行）：E-0304 未决 v7＝闭 ⑮⑯⑪＋角层光照半边、销案 ⑩；沿留 ③⑭；新增 ⑰ 角层层内 z 遮挡序勘正的像素后果、⑱ 首帧相位运行期验证、⑲ 设备旗 `[ctx+0x388]` 运行期值、⑳ `[精灵+0x28]` 旗标；运行期读点配方 R1／R2／R3 只登记不执行。第 70 节未决 4（⑮⑯）与 5（视图取恒等前提）闭。
- 登记：`docs/evidence/e0304.md` 增补六、`e0303.md` 增补节、`e0233.md` 增补节（原文均不删，勘正候选表）；`docs/EVIDENCE.md` 三行增补列 token；`docs/TRACKS.md` TR-RENDER 待取证①与前沿①、TR-GLUE 待取证③各一句；本节；任务记录。
- 验证：零行为代码，聚焦口径——仅 `evidence_index_format` 套件（结果见任务记录）；全量门未跑。
- 下一入口：M6 写码窗——序与雾作用域验收向量落地、角层正交 z 域与首帧相位两路对拍口径定夺、产品过时注记同步（开写前先落验收向量）；取证／他机＝R1–R3 运行期读点（须用户另行批准）。

> 合并注记（2026-11-30）：上方第 72 轮（取证窗 M5）出自 `ff086602`（21:00，已推送）；下方第 72 轮（复验窗 M5）与第 73 轮（写码窗 M6）出自 `a8cd68c2`／`dd315676`／`d6eb8410`（21:07–22:02，合并时未推送）——两处同日自 `e397284c` 平行开工、互不可见，同取「第 72 轮」与窗口号 M5。本合并按登记先后并档、原文不改号：两节同号并存，引「第 72 节」时以副标题（取证窗／复验窗）区分；窗口号 M6 亦两指——第 73 轮＝Logo 落屏消费刀（已落码），上方「下一入口：M6 写码窗」＝契约 v5 第 2–5 条消费窗（序与雾作用域验收向量、角层旗值表、角层正交 z 域、首帧相位两路对拍口径），后者仍开放。并读两条：①第 67 节残差候选③（雾求值粒度）——复验窗记「本窗无法区分」，取证窗已按 OpenGL 1.2.1 §3.10 判为规范明示的实现自由并销案（E-0304 未决⑩）；②E-0304 未决清单以 `e0304.md` 增补六「未决 v7」为现行，复验窗对 ⑭ 的改述（`e0304.md` 文末「第 72 轮对照口径注记」）并入 ⑭。

## 第 72 轮（2026-11-30，菜单像素面复验窗 M5——最新 HEAD 全量门禁补录＋对照口径勘正（参考帧中央 4:3 裁剪＋稳态帧）＋相位扫描；只验证/量化/记账：零码）

- **任务**：用户令「结合最新的代码继续」。开工核：第 69 轮在途改动已由用户提交 `d85ceec7`（提交说明「更新菜单」）；其后第 70／71 轮（`2dde5eec`／`3687539f`）等九笔已推送，HEAD=origin/main=`e397284c`，工作树干净。第 71 节为「聚焦口径，全量未跑」⇒ 最终树缺全量门禁记录；本机 `dist` 仍是第 69 轮包。零 `crates/` 触碰、零 REA job、零 War3.exe 启动／attach、零视觉判读（只做确定性数值统计）。任务记录 `.zcode/plans/menu-basis72-20261130.md`。
- **全量门禁（最终 HEAD `e397284c`）**：`./war3rs.ps1 test` **EXIT=0，311 块 3152 passed／0 failed／0 ignored**（本机工具链 cargo／rustc 1.99.1；日志 `.local/menu-r72-20261130/gate-test-72a.log`）。出包：`package-milestone` run1 EXIT=1（对盘面旧包 `42895e32…` 失配，预期）→ run2 EXIT=0 REPRO match；本机包 `d034cbdffe628e5669b48b08ea24a15463cdf227a60d0c5abcb53684687f6a5d`（manifest `source-commit=e397284c…`；工具链与第 71 节出包所用 1.100.0 不同，二进制哈希不可跨机比）。
- **跨机一致性**：本机（RTX 3060／Vulkan）首帧读数——全帧均 (114.3,119.4,142.1)、bright 51.6%、上带 165.8/169.7/139.0、中行首格 (156.8,156.8,180.8)，对第 71 节（Intel Arc 130T）(114.4,119.6,142.2)／61,963／165.9/169.7/139.0／(156.9,156.8,180.8)：差 ≤0.2。
- **对照口径勘正（第 67 节残差候选④，数值确认）**：参考图 `reference-user.png`（实为 JPEG，1999×1125，16:9；sha256 `c531aef5…536cbac`；解码 `.bgr` sha256 `703d651a…f61beb`）的在档读数是整幅口径；引擎透视竖直视场角固定（fov 1.04656）、aspect＝宽/高（E-0295 增补注记五、E-0303 CULL 承载契约第 3 条）⇒ 4:3 的产品帧在内容上对应参考的**中央 1500×1125 裁剪**。整幅读数逐位复现；裁剪读数与产品并排：

| 读数 | 参考整幅 16:9（台账在档） | **参考中央 4:3 裁剪** | 产品首帧 dt=0 | 产品稳态 t=3 s |
|---|---|---|---|---|
| 全帧均 RGB | (102.5,106.8,126.8) | **(111.0,116.4,138.8)** | (114.3,119.4,142.1) | (115.4,120.6,144.2) |
| bright 面占比 | 42.4% | **46.4%** | 51.6% | 52.0% |
| 上带三格 luma | 135.3/173.4/140.9 | **146.5/176.0/163.6** | 165.8/169.7/139.0 | 164.5/169.8/139.0 |
| 中行首格 RGB | (152.9,153.1,176.2) | **(163.7,164.4,196.2)** | (156.8,156.8,180.8) | (163.3,163.3,188.8) |

  ⇒ 第 67 节以降沿用的「全帧反超约 8–12%」按同内容口径为 **1.03×（首帧）／1.04×（稳态）**；bright 面占比差 1.22×→**1.11×／1.12×**；中行首格由「偏亮 1.03×」改为 0.96×（首帧）／基本重合（稳态）。**此前各节读数表的「参考」列是整幅 16:9 口径，与 4:3 产品帧不同内容，不可直接并列**；今后对参考一律取中央裁剪。
- **首帧瞬态（新事实）**：首帧 dt=0 相对参考的最左列偏差 −32.9，`--time-offset` ≥1 s 各帧为 −11.6——首帧带着角层入场 Death 序列的压暗（第 55 节在档：约 0.67 s 播完）。参考图是稳态截图 ⇒ 对参考应取稳态帧（t≥1 s）；各节「首帧读数」只适合作回归锚。
- **相位扫描（候选①）**：`--time-offset` 0／1／2／3／4／6／8／10／12／14／16／18／20／22／24／26／28／30／32 s 共 19 帧（每跑按本进程 PID 定位窗口、首次轮询到即移至 y=−30000，矩形采样零在屏）：背景格（16×9 粗格取行 3–8×列 3–9 共 42 格）对参考裁剪的 MAD **7.85–8.11**、偏差 −0.15…−0.92，全程近平；稳态帧分区指标（天空带 y0–133 x150–450：MAD 8.0–11.5；物体带 y200–400 x50–450：18.5–18.7；下部带 y400–600 x50–450：10.0–10.4；最左列 x0–50：24.4–24.6）t≥1 s 全平。产品自身各相位帧对 t=0 的差：背景框 x50–450 y133–600 内 luma MAD 仅 1.2–1.5。⇒ 在粗格与区域粒度上残差**不随相位变化**，候选①不解释现有残差（更细粒度的对齐差未判）。t=3 s 帧三跑同 sha256 `841cca6fbbedf5b6…`。
- **稳态残差定位**（t=3 s 帧对参考裁剪按面积均值降到 800×600；列 50–450 的 25 px 行带偏差、行 133–600 的 25 px 列带偏差）：y≥400 各行带 ±2；物体带 y∈[125,150) −10、[150,175) −6；天空带 y∈[25,50) +8、[50,75) +8、[75,100) +17；最左 x<75 为 −9／−10／−6；左上角（产品 +19…+63）＝参考有 Logo 而产品 Logo 落屏未落码（README 沿留项）；右侧 UI 带不可比（16:9 下 UI 随分辨率拉伸：参考暗带自 68.8% 宽度处起、产品按钮列自 66.1% 起）。逐像素级裁剪宽度扫描（1300–1720）被块平均模糊效应干扰，不采信。
- **判读（只报数与方向）**：候选④＝数值确认的主因；候选①在粗粒度上不是主因；候选③（雾因子粒度）本窗无法区分。地面／水面／雾链在格级已对上，剩余可见差＝Logo 未落、天空带偏亮、物体带剪影偏暗。
- **未决**：①天空带 +8…+17 与物体带 −10…−6 的来源（下一步＝产品侧逐部件消融定位到 geoset，再取证该件材质／混合／着色）；②Logo 落屏消费刀（E-0297 增补注记六契约在档，待写码窗）；③参考 16:9 下 UI 拉伸规则未取证（本轮只记「不可比」）；④E-0305 未决④、E-0166 未决⑦、第 70 节未决沿留。
- **登记**：本节；任务记录；`docs/evidence/e0304.md` 文末「第 72 轮对照口径注记」（未决⑭ 处置）；`docs/TRACKS.md` 菜单台账指针行（补第 70–72 轮）；`README.md`（CULL 已开勘正＋第 70–72 轮一句）。
- 下一入口：写码窗「Logo 落屏消费刀」（契约在档）；取证窗候选＝天空带／物体带差的逐部件归因；原版同宽高比同相位实拍仍归他机／用户手动。

## 第 73 轮（2026-11-30，菜单写码窗 M6——Logo 落屏消费刀；E-0297 增补注记六「Logo 落屏落码契约」消费；纯消费零新 job）

- **任务**：主菜单 Logo 自早期版本起不绘制（`LOGO-EMIT-SKIP reason=band-basis-writer-pending`，理由已被第 60 节勘误作废）。证据 ID＝E-0297（增补注记六事实㉓–㉙、契约 1–12）；资产身份复用 E-0166①／E-0233①（`MainMenuLogo_V1→WarCraftIIILogo_exp.mdl→.mdx`）。证据契约（A–F）与验收（T1–T6）先于任何 `crates/` 改动写入任务记录 `.zcode/plans/menu-logo-consume-20261130.md`；T5 先红。零 REA job、零 War3.exe 启动／attach、零视觉判读。
- **文件域事实**（产品解析器直读两档 Logo MDX，几何逐位相同）：MODL 界 W=0.22355／H=0.1115（＝契约 2）；单 geoset 4 顶点、UV 四角（v=0 在模型上沿）；层 alpha 轨 Birth 段 0→1 淡入、Stand 段恒 1、Death 段淡出；`filter_mode=2`（混合）⇒ 稳态全可见、静态 Stand 发射与稳态参考一致。
- **落码**：`fdf/layout.rs::factor_or_content`（槽6/7 覆写：scale×因子为 0／NaN ⇒ 内容界）；`render/frameui.rs`（`LayoutSolver::size_fallback`＋`layout_px_rect_with_content`，仅指定帧顶替、其余帧逐位不变）；`menuflow/runtime.rs`（`LogoSprite.bounds`；发射＝原点取本帧布局矩形左下角，模型点 p → 像素 (c1+p.x·s, 距顶 H_px−(c0+p.y·s))；uv=[0,0,1,1]；结构化行 `LOGO-EMIT screen=2 frame-rect=[…] dst=[…]`）；`menuflow/assemble.rs`（填 bounds）。
- **验收**：新套件 `menu_logo_e0297` 4/4（回退条件；主菜单验收向量＝矩形 {0.5285, 0.13, 0.64→0.6, 0.35355}＋四顶点像素 (17.91, 18.20ᵗ) (17.91, 129.70ᵗ) (241.46, 18.20ᵗ) (241.46, 129.70ᵗ)；战役屏 TOPRIGHT 第二样本；语料 MODL 界／顶点／UV／alpha 轨）；`game_client_menu` 新增 T5（`dst=[18,18,241,130]`）＋旧锚 `menu_logo_sprite_assembly_chain` 按契约改写；聚焦回归 36 套件 221/0；`cargo check --workspace --all-targets` EXIT=0；全量 `./war3rs.ps1 test` **EXIT=0，312 块 3157 passed／0 failed／0 ignored**（`gate-test-73a.log`）。
- **窗口路径（T6）**：稳态帧（`--time-offset 3000`，离屏，两跑同哈希 `29301e02…`）结构化行 `frame-rect=[130,-40,354,72] dst=[18,18,241,130]`；相对改前稳态帧变化像素 16,706、全部在 x[31,221] y[20,127]（契约贴图覆盖框 x[29,227] y[20,129] 相容）、带外 0；背景格 MAD 7.86 不变。对参考裁剪：Logo 框均值亮度 136.8（参考）／160.7（改前）／131.4（改后）；全帧均 RGB (115.4,120.6,144.2)→(113.9,119.2,141.7)（参考 (111.0,116.4,138.8)：1.04×→1.02×）；bright 面占比 52.0%→50.1%（参考 46.4%）。框内结构与参考不对齐（6×8 格 MAD 29.5）——参考 16:9 下 UI 随分辨率拉伸（E-0297 未决 5），不可直接比。
- **出包**：`package-milestone` run1 EXIT=1（对上一包失配，预期）→ run2 EXIT=0 REPRO match；本机包 `90861deac75f5a1a6160a4c2039dee06908b8a46d6b49d06961282db9bcfffec`（manifest `source-commit=a8cd68c2…`＋本刀）；代码提交 `dd315676` 后重出包 run1 EXIT=1（重链元数据，预期）→ run2 EXIT=0 `match`——终包 `4490060d843b59bea5d71db3f73196f37cf658c6aad5fa349609f6d88c614195`（manifest `source-commit=dd315676…`；稳态帧逐位同 `29301e02…`）。**用户尚未目测本包。**
- **未决**：Birth 淡入（0–500 ms）未建模（序列时间面）；战役屏 Logo 发射与 Title 屏徽标未接（未决 7）；`-loadfile` 隐藏未建模；参考 16:9 UI 拉伸规则（未决 5）；消费侧勘正候选第 3–5 条沿留；第 72 节天空带／物体带差沿留；E-0305 未决④、E-0166 未决⑦、第 70 节未决沿留。
- 下一入口：用户目测本包（主菜单左上角 Logo）；取证窗候选＝天空带／物体带差的逐部件归因、参考 16:9 UI 拉伸规则。

## 第 74 轮（2026-11-30，菜单像素面取证窗 M7——角层面板缺口：胶合词表／三层序列核／主菜单进场请求；E-0306 登记；与 E-0304 增补六 相抵待裁；纯取证零行为码）

- **任务**：用户目测第 73 轮包报「按钮的背景色不连贯，然后还有一些黑框也不对」，随后给出原版主菜单截图（2559×1440）。零 REA job、零 War3.exe 启动／attach、零视觉判读（截图只做确定性分类统计）、零 `crates/` 行为码（仅新增语料测试）。任务记录 `.zcode/plans/menu-corner-layers-ev-20261130.md`。
- **定位（分类图）**：原版右侧是一整块灰金属面板（挂链、按钮列框、右下「退出」框、右缘竖条）＋左缘竖条＋左右下角饰；产品只剩角饰、一条落在 78–80% 宽度的竖条、一块错位灰板，按钮之间露出亮背景——即「背景不连贯」＝面板缺失、「黑框」＝没有金属框包着的按钮面与错位框件。第 68／69／71 轮历史帧同区逐格相同 ⇒ 自第 55 轮（E-0302 时钟契约落码）起即如此。
- **文件域**：主菜单 FDF 无面板帧；面板 artwork＝`TopLeft/TopRightPanel-Expansion.mdx`（62 条按屏命名序列）。按区间内采样：`Death`（SEQS[0]）下 TopRight 仅 11 件，`MainMenu Birth/Stand/Death` 下才多出 G[02]–G[06]、G[08]（按钮列面板）。坐标域＝UI 0.8×0.6（产品角层正交用 [0,1]² ⇒ 缩小错位）。
- **引擎写方（零桥 capstone，探针 74/74 双跑同哈希 `65954b32…`）**：胶合词表 `[0x6fbe5d84]`（`FUN_6f335320`：birth=0…**mainmenu=6**…maincancelpanel=0x19）与单位路表 `[0x6fbe5d8c]`（Stand=0／Birth=1／Death=2）并存；取用体 `FUN_6f33e5e0`；安装壳 `FUN_6f33df20`（词表空缺⇒回退胶合表）；请求体 `FUN_6f186590`（90 直调站）；装载器对三层各请求 `{2}`＝stand；三层核 `FUN_6f2e9660(层, 个数, 旗, 接续, &ids, 附加)`（层 4＝TopLeft＋TopRight；90 直调站）；**主菜单进场** CMainMenu 虚方法 `0x6f2d7c70`→`FUN_6f2e3a50`：核(4, 2, 旗 0, 接续, {mainmenu, birth}, 0x18) 再核(4, 2, 旗 1, 0, {mainmenu, stand}, 0)；各屏同构族 33 站同形。
- **与远端的相抵**：E-0304 增补六 事实㊴ 把请求 id `{2}` 按单位表读成 Death 并判「恒零匹配⇒恒 SEQS[0]」，契约 v5 第 3 条写角层域 [0,1]——两条都与上述指令和用户截图不符，登记为相抵待裁／勘误候选（他档原文不改）。E-0233 消费注记四、E-0302「恒 SEQS[0]」范围同列勘正候选。
- **未决**：①三层装载的词表实参（帧路现建表 vs 胶合回退——决定请求是否命中；闭法＝他机 unicorn 执行或运行期只读读序列字）；②请求体语义（多匹配、旗 1、接续与回调）；③`FUN_6f33df20` 宿主；④`0x6f2d7c70` 虚表槽号；⑤其余屏脚本。
- **仓库态**：合并提交 `a4c05fab`（远端四笔＋本地三笔）在本地；fetch 后 origin/main 仍为 `44e1cd38`（本地领先 4 笔）——用户称已推送，实未到远端，已报。
- 下一入口：取证续窗闭未决①②（他机 unicorn）或用户批准的一次运行期只读读数 → 写码窗「角层按屏选序列＋正交域 UI 0.8×0.6」。
## 第 75 轮（2026-12-01，菜单像素面取证窗 M8——E-0306 未决①②定谳＋③④闭＋⑤铺底：装载回调指针覆写序／壳换表／请求体与队列语义／接续回调门／CMainMenu 槽 30／全 90 核站表；纯取证零行为码）

- **任务与判定**：闭 E-0306 未决①（三层装载的词表来源）②（请求体语义），把与 E-0304 增补六的四处相抵裁定回写，定稿「角层按屏选序列＋正交域 UI 0.8×0.6」写码窗契约。红线全守：相抵未裁前不作前提；负结论双通道；运行期读数只写配方；零 crates/ 行为码、零 War3.exe 启动、零 REA job（桥冷：驱动未运行、队列 18）。
- **方法与执行台升级**：零桥 capstone（int3×4 边界线性解码＋E8/E9/dword 扫描＋直接调用闭包，深度≤7/9）＋unicorn 执行台升级为 **Game.dll＋Storm.dll 双真本体**——Storm.dll 按首选基址映射，内存系统按 War3.exe 启动器调用形（`Storm#399(2,0,回调,this)`→真实静态初始化体 0x1502c820）建立，引擎分配器 #401/#403/#405 与名表原语 #590/#504/#507/#509 全走 Storm 真体；手写件仅 CRT 串/内存/qsort（真实比较器）、嵌套调用隔离栈、外围记录桩（摘要头列明）。
- **定谳**：①**词表＝胶合词表**——装载回调指针 `[0x6fb662ec]` 运行期被覆写：引擎初始化体 FUN_6f0280e0 内 `0x6f02840e` 装缺省→`0x6f028413/418` 覆写为壳 FUN_6f33df20（唯一写方 FUN_6f09c6e0；覆写站到三层装载 `0x6f02843d` 为直线代码；覆写前 42 个被调体闭包不含胶合单例）→槽 58 现建空表⇒壳按「表空」回退胶合表（执行 E1/E2/D6）。M5「恒零匹配」所读是文件镜像初值，前提被否定。②**旗 0＝替换当前／旗 1＝入队**；候选＝id 集⊆请求集；返回选中序列时长；环记录 +4＝请求首 id、命中列表为媒体序列号；Birth→Stand 队列接续在真实体上成立（F2–F5）。③宿主＝引擎初始化体（「虚表槽」提法作废，0x6f028413 是 `mov ecx` 立即数）。④CMainMenu 虚表（0x6f983c90，RTTI `.?AVCMainMenu@@`）槽 30。⑤全 90 核站逐屏表入摘要（RealmSelection＝层 1、MainCancelPanel＝层 2、有 3-id 站——事实⑪「皆层 4 个数 2」范围收窄到 0x6f2e3300 窗）。
- **Storm 侧前提**：名表扩容在 Storm#405 成功时立即返回、不修复自引用表头 ⇒ 表可用性以「重分配不搬块」为前提；Storm 重分配的原地增长由 `[Internal] Realloc Shuffle` 关闭（缺省 0）——执行台按真实初始化建堆：26 词登记唯一一次扩容原地同址、26/26 词全解；对照置 Shuffle＝1 则两轮增长全失败、26/26 查不到。Storm#590/#509 大小写不敏感（32 词两形同哈希；`_strnicmp`）。
- **相抵裁定回写**：E-0304 事实㊴「恒零匹配⇒恒 SEQS[0]」与契约 v5 第 5 条「Death 尾帧保持」裁定不成立（改述＝角层 Birth→Stand 接续后钳尾保持）；契约 v5 第 3 条定谳为 UI 0.8×0.6（z 向不变）。E-0233／E-0302 勘误候选落定；E-0297「两站皆装默认／xrefs 三站」勘正（四站、第二站覆写为壳）。各档原文不删、文末注记。
- **产物**：探针 `evidence/parsers/probe_e0306b_layer_wordtable_emu.py`（sha256 `6c27226dc4a9abd783f8be8e7a15dc8a62e2e17a302c726130b5f9c63d0e2a03`）→摘要 `evidence/summaries/e0306b-wordtable-emu.txt`（sha256 `a1b5f7e4a76405b662b644330af0322684c615d8a9ee97ff973462252f6eee1a`，**79/79**，双跑同哈希）；`docs/evidence/e0306.md` 增补节（事实⑫–⑱、未决处置、消费契约定稿＝M9 入口）；`e0304.md`／`e0233.md`／`e0302.md`／`e0297.md` 文末裁定/落定/勘误注记；`docs/EVIDENCE.md` 四行 token；`docs/TRACKS.md` 台账行与 TR-RENDER 前沿①；本节；任务记录。
- **验证**：零行为代码不跑全量；探针双跑同哈希；`cargo test --workspace --test evidence_index_format` 结果见任务记录（索引行改动后须绿）。
- **下一入口**：M9 写码窗——角层按屏序列（进场 Birth→Stand 接续、换屏请求）＋角层正交域改述＋三处过时注记定夺；验收输入＝E-0306 增补节事实⑭表与摘要 D/F/G 节读数。E-0306 未决⑤余屏编排归后续取证/写码窗。

## 第 76 轮（2026-12-01，菜单写码窗 M9——屏 2 角层按屏序列消费刀：装载 `{2}`＋进场 `{6,0}`→`{6,2}` Birth→Stand 接续＋角层正交域改 UI 0.8×0.6＋三处过时注记定夺；E-0306 增补节「消费契约（定稿）」1–7 消费；纯消费零新 job；用户报「按钮背景色不连贯＋黑框」的修复刀）

- **任务与开工核**：HEAD＝origin/main＝`ebc6d457`；Game.dll sha256 `e04d1716…b09d0c3a` 实测相符；本窗独占写码（主目录直跑正式数）；零 REA job（桥未动）、零 War3.exe 启动（`menu_preview` 自产程序可运行）。任务记录 `.zcode/plans/menu-corner-seq-consume-20261201.md`（契约 C1–C9／验收 T1–T8 先于 `crates/` 改动落笔）。
- **落码**：`glue/seqreq.rs`（新：事实③ 26 词表、D4 分词 id 集、子集匹配、旗 0 替换/旗 1 入队、环记录 `+4`＝请求首 id／命中＝媒体序列号、队头播完推进）；`menuflow/cornerseq.rs`（新：装载 `{2}` 旗 0→屏 2 进场两连发→接续；只接屏 2）；`menuflow/window.rs`（`Model3dState::switch_sequence`＋`corner_seq` 带＋角层正交 `ndc_z_unit_range(ortho_e0233(0,0.8,0,0.6,500,−500))`）；`render/model3d.rs`（`set_active_sequence`／`active_sequence`＋三处注记改述）；`render/geoset_anim.rs`（「恒 SEQS[0]」范围收窄限背景）；`glue/spritelayers.rs`（alpha→帧步长钳制/「Color 偏好 RGB 读」作废/「精灵态位」→（个数,旗））；`menuflow/{assemble,runtime}.rs`（`seq_id_sets`）。契约 6 的可见集切换由现行 `geoset_anim` 区间内采样核承载（`render/anima*` 零触碰，不重复造核）。
- **候选规则勘定（与 `e0306.md` 事实⑭ 叙述相抵，以打印读数为准）**：纯子集读法下请求 `{6,0}` 应双命中（裸 `Birth`[0] 亦为子集），而 F2 环记录实测只含 `[MainMenu Birth]`（`q[0].ids == [MainMenu Birth]`）⇒ 落码改「子集且取**最大基数**」，F2/F3 四条打印读数全复现（`{6,0}`→4/`{6,2}`→5/`{2}`→3/`{2,4}`→1；1.000/1.000/0.166/0.334 s）。事实⑭「`{stand,alternate}` 双命中」的叙述与之互斥、登记待勘；等价读法「请求集 ⊆ 自身 id 集＋最小基数」在本语料不可区分，不预设。
- **验收**：新套件 `menu_corner_seq_e0306` **7/7**（T1 词表 26 词／T2 D4 分词＋大小写／T3 匹配矩阵含 Ambiguous 并列例／T4 队列替换入队与推进／T5+T8 装载-进场-接续-屏沿重进／T6 语料 GEOA 可见集＝TopRight 17 件含 G[02]–G[06]/G[08]、TopLeft 7 件、裸 Stand 11 件／T7 正交矩阵：x 0.785→98.125%、0.800→100%、z 497.9/498.0/498.6→深度 0.0021/0.0020/0.0014）；同域回归 12 套件全绿（`menu_corner_layers_e0306` 3、`game_client_menu` 11、`game_client_menu_mouse` 9、`menu_logo_e0297` 4、`geoset_anim_e0235` 6、`anima_seqclock_e0302` 14、`anima_sampler_e0302` 14、`menu_shading_e0304` 9、`menu_layer_alpha_e0303` 4、`menu_cull_e0303` 5、`menu_queue_bands_e0303` 5、`menu_band_order_e0274` 11）。
- **窗口路径读数**（本机 `menu_preview`，离屏 800×600）：`SEQ-REQUEST layer=… stage=load ids=[2] flag=0 head=3`（两层）→`stage=mm-entry ids=[6,0] flag=0 head=4 / ids=[6,2] flag=1 depth=2`（两层）→`SEQ-CONTINUE layer=… from=4 to=5 depth=1`（两层）；`CORNER-ORTHO … domain=[0,0.8]x[0,0.6]`。像素面（改前＝第 71 轮包 `dc0a8189…`，改后＝本刀包稳态帧）：(a) 可见集 17／7 件＝语料级机械核；(b) 右缘竖条落 98.0–100% 屏宽（x≥782 列均 RGB 24–48、chroma ≤3.4；改前同列 (139,148,168)＝背景透出）；(c) 四条按钮间隙 luma 29.4/85.4/89.9/102.9→**92.7/93.6/98.1/111.0**（极差 73.5→18.3＝面板连续，四隙 chroma 全 ≤24 无一格判 L），按钮本体 y 带逐位同（btn5 14.7→12.4 属下角饰重排）；全帧均 RGB (114.8,120.0,143.0)→(111.0,115.1,137.1)、bright 109,198→114,195；差分 >8＝128,521 px（26.78%），按 100 px 带 [21393,13779,13045,13420,9826,17940,16763,22355]——**差分不集中右侧**，因正交域改述会整体重排全部角层件（左缘条／左右下角饰），非仅面板出现。
- **验证读数**：`cargo check --workspace --all-targets` EXIT=0；全量门（本机主目录，等价落盘 `cargo test --workspace`）**EXIT=0，316 块 3203 passed／0 failed／0 ignored**（`gate-cargo.log`；`./war3rs.ps1 test` 同轮两跑输出全绿无 FAILED，脚本经 `Start-Process` 直写控制台故退出码与输出不可重定向捕获，正式数以同参落盘为准；基线 w44⑧ 317 块 3187/0/0 出自隔离树基点 `839fe885`，与本机 main 头不可直接逐块比）；`./war3rs.ps1 build` EXIT=0（Finished release 1m10s）；出包 `package-milestone` run1 EXIT=1（对盘面旧包 `1c59f4f5…` 失配，预期）→ run2 EXIT=0 `REPRO match`（改码期包 `ab61365f…`）；提交 `3cb870fa` 后重出包 run1 EXIT=1（`ab61365f…`→`21f51ab8…`，清单 `source-commit` 随提交变，预期）→ run2 EXIT=0 `REPRO previous=21f51ab8… current=21f51ab8… result=match`——终包 `21f51ab89b26646bccaaa589c84e27826f32e65c7b918ffb2884bc783a3c6501`（`source-commit=3cb870fad8ed…`）；出包用 `CARGO_NET_OFFLINE=true`（`cargo fetch` 会拉非本目标链的 `windows_x86_64_gnullvm 0.53.1` 且代理对 rsproxy 返 504），两次同参同哈希。
- **未接**：接续回调触发面（`[glue+0x184]` 预挂宿主＝屏机制侧未证）；其余屏屏词请求（事实⑱ 90 站铺底）；离开屏 2 的退场请求（无退场站证据）。**未决**：候选基数规则定谳（需 `FUN_6f182ce0`/`FUN_6f1828e0` 体级或打印全候选）；多命中权重抽取（`FUN_6f1a2f40`）未逐；队列深 1→0 后序列字终态（F5 只证 2→1）；参考图不在本机（中央 4:3 裁剪读数归他机／用户手动）。
- **登记**：`docs/evidence/e0306.md` 文末消费注记（含候选规则勘定与像素面读数）；`docs/EVIDENCE.md` E-0306 行开发/增补列；`docs/TRACKS.md` TR-RENDER 前沿①与待取证⑧各一句；本节；任务记录。
- **提交与推送**：`3cb870fa`（码＋测试＋登记 16 件；共享文档三份按 HEAD 字节构造增量 blob——`docs/EVIDENCE.md` 只含 E-0306 行、`docs/TRACKS.md` 只含第 37／140 行、`docs/evidence/e0306.md` 为文末追加，他窗 E-0250／TR-BATTLE 在途改动不入库、盘面保留）；推送 `ebc6d457..3cb870fa`。
- 下一入口：用户目测本包（主菜单右侧面板连续性、右缘竖条、按钮黑框）；写码窗候选＝其余屏按屏序列编排（事实⑱ 逐屏消费）与接续门屏机制侧；取证窗候选＝候选基数规则定谳、选序体权重抽取、退场站。

## 第 77 轮（2026-12-01，菜单取证窗——按钮列面板族「应画而未画」根因取证：帧 alpha 初值取 SEQS[0]＋同序列脏门不修复；E-0307 建号；纯取证零行为码）

- **任务与开工核**：HEAD＝`1f50fbc8`（M9 收班后）；任务来源＝M9 点交未决项（用户问「按钮背后是不是该有一块底板」）。工作树含他窗在途改动（`render/terrain_cliff_*` 四件＋派工档），一律不碰不入库；调试期一次性 `println` 补丁已回滚（`render/model3d.rs` 无残留）。零 REA job、零 War3.exe。
- **三通道取证**：①语料/门值（`menu_panel_alpha_e0307`，五组断言）；②离屏像素（WARP＋真实语料纹理，逐件计非清屏像素）；③现场像素（`menu_preview` M9 终包＋`WAR3_EXP_PART_TR` 钩子＋`drive_m9.py` 稳态帧，绘制集四对照）。
- **几何/纹理读数**：G[02] bind y∈[0.772,1.097]（屏外）→`Plane02` −0.594891→钳尾 y∈[0.177,0.502] x∈[0.557,0.957]→px x[557,800] y[98,423] z=498.367；四顶点按产品调色板公式复算全有限在屏内、全三角 CCW；面板族 `filter=2`／`tex=2`＝`…MetalPieces-Expansion.blp`（256² Argb4444，RGB 近黑、alpha mean 126.2；G[02] UV 窗 alpha 恒 187＝0.733 ⇒ 若画出背景 170 应压到 45／89）。
- **像素读数**：现场——`基线 vs 除面板全画` 面板域 **mean=0.14／max=5／越阈 0.0%**；`只画面板 vs 全不画` **同域 0.0%**；`只画右缘条` 9663 px；`整族六件` 仅 9 px。离屏——part#0=7200、#1=7800、#9–13=2990/1728/1791/3690/4446 px，**part#2–8 恒 0 片元**；part#1 与 part#2 管线 `(mode=2,LEQUAL,write=false,cull=true)` 逐位相同；part#2 顶点写回 `[0.55712,0.17742896,498.367]`。排除实验（纯红纹理／y 翻转／域放大／改骨骼索引）四项仍零片元。
- **根因**：构造期帧 alpha＝`frame_alpha(layer_alpha, byte_at(i,0,0))`——序列号硬编码 0（SEQS[0]＝`Death`）⇒ 面板族初值 0；逐帧脏门 `dirty = byte_at(i,active_seq,本帧) != byte_at(i,active_seq,上帧)` 同序列取样恒假 ⇒ 初值 0 永不写回；片元 `alpha=texel.a×frame_alpha`、`discard` 门 4/255 ⇒ 整件丢弃。语料分档：初值零 **46 件**、255 **5 件**〔0,20–23〕、无记录 **6 件**〔1,9–13〕；Stand 记录集 11 件含面板族；`visible(2,5,1000)=true`；帧 alpha `G[02]=0` vs `G[01]=1`。
- **影响面**：三条菜单 3D 层（背景 18／TopLeft 79／TopRight 57 件）同源——凡 `Death` 不可见的装饰件永不显形；`Death` 集内的右缘条与下角饰不受影响（＝现场「其余都对、只缺面板」）。
- **修复契约候选（交写码窗）**：初值取样域改当前序列＋当前帧（或首帧强制全量重写）／脏门比较对象改已上传值／`set_active_sequence` 触发全量重写／验收＝面板域出现压暗矩形（luma≈45 或 89 两档）且与「移除该件」差分 ≥80 灰阶（当前 5）。
- **登记**：`docs/evidence/e0307.md`（事实①–⑦＋未决 4）；`docs/EVIDENCE.md` E-0307 行；三份摘要 `e0307-panel-geom.txt`／`e0307-panel-alpha.txt`／`e0307-panel-pixels.txt`（双跑同哈希）；本节；任务记录 `.zcode/plans/menu-panel-alpha-20261201.md`。
- **验证**：`cargo check --workspace --all-targets` EXIT=0；全量门 `cargo test --workspace` **EXIT=0，319 块 3221 passed／0 failed／0 ignored**（落盘 `gate-cargo.log`）；`menu_panel_alpha_e0307` 1/1（`78c321fa…`）、`menu_panel_geom_e0307` 1/1（`87590203…`）、`evidence_index_format` 5/5 绿；临时 `zz_*` 探查测试全删。
- **提交与推送**：`663c48f3`（8 件）；`docs/EVIDENCE.md` 的 E-0307 行被**他窗并发提交** `27efff47` 夹带入库（内容逐字相同、格式锁 5/5 复核），故本窗不重复提交该文件；推送 `05208cbf..663c48f3`。
- 下一入口：写码窗落修复契约三条并按验收判据回拍；取证窗余项＝纹理 v 行序定谳、G[05]/G[06] 多骨组域对拍、G[09]/G[10] tail 表与像素矛盾。

## 第 78 轮（2026-12-01，菜单写码窗 M10——按钮列面板族帧 alpha 修复消费刀：已上传缓存＋脏门改比已上传值＋`set_active_sequence` 全量重写＋`switch_sequence` 当帧对齐；E-0307 事实⑦ 1–4 消费＋未决①机械定谳＋未决②像素抽查；纯消费零新 job）

- **任务与开工核**：HEAD＝origin/main＝`dfc5bccd`（工作树干净，`sentinel` clean）；`War3.exe`／`Game.dll` sha256 实测相符；本窗独占写码（主目录直跑正式数）；零 REA job、零 War3.exe 启动（`menu_preview` 自产程序可运行）、零视觉判读。任务记录 `.zcode/plans/menu-panel-alpha-fix-20261201.md`（契约 C1–C4／验收 T1–T3 先于改码落笔）。
- **落码**：`render/model3d.rs`（新增逐部件已上传帧 alpha 缓存 `uploaded_alpha: Vec<f32>`、公开只读审计访问器 `part_frame_alphas(&self) -> &[f32]` 及 `alpha_dirty: bool`〔菜单构造初值 `true`〕；抽取 `sync_part_alphas` 替换 `animate` 同序列 `prev != next` 旧脏门为「`alpha_dirty || alpha.to_bits() != uploaded_alpha[i].to_bits()`」，保留 E-0303 契约 8 KMTA `layer_bytes` 语义并在上传后同步回写缓存、清 `alpha_dirty`；`set_active_sequence` 在序列合法且实际变化时置脏并立即按 `wrap_core` 折算 `eval_t` 全量重写 `part_colors`；严格维持 CRLF 行尾）；`menuflow/window.rs`（`Model3dState::new` 与 `switch_sequence` 移除 `if renderer.has_skeleton()` 守卫，与 `render_animated` 口径对齐，保证有/无骨架模型构造及切序当帧即写回帧 alpha）。严守红线：不动背景 `SEQS[0]` 语义、片元 `alpha_ref`、BLP 解码器或 UV 翻转。
- **验收**：新套件 `menu_panel_alpha_fix_e0307` **3/3 先红后绿**（落码前 `RED2_EXIT=101` 仅缺 `part_frame_alphas`）——T1a 合成双序列 GEOA＋KMTA（含 `frame_t` 不变、不经 `animate` 立即渲染、首帧、切回 0 与 KMTA 语义）、T1b 语料 `TopRightPanel-Expansion.mdx` 上传帧 alpha 状态锁（G[02]–G[06]/G[08] `0.0→1.0→0.0`，G[07] 保持 `0.0`，常显 11 件保持 `1.0`）、T2 离屏 WARP 800×600 逐件渲染回归锁（真实 7 张 BLP＋真骨架＋`ortho_e0233(0,0.8,0,0.6,500,-500)`＋`set_active_sequence(5)`＋`t=1000`：`spec=999` 0 px；面板族修前恒 0 → 修后全非零：`part#2` **78,975 px** `x[557,799] y[98,422]`、`part#3` **6,000 px** `x[542,561] y[108,407]`、`part#4` **10,383 px** `x[542,799] y[85,432]`、`part#5` **7,952 px** `x[564,728] y[0,103]`、`part#6` **1,993 px** `x[590,705] y[0,74]`、`part#8` **546 px** `x[552,614] y[396,427]`；负对照 `part#7` 仍 0；既有可见件 `part#0/#1/#9–13` 逐像素不变 7200/7800/2990/1728/1791/3690/4446）。定向 15 套件（新套件＋E-0307 双语料锁＋菜单同域 12 套件）**98/0/0** 绿；`cargo check --workspace --all-targets` EXIT=0（触及三文件零警告）。
- **现场回拍与未决①定谳**（提交前工作包 `99ade40a…`、`CARGO_NET_OFFLINE=true` 双跑 `REPRO match`＋`drive_m9.py` 800×600，t=13.0 s 稳态，日志含 `SEQ-CONTINUE from=Some(4) to=Some(5)`）：
  - 面板域 `x[557,800) y[98,423)`（78,975 px，修前 max=5 / 0.0%）：`base vs !2` **mean=39.76／max=150**（≥80 判据通过）／越阈 **32,028（40.6%）**；`only2 vs 999` **mean=53.28／max=150**／越阈 **34,540（43.7%）** `bbox=x[557,799] y[98,422]`；`fam(2,3,4,5,6,8) vs 999` 整帧 **50,768 px（10.58%）** `bbox=x[542,799] y[0,432]`（修前 9 px）；`base t13.0 vs t13.5` max=2 / 越阈 0。
  - 按钮间隙（`gaps_m9.py`）：luma 由 M9 的 `92.8 / 93.6 / 98.1 / 111.0` 压暗至 **`29.3 / 31.0 / 32.9 / 28.4`**（极差 4.5，chroma 9.5/3.4/3.4/3.8）；全帧均 RGB `(111.0,115.1,136.7)`（bright 50.1%）→ **`(100.9,104.8,125.1)`**（bright 206,767＝43.1%）。
  - **E-0307 未决①闭（定谳＝非翻转 v 档，≈45）**：暴露 G[02] 域（`luma(none)>=40`，n=33,629 px）衰减比 `only2/none` 为 `p10=0.2641 / median=0.2659 / p90=0.2791`，实效 alpha `1 − 0.2659 = 0.7341`（吻合事实②不翻转 v 的恒定 alpha `187/255 = 0.7333`）；背景 luma ∈ `[150,190]`（n=22,677 px）实测 `171.98 → 47.12`（折合背景 170 处 **`46.58`**，对照预测 45.3 不翻转 vs 89.0 翻转）。
  - **E-0307 未决②抽查**：现场（`x>=500, y<150`，`thr>8`）`G[05]` **7,815 px** `x[564,728] y[0,103]`、`G[06]` **1,975 px** `x[590,705] y[0,74]`，与 WARP 离屏逐像素对齐（顶挂链域）；`e0307-panel-geom.txt` 的 `tail-x` 穿越归因于旧 `Skeleton::evaluate` 缺 `T(−P)` 枢轴补偿。
- **验证与收尾**：`evidence_index_format` **5/5**；预热 `cargo test --workspace --no-run` 1 轮 EXIT=0；主目录全量门 `./war3rs.ps1 test` **EXIT=0，320 块 3224 passed / 0 failed / 0 ignored**（相对第 77 轮 319 块 3221 恰 +1 块 +3 测；`crates/` 仅本窗 3 文件，独占写码；日志 `war3rs-test.log`／`gate-cargo.log`）；`./war3rs.ps1 build` **EXIT=0**（release 28.03s）；主提交 `2a8120cd`（8 文件 +835/-59；推送 `35e43243..2a8120cd`）；提交后 `package-milestone`（`CARGO_NET_OFFLINE=true`）run1/run2 均 EXIT=0 `REPRO match`——终包 `dist/menu-preview/menu_preview.exe` sha256 `99ade40ae426bbb4103d1ce3282aeaf5d28600e51a68a836e24d05d08911cc96`（与提交前工作包逐字节相同，`source-commit=2a8120cd`）。
- **登记**：`docs/evidence/e0307.md` 认领与消费注记、`docs/EVIDENCE.md` E-0307 行、`docs/TRACKS.md` 台账末节索引与 TR-RENDER 范围/前沿①、本节、任务记录。
- 下一入口：用户目测终包（按钮列背后金属压暗底板＋边框＋顶挂链）；余项沿留＝E-0307 未决③（`menu_panel_geom_e0307` 旧式偏差核定）、E-0306 未决⑤（其余屏按屏序列编排）。

## 第 79 轮（2026-12-01，菜单与胶合线纯取证窗 M11——E-0306 增补二 Q1–Q3/Q5 全收口＋E-0307 未决③核定：候选有序位图规则／`2^-rarity` 与 RNG 选序体／非循环队头 `0x1000000` 滞留标／`[glue+0x184]` 写方勘误／全非联机 8 屏状态机／屏 7 `DecorateFileNames` 归因／`G[09]/G[10]` 枢轴单因／`CTitle` 静态定位；纯取证零行为码）

- **任务与开工核**：开工基点 `38e59e60`（开工三核对全吻合，`uc_emu32 --selftest` 10/10 PASS）；工作期间对局/世界渲染他窗推进至 `d8274df2`（与本窗零撞面，共享文档提交严格基于最新 HEAD 构造增量 blob）。纪律全守：零 `crates/` 行为码、零 REA job（桥冷未动）、零 War3.exe 启动／attach、零视觉判读、不重打预览包。任务记录 `.zcode/plans/menu-screens-seq-ev-20261201.md`。
- **探针与双跑验证**：`evidence/parsers/probe_e0306c_screens_seq_emu.py`（sha256 `1c1daa1e…`）＋`evidence/parsers/probe_e0306c_sections.py`（sha256 `4920e9b4…`）→ `evidence/summaries/e0306c-screens-seq-emu.txt`（sha256 `24f6a790c965f9f5854740c27f4b4fa343d76629a2a8c8dd5a8f904472f29d69`，**74/74 PASS**，`--selftest` EXIT=0，双跑同哈希）。
- **Q1 定谳（闭 M9 未决①②③；勘定 E-0306 事实⑭ 相抵）**：
  - **候选匹配（`FUN_6f1828e0`/`FUN_6f182ce0`/`FUN_6f1818b0`/`FUN_6f1a1f70`）**：规则＝有序请求优先位图 `(mask, -extra)` 最大化（`req[j]` 置位 `1<<(n-1-j)`，首词最高权；未命中且 `bit31==0` 计 `extra`）＋主词 `req[0]` 必中门＋`flag&4` 精确门＋`FUN_6f1818b0` 同非高位词表过滤。语料 `TopRightPanel-Expansion` 六请求全单命中（**`{2,4}→[1]` Stand Alternate 单命中，直接证伪事实⑭「双命中」**）；真实判别例 `MM_RealmSel` `[24,2,4]` 回退命中 `[8] RealmSelection Stand`（直接证伪「请求⊆自身」）；10 条合成辨别向量与独立参考模型 10/10 一致。媒体记录 `ids` 经 `qsort+FUN_6f1a1f70` 无符号升序排序（勘正 F1「查找命中序」）。
  - **选序体（`FUN_6f7852b0`/`FUN_6f1a2f40`/`0x6fbe4044` RNG）**：`CAnimData` 构造原地换算 `weight = 1.0f / (float)pow(2.0, rarity)`（`rarity=0 → weight=1.0f`，非 `0.0`）；全局 RNG 由 CRT `0x6f005600` 以 `0x53705269("SpRi")` 初始化为 `[0x53705269, 0x387c2070]`；`FUN_6f1a2f40` 抽 `r∈[0,sum)` 严格 `weight > r` 命中（全 0 落尾）；三组×16 共 **48/48 逐次一致**；语料 `MainMenu3d` `{2}` 返回双候选 `[0,1]`。可彻底消解产品 `SeqMatch::Ambiguous` 占位。
  - **队列终态（`FUN_6f183970`/`FUN_6f186590`）**：非循环 `depth<=1` 播完时**不弹空队列**，在队头置位 **`0x1000000`** 滞留标、`depth` 保持 1、`sw` 保持当前序列号、槽 8 零调用、后续绘帧钳尾保持；下一次 `flag&3` 入队见 `0x1000000` 自动弹旧切新。循环对照（`nonLoop=0`）播完置 `sw=0xfffe` 重抽，`flag=1` 入队被 `FUN_6f184260` 弹掉、`flag&2` 放行；请求返回值恒取首候选时长。
- **Q2 定谳（勘误 E-0306 事实⑯⑱；闭未决⑤ 非联机核心屏）**：
  - **`[glue+0x184]` 写方勘误**：`FUN_6f29e8f0@0x6f29e962/971` 写的是 `[0x6fbe535c]`（`DialogWar3` 弹窗单例，非 `CGlueMgr`）；全胶合域（42 站→33 宿主＋4 直引）写 `CGlueMgr+0x184`（当前活动屏对象）仅三体：`ctor`（`6f2a78c0`）／`SetScreen`（`6f2e6520`）／清屏（`6f2ee6b0`）。接续门 `[+0x19c]==[+0x184] ∧ [+0x1a0]==[+0x180]` 即「当前屏对象与屏号均未切走」，通过投 `cont->vt[3](tag)`，切屏/清屏立清防过期触发。
  - **层号勘正**：`FUN_6f2e9660` 层 `0=Background / 1=TopLeft / 2=TopRight / 4=TopLeft+TopRight`（勘正事实⑱ 错位）；`FUN_6f2e9790` 层 4=全三层 `0..2`。
  - **全非联机 8 屏状态机**：归并全部 90 核站＋2 `FUN_6f2e9640` 站＋6 `FUN_6f2e9790` 站，覆盖 `MainMenu(2)`、`Options(3)`、`SinglePlayer(4)`（含 `RealmSelection`/`MainCancelPanel`）、`Skirmish(5)`、`CustomCampaign(6)`、`Campaign(7)`、`ViewReplay(13)`、`LoadSaved(14)` 的 slot30/slot3/slot21 完整映射及 33 条唯一请求两角层真字节表；**离开屏 2 实锤**：按钮淡出→case `0x17`→`FUN_6f2af170`（Logo `{1}`＋层 2 TopRight **`{6,1}` MainMenu Death** `cont=this, tag=0x19`→回调 case `0x19`→`SetScreen`），已真字节端到端对拍通过。
- **Q3 定谳（闭 TR-GLUE 待取证⑥）**：屏 7 `CampaignMenu.fdf`（`war3.mpq`）L358–365 `CampaignDifficultyBackdrop` 声明 `DecorateFileNames,`＋两皮肤键；`CGlueMgr::ctor` 经唯一写站 `FUN_6f090bc0` 装 `[0x6fbb9ca8]=FUN_6f2b7040`（调 `FUN_6f324ad0(raw,0)` 查 `War3Patch.mpq UI\war3skins.txt [Default]` L617–618→`war3.mpq editbox-background.blp` 12,102 B / `editbox-border.blp` 6,650 B，真字节执行 4/4 过）；产品侧跳过 `DecorateFileNames` 直接补 `.blp` 致 miss。
- **Q4 核定（闭 E-0307 未决③）**：`G[05]/G[06]/G[09]/G[10]` `MTGC` 全为 1（全单骨组，否决多骨平均）；`Gear1..4` `t=3667` 旋转 ±135°（真字节 `FUN_6f1aac70` 对拍误差 `1.37e-08`）；三式消融证实唯一根因＝旧 `Skeleton::evaluate` 缺 `T(P)·R·T(−P)` 枢轴补偿（full==seq5 排除键范围差），补上即全部落回 WARP 离屏像素区。
- **Q5 定位（闭 TR-GLUE 待取证① 并勘正历史描述）**：`CTitle`（屏 0，工厂 `0x6f2a4630`→`6f2a8ca0`）全 60 槽仅覆写 `[1,3,27]`（槽 27=观察者注销、槽 11 继承 `CFrame::slot11`、槽 12/30 空 `ret`）；唯一子帧＝`CTextFrame`（居中 `0.5×0.5`、未设字体、硬编码 `'Warcraft III'`），**无徽标、无 `press any key`**；`'LOADING_PRESS_A_KEY'` 唯一引用在 `FUN_6f2e72b0`（`CLoading` 槽 55 调用）；20 处 `SetScreen` 站无常参 `0`。
- **登记**：`docs/evidence/e0306.md` 增补二、`docs/evidence/e0307.md` 未决③核定注记、`docs/EVIDENCE.md` E-0306/E-0307 行、`docs/TRACKS.md` TR-GLUE/TR-RENDER 与台账末节索引菜单行、本节、任务记录。
- **下一入口**：写码窗「全非联机屏角层序列编排＋`seqreq` 完整匹配/选序/滞留标＋屏 7 `DecorateFileNames` 皮肤键解析」（权威契约＝`docs/evidence/e0306.md` 增补二定稿契约，全部向量就绪，零证据阻塞）。

## 第 80 轮（2026-12-01，菜单与胶合线纯消费写码窗 M12——E-0306 增补二定稿消费契约 1–3 全落：`seqreq` 完整匹配核/权重与全局 RNG 选序/滞留标＋`screenmgr` 接续门＋全非联机 8 屏角层编排与层号勘正＋`DecorateFileNames` 皮肤键零 miss；纯消费零新 job）

- **任务与开工核**：开工三核对全过（HEAD=origin/main=`998d0f81`、`Game.dll` sha256 `e04d1716…b09d0c3a`、工作树干净）；期间他窗纯取证提交推至 `a9835c5f`（零 `crates/` 撞面，本窗独占写码）；零 REA job、零 War3.exe 启动（`menu_preview` 自产程序离屏复核）、零视觉判读。任务记录 `.zcode/plans/menu-all-screens-seq-consume-20261201.md`（契约 C1–C6 先于改码落笔）。
- **落码**：
  1. `crates/war3/src/glue/seqreq.rs`（＋`glue/mod.rs`）：`sequence_id_set` 首遇词表外词止环保留已解前缀并按无符号 32 位升序排序（勘正 F1）；实现 `score_sequence`（`FUN_6f1828e0`）、`same_nonhi_words`（`FUN_6f1818b0`）、`match_candidates`（`FUN_6f182ce0`：`(mask,-extra)` 最大化＋主词必中＋`exact=flag&4`＋同非高位词表过滤）；实现 `rarity_to_weight`（`2^(-rarity)`）、`filter_by_weight_flag`（`FUN_6f1a2300` `flag&0x30`）、`SpriteRng`（种子 `0x53705269` 初态 `[0x53705269, 0x387c2070]`，查表 `Game.dll@0x6f964e48` sha256 `ab809fa1…129f` 直提，`FUN_6f1b8600`＋`FUN_6f1a2f40`），彻底移除 `SeqMatch::Ambiguous`／`SubmitOutcome::Ambiguous` 占位；`SequenceQueue` 实现非循环 `depth<=1` 播完置 `0x1000000` 滞留标不弹空、`flag&3` 入队见标弹旧接管、旧队尾循环下 `flag=1` 拒入/`flag&2` 放行、返回值取首候选时长。
  2. `crates/war3/src/glue/screenmgr.rs`＋`crates/war3/src/menuflow/{cornerseq,window}.rs`：按事实㉒ 校准层号 `0=BG/1=TL/2=TR/4=TL+TR`（显隐层 4＝全三层 `0..=2`）；`GlueMgr` 落实 `current_screen_obj`（`+0x184`）与 `SequenceContinuation`（`+0x19c/+0x1a0/+0x1a4`），`SetScreen`/`clear_glue_screen` 立清复位、`fire_sequence_continuation` 按 `FUN_6f2aebe0` 门判；`CornerSeqOrchestrator` 接通全部 8 个非联机核心屏（2/3/4/5/6/7/13/14）入场／子面板切换／退场（含离开屏 2 层 2 `{6,1}`、Campaign 收放角层与三层显隐），`window.rs` 薄接线每帧同步与三层显隐门控。联机屏维持 P3 后置、`CEventTimer` 真实秒墙钟维持显式边界。
  3. `crates/war3/src/render/frameui.rs`＋`crates/war3/src/menuflow/{assemble,runtime}.rs`：新增 `has_decorate_file_names` 与 `walk_screen_with_state_and_skin`，消费 `DecorateFileNames` 经 `war3skins.txt` 解析 `BackdropBackground`/`BackdropEdgeFile`（未命中空串跳过不误补 `.blp`）；`assemble.rs` 提前创建 `PatchResolver` 供装配期与刷新期共用，消除屏 7 `CampaignMenu` `CampaignDifficultyBackdrop` 两贴图 `TEXTURE-LOADING-MISS`（全 15 屏 `SCREEN-CLOSURE` `textures_missing=0`，屏 7 `payload-ok=4/4`／fontraster 5/5）。
- **验收与稳态复核**：新套件 `menu_all_screens_seq_e0306` **5/5** 先红（`EXIT=101`）后绿；`menu_corner_seq_e0306` **7/7**（逐处注明依据事实⑲⑳㉑更新旧锚并经真字节二次核验）；同域 14 套件 **90/90** 绿；`cargo check --workspace --all-targets` EXIT=0；主目录全量门 `cargo test --workspace` **323 块 3248 passed / 0 failed / 0 ignored**、`./war3rs.ps1 test` EXIT=0、`./war3rs.ps1 build` EXIT=0；`fontraster` 特性门 `frameui_e0216` 6/6、`menu_all_screens_seq_e0306` 5/5、`game_client_menu` 12/13（仅存量 `menu_cjk_font_takeover` 屏 2 `frames=8` vs 6 属第 68 轮隐藏 RealmSelect 旧断言，非本窗引入）；`evidence_index_format` 5/5 绿。工作包离屏主菜单稳态帧（t=13.0/13.5 s）：`gap1..4` luma `28.2 / 31.0 / 32.9 / 28.4`、全帧均 RGB `(101.0,104.9,124.9)`，与 M10 零退化；工作包 `REPRO match` sha256 `5cb5f858…611e`（提交后重跑终包锁定最终 `source-commit` 与哈希见任务记录）。
- **登记**：`docs/evidence/e0306.md` 消费注记二、`docs/EVIDENCE.md` E-0306 行、`docs/TRACKS.md` TR-GLUE/TR-RENDER 与台账末节索引菜单行、本节、任务记录。
- **下一入口**：用户目测终包（含 `998d0f81` 按钮背板竖条修复＋本窗全非联机屏角层编排与屏 7 皮肤键）；后续写码候选＝E-0270 `CEventTimer` 真实秒墙钟对接。

## 第 81 轮（2026-12-01，菜单与胶合线纯消费写码窗 M13——E-0270 事实⑤「消费指引」全落：`CaseTimer` 真实媒体时长＋墙钟到期驱动＋`0x13` 族显式 `+0.2s`＋缺席 `0.0` 停摆臂＋核实修正 `menu_cjk_font_takeover` 旧锚；纯消费零新 job）

- **任务与开工核**：开工基点 `92644a79`（开工三核对全过，`War3.exe`/`Game.dll` sha256 吻合）；期间他窗在途改 `crates/`（H2-W/W15 等相继推进至 `c10e6729`，与本窗零撞面，验证与正式全量门按纪律走隔离树 `.local/m13-iso/` 基线 `92644a79`）；零 REA job、零 War3.exe 启动／attach、零视觉判读。任务记录 `.zcode/plans/menu-timer-wallclock-consume-20261201.md`（契约 C1–C5／验收 T1–T5 先于改码落笔）。
- **落码**：
  1. `crates/war3/src/glue/evtrt.rs`（＋`evtrt/tests.rs`）：`CaseTimer` 升级为 `{ screen, tag, armed_duration: f32, deadline: f64 }`；新增 `TIMER_TAG_013_EXTRA_SECS = 0.2_f32`、`ActionEvent::TimerMediaAbsent`、`TimerArmed` 附带 `armed_duration`/`deadline`；`EventRuntime` 增 `timer_clock_secs` 与 `timer_media_durations`；`arm_case_timer(screen, tag, site_va, delay_secs, now_secs)` 落实 `FUN_6f7c0480`（先经 `FUN_6f7c0420` 拆旧柄，`delay > 0.0` 建柄算 `deadline = now + delay`，`delay <= 0.0`/NaN 走媒体缺席停摆臂不建新柄）；`arm_case_timer_013` 与 `dispatch_campaign_back(0x00)` 显式叠加 `+ 0.2s`；`pump_case_timers(now_secs)` 仅弹出并按 `deadline` 升序稳定派发 `deadline <= now_secs` 的条目，未到期保留，回调内新布防不抢跑。
  2. `crates/war3/src/menuflow/{runtime,window}.rs`（＋`menuflow.rs` 单元测试）：`MenuRuntime::query_corner_media_duration` 经 `SequenceQueue::submit` 读取已装配 `TopLeft`/`TopRightPanel-Expansion.mdx` 真实秒时长（SP `{7,1}`=0.666s、`{25,1}`=0.667s、RealmSel 1.000s/0.667s、Options Tab 1.000s/0.667s、Campaign Back 角层 Birth=0.667s，缺席 `0.0`）；`MenuRuntime::pump_case_timers(now_secs)` 对齐 `pump_loading_tick(now)` 先例供窗口主循环与 headless 测试显式推进墙钟；`window.rs` 在键鼠输入前同步 `timer_clock_secs` 并在主帧循环每帧调用 `pump_case_timers(now_secs)`。严格保持 `menuflow/runtime.rs` 纯 CRLF 行尾。
  3. `crates/war3/tests/game_client_menu.rs::menu_cjk_font_takeover` 核实与修正：在隔离树 `92644a79` 实测 `TEXT-EMIT screen=2 frames=6 skipped=6 … font-fallback=6 font-hooked=6`（6/6 可见主菜单文字全接管至 `dfst-m3u.ttf`，零行为退化），旧断言 `8` 确系第 68 轮 `deaf582a`（E-0166 槽55／E-0177 极性隐藏 `RealmSelect` 18 帧子树，含 2 枚按钮文字帧）未跑 fontraster 特性门遗留，已注明证据依据同步更新为 `6`。
- **验证**（隔离树 `.local/m13-iso/`，基线 `92644a79`＋M13）：
  - 新套件 `menu_timer_wallclock_e0270` **5/5** 先红（`RED_EXIT=101`）后绿；
  - 同域回归：`menu_nav_e0270_e0271` **9/9**、`menu_all_screens_seq_e0306` **5/5**、`menu_corner_seq_e0306` **7/7**、`p1_menu_chain_e0017` **6/6**、`game_client_menu` **11/11**（`--features war3/fontraster` 4 块 **27/0/0** 含 `game_client_menu` **13/13**）、`evidence_index_format` **5/5**、`glue::evtrt` **28/28**、`menuflow::tests` **28/28**；
  - `cargo check --workspace --all-targets` EXIT=0（触及文件零新警告）；`./war3rs.ps1 build` EXIT=0（release 31.55s）；
  - `cargo test --workspace --no-fail-fast`：**325 块 3253 passed / 1 failed / 0 ignored**——全仓唯一失败项为上游 `45c1a4df`（`TEXS.flags` 四档 wrap 改 CLAMP 寻址）既有 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（`part#13 4331 vs 4446`，本窗零触碰 `render/`，严格不代修）。
- **登记**：`docs/evidence/e0270.md` 消费注记二、`docs/EVIDENCE.md` E-0270 开发列、`docs/TRACKS.md` TR-GLUE 与台账末节索引菜单行、本节、任务记录。
- **下一入口**：用户目测终包／上游 `45c1a4df` 遗留 `menu_panel_alpha_fix_e0307` 像素基线对齐／E-0287 消费。

## 第 82 轮（2026-12-02，菜单纯取证窗 M14——E-0315 选项页布局与通用表单控件全链取证：自适应 Text／CheckBox／Slider／PopupMenu+Menu／EditBox／ConfirmDialog；零行为码零 job）

- **任务与开工核**：面向第一站「选项页（`OptionsMenu`）全闭环」一次性铺满其 5 项子系统证据空洞（零 `crates/` 改动、零 REA job、零 War3.exe 启动/attach；避开他窗在途 E-0313/E-0314 占号 **E-0315**）。目标哈希 `War3.exe` `487622df…`、`Game.dll` `e04d1716…`、`OptionsMenu.fdf` `9fbd1b70…` 全部吻合。任务记录 `.zcode/plans/menu-options-widgets-ev-20261202.md`。
- **探针与双跑验证**：`evidence/parsers/probe_e0315_options_widgets_emu.py`（sha256 `8f793961…`）→ `evidence/summaries/e0315-options-widgets-emu.txt`（sha256 `e938108f…75387`，**64/64 PASS**，双跑同哈希）。Unicorn 对拍按 Windows 进程基线初始化 `MXCSR=0x1F80`/`FPCW=0x027F`，并当场纠出 `FUN_6f0be380` 域 B 偏移为 `+0x1cc`（非 `+0x1d8`）。
- **核心结论与勘正**：
  1. **Q1（闭 E-0289 未决④）**：`GameplayPanel`/`VideoPanel`/`SoundPanel` 确系纯显隐容器，首子帧均直锚 `OptionsMenu`；真正断链点为产品未消费 `CTextFrame::sub[6/7]`（`0x6f0a9b80`/`0x6f0a9770`：`< 2.3841858e-7f` 调 `FUN_6f17fb90`/`FUN_6f17fcd0` 自适应测宽/折行测高，空串与零测兜底 `1e-7f`）。
  2. **Q2（勘正 E-0289 事实⑤）**：`CCheckBox` 域 A `bit0`=启用、`bit5(0x20)`=勾选，`slot66`（`0x6f0ac700`）切换 `CheckBoxCheckHighlight (+0x1e4)` / `CheckBoxDisabledCheckHighlight (+0x1e8)`；`FUN_6f0ac320` 实为 `FireCheckBoxChangeEvent`（发 `0x400c0064` payload `0/1`），非「音频应用」。
  3. **Q3**：`CSlider`（`+0x1e4` 方向、`+0x1e8` Thumb、`+0x1ec..1f8` min/max/val/step）Thumb 锚公式与鼠标反算 `FUN_6f0ab440`（round-half-away-from-zero 步进量化＋`[min,max]` 钳制＋`0x40100064` f32 通知）7 组向量逐位对拍通过。
  4. **Q4（勘正 E-0289 事实④⑤）**：`CPopupMenu`（`+0x1e4/1e8/1ec/1f0`）＋`CMenu::Layout`（`H=count*item_h+2*border`，`W=max(min_w, max_item_w+2*border)`，`0x40130064` 选定通知）闭环；正名 `FUN_6f299570` 为显示模式表填充 `ResolutionMenu`（非档案行）、`FUN_6f29be20` 为 `(reswidth,resheight,resbpp,refreshrate)` 模式匹配（非四联音量）；`FUN_6f299430` 填 `ChatSupportMenu`；余 8 下拉框来自 FDF 静态 `MenuItem`。
  5. **Q5（闭 E-0167/E-0272 未决④）**：`CEditBox` `UpdateTextInset`（`+border+inset_x, -border`）与 `SetMaxChars`/`OnChar`/`KeyDown` 闭环；`COptionsConfirmDialog` 由 `FUN_6f29e790` 建 `0xaa000000` 全屏暗幕＋居中弹窗＋注册 `0x17/0x18`，`Show`→`slot25`→`FUN_6f29f580` 写入 `[+0x194]=15` 并布防 `1.0f` 秒重复计时器，确认（`0x6f2960d0`）提交、取消/归零（`0x6f296100`）回滚。
- **登记**：`docs/evidence/e0315.md`（契约 C1–C5 定稿）、`docs/EVIDENCE.md`（E-0315 新增＋E-0272/E-0289 增补同步）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：纯消费写码窗（M15）消费 E-0315 契约 C1–C5＋E-0289 余面，落地选项页（`OptionsMenu`）视觉、控件交互与确认弹窗全闭环。

## 第 83 轮（2026-12-02，菜单纯消费写码窗 M15——E-0315 契约 C1–C5 全落：自适应 Text 布局＋通用表单四件 CheckBox/Slider/PopupMenu+Menu/EditBox＋ConfirmDialog 15s 倒计时全闭环 Options 页；顺修 FDF `MenuItem` 免合并真虫；纯消费零新 job）

- **任务与开工核**：开工基点 `42942299`（E-0315 纯取证提交，工作树不触碰他窗在途文件）；任务记录 `.zcode/plans/menu-options-widgets-consume-20261202.md`（契约 C1–C5 与验收 T1–T6 先于行为码落笔）；零新 REA job、零 War3.exe 启动。
- **落码**：
  1. `crates/war3/src/fdf/layout.rs`：新增 `TEXT_ZERO_EPS`（`0x34800000`）、`TEXT_MIN_EXTENT`（`0x33d6bf95`）、`text_extent_e0315`、`text_factor_or_measured`（C1 `CTextFrame::sub[6/7]`）；
  2. `crates/war3/src/fdf/apply.rs`：将 `MenuItem` 列入免合并重复语句白名单（E-0111 事实③ / E-0315 事实④ `FUN_6f08bd80`），修复全游戏 FDF 静态下拉框被同名覆盖为 1 项的历史真虫；
  3. `crates/war3/src/glue/widgets.rs`（＋`glue/mod.rs`）：通用表单控件状态机与原版计算原语（`CheckBoxState` / `SliderState` / `PopupMenuState`+`MenuLayout` / `match_display_mode` / `EditBoxState` / `OptionsConfirmState`）；
  4. `crates/war3/src/render/frameui.rs`＋`render/frameui/widgets.rs`＋`render/mod.rs`：`LayoutSolver` 接入自适应文本宽高与 Slider Thumb / PopupTitle / PopupArrow 隐式锚点；`FrameWalker` 接入 CheckBox 勾选高亮、`SOLID_WHITE_TEX_KEY` 合成纹理免补 `.blp`、EditBox 光标、展开 `CMenu` 浮层与 `0xaa000000` 全屏暗幕；
  5. `crates/war3/src/menuflow/options_widgets.rs`＋`menuflow/{mod,assemble,runtime,mouse,window}.rs`：Options 三子面板显隐同步、15 CheckBox / 5 Slider / 11 PopupMenu / 1 EditBox / `OptionsConfirmDialog` 15s 倒计时全链交互与偏好同步。
- **验证**：
  - 新套件 `menu_options_widgets_e0315` **6/6 PASS**（真语料 `OptionsMenu.fdf` 三面板全控件矩形解算＋7 组 Unicorn Slider 向量逐位对拍＋MenuItem 3 档派生＋15s 确认暗幕/超时自动回滚）；
  - 同域 11 套件（`menu_options_widgets_e0315`/`layout_e0143`/`frameui_e0216`/`frameui_slotquad_e0222`/`p0_pages_e0163_e0167_e0194`/`dialog_replay_e0272`/`menu_nav_e0270_e0271`/`menu_all_screens_seq_e0306`/`menu_timer_wallclock_e0270`/`game_client_menu`/`evidence_index_format`）**79/0/0**；
  - lib 单元（`fdf::apply`/`fdf::layout`/`menuflow`/`glue::evtrt`）**64/0/0**；
  - `--features war3/fontraster`（`frameui_e0216`/`game_client_menu`/`menu_options_widgets_e0315`）**25/0/0**；
  - `cargo check --workspace --all-targets` 与 `--features "war3/render war3/fontraster"` 均 EXIT=0；`./war3rs.ps1 build` **EXIT=0**（release 56.16s）；`menuflow/runtime.rs` 严守纯 CRLF、`render/frameui.rs` 严守纯 LF。
- **登记**：`docs/evidence/e0315.md` 消费注记一、`docs/EVIDENCE.md` E-0315 行、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：提交本批 M15 产出 → 转入第二站「单人游戏主干（`SinglePlayerMenu` 档案管理 → `Skirmish` 地图列表/小地图 E-0287/槽位 E-0277 → `Loading` 进对局）」。

## 第 84 轮（2026-12-02，菜单纯取证窗 S2——E-0316 Skirmish 地图列表子系统全链：偏好目录装载／目录下行分词／四档过滤／条目链／回选滚动；零行为码零 job）

- **任务与开工核**：第二站「单人游戏主干」S2 取证窗（M15 已提交 `e3145463` 后开工）；核对 `War3.exe`/`Game.dll` 哈希吻合；全库 grep `E-0316|e0316` 零占用（错开他窗 E-0313/E-0314/E-0315）；查库先行引用 E-0243 未决④（本刀主靶）、E-0229 面2/⑧、E-0169 CListBox 链域、E-0058/E-0236/E-0306 Storm 序号、E-0277 滚动泵。零 REA job、零 `crates/` 改动、零 War3.exe 启动。任务记录 `.zcode/plans/menu-maplist-ev-20261202.md`。
- **探针与双跑验证**：`evidence/parsers/probe_e0316_maplist_emu.py`（sha256 `34d7add4…78fcf3`）→ `evidence/summaries/e0316-maplist-emu.txt`（sha256 `913710fe…23a2c0`，**44/44 PASS**，双跑同哈希）。
- **核心结论**（全闭 E-0243 未决④）：
  1. **Q1 定谳**：地图列表本体＝`CSkirmish+0x1f8` 处按名建帧 `MapListBox`（CListBoxWar3 系子类）；ctor 站字节直证 `FUN_6f2a16f0(this+0x1f8, id=0x46+clamp(version,0,1), 1, 0)`——只登记偏好 id 不装载。
  2. **Q2 装载链**：`FUN_6f2a16f0` autoload→读偏好串→`FUN_6f29ba20` 按 `\` 分词（首 token 消费不下行）→`FUN_6f2920f0` 逐级下行→`FUN_6f2a1500` `"*"` 枚举（is-dir 位）→文件链→`FUN_6f120682`（strncmp→Storm#509 域）全路径匹配回选 `vt+0x14c(idx,1)`→`FUN_6f29b710` 滚动三支（`max−line`／`max−line+visible−1`／窗内零调）98.0f/94.0f/零调三向量逐位命中；`FUN_6f29be90` 取选中 `entry+0x4c` 并 `FUN_6f023e00(id,path)` 两参偏好写回。
  3. **Q3 四档过滤**：`[+0x658]` 双跳表（0x6f28bd14/0x6f28bd24）字节直证——mode0 `FUN_6f702cd0` 地图档校验；mode1 `.w3z`（版本门 0x17ab=6059＋Blizzard/CustomSaves 目录特查＋尺寸域 `[entry+0x254]=2`）；mode2 `.w3g`＋`FUN_6f2f2830` 录像打开域；mode3 `.w3n`；`is_dir ∧ name[0]=='.'` 与 `mode>3` 早退；条目构造 type：目录 5/录像 2/签名档 4/战役 3/地图缺省，vt=`0x6f9784a0`。
  4. **勘正**：`FUN_6f29bdd0`＝Options 显示模式应用体（`+0x260/+0x264` 查 idx→`FUN_6f0b41a0`→写 `+0x1ec`），E-0272 刀二「档案应用体」定性沿此勘正。
- **登记**：`docs/evidence/e0316.md`（契约 C1–C5 定稿）、`docs/EVIDENCE.md`（E-0316 行＋E-0315 开发列改「已落码」）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：纯消费写码窗 M16——消费 E-0316 契约 C1–C5 落地 Skirmish 地图列表/选中/信息面板/Play→Loading 全链。

## 第 85 轮（2026-12-02，菜单纯消费写码窗 M16——E-0316 契约 C1–C4 全落：`glue/maplist.rs` Skirmish 地图列表浏览器状态机；纯消费零新 job）

- **任务与开工核**：开工基点 `0f051499`（E-0316 取证提交后）；任务记录 `.zcode/plans/maplist-consume-20261202.md`（契约 C1–C5／验收 T1–T5 先于改码落笔）；零 REA job、零 War3.exe 启动。
- **落码**：`crates/war3/src/glue/maplist.rs`（＋`glue/mod.rs`）——`SkirmishMapBrowser`（条目 `{type,name=全路径,title,alt,size}` 双链、过滤模式、偏好 id、脏标/计数/就绪旗）：`register_pref_id`（ctor `0x46+clamp(v,0,1)`）/`load_dir`（分词下行首末 token 不下行＋FS 扫描闭包枚举＋四档过滤＋双链装填＋全路径回选）/`filter_accept`（mode0 `.w3m/.w3x` 最小门、mode1 `.w3z`、mode2 `.w3g`、mode3 `.w3n`、目录点前缀、`from_index(>3)=None`）/`select_and_write_back`（id<0x4f 回写 `RuntimePreferences::write_text` 承载）/`scroll_align`（三支公式＋清脏）；`MapEntry.name`=全路径（`FUN_6f29be90` 直返面）、`title`=显示名承载位。
- **验证**：新套件 `menu_maplist_e0316` **5/5**（合成目录树真 FS 枚举＋分词下行＋mode0..3 过滤＋全路径回选＋偏好回写域内外＋滚动三支 98.0f/94.0f/InView＋ctor 钳制＋空判/空路径早退）；同域回归 `menu_options_widgets_e0315` 6/6、`menu_nav_e0270_e0271` 9/9、`glue_cases_skirmish_e0229` 16/16、`game_client_menu` 11/11、`menu_all_screens_seq_e0306` 5/5、`menu_timer_wallclock_e0270` 5/5、`evidence_index_format` 5/5；`cargo check --workspace --all-targets` EXIT=0；`./war3rs.ps1 build` EXIT=0（release 30.80s）。
- **登记**：`docs/evidence/e0316.md` 消费注记一、`docs/EVIDENCE.md` E-0316 行（已落码）、`docs/TRACKS.md` 台账索引行、本节、任务记录。
- **下一入口**：Skirmish 屏视觉刀（浏览器 UI 呈现接线：MapListBox 行渲染＋MapInfoPane 文本联动＋点选即选）或第二站下一面（`FUN_6f702cd0` 地图档校验体深化）。

## 第 86 轮（2026-12-02，菜单纯消费写码窗 M17——E-0316 契约 C5 接线：Skirmish 地图列表运行态挂进 menuflow＋Play 装载请求行承载选中地图；纯消费零新 job）

- **任务与开工核**：开工基点 `b05a9cb3`（M16 提交后）；任务记录 `.zcode/plans/maplist-consume-20261202.md` 增补；零 REA job、零 War3.exe 启动。
- **落码**：`crates/war3/src/menuflow/maplist.rs`（新）——`SkirmishMapListState`（browser＋懒装载旗＋gamedir＋扫描源 Box 注入位；生产=`read_dir` 散文件树，语料 Maps 树=空重打包故测试注入合成闭包）；`MenuRuntime.map_list` 字段＋`assemble` 构造（`register_pref_id(1)`→id 0x47）；**懒装载单一收口点=refresh()**（`current==Some(5) ∧ !loaded`——SP→Skirmish 走 case0x1a 回投经 set_screen 直切不经 switch_with_audio，现场实证后迁移；loaded 旗防重入）；`load_from_pref` 空串→`MAPLIST-SKIP`（原版空串早退形）非空→`MAPLIST-LOAD` 结构化行；Play 链 `LOAD-REQUEST ... map=<选中>`（闭 w37 R3 沿留）。
- **验证**：流程测试 `skirmish_maplist_pref_load_and_play_carries_map`（偏好种 0x47→SP→Skirmish→懒装载→合成两图过门→全路径回选→Play→SetScreen(1) 跨切屏保持）——`menuflow::tests` **29/29**；`menu_maplist_e0316` 5/5、`evidence_index_format` 5/5；`cargo check --workspace --all-targets` EXIT=0；`./war3rs.ps1 build` EXIT=0（release 52.84s）。坑实录：rustfmt mod 根递归重排 menuflow 树＋LF 翻转（runtime.rs 3711 行噪声 diff）——按行尾守卫配方恢复 CRLF 后 diff 收敛到功能改动（29/8）；mouse.rs 59 行=本窗 M15 块缩进补齐（合法收编）。
- **登记**：`docs/evidence/e0316.md` 消费注记二、`docs/EVIDENCE.md` E-0316 行（部分）、`docs/TRACKS.md` 台账索引行、本节、任务记录增补。
- **下一入口**：Skirmish 屏视觉刀（MapListBox 行渲染＋MapInfoPane 联动＋点选行映射）或 `FUN_6f702cd0` 地图档校验体深化取证。

## 第 87 轮（2026-12-02，菜单纯取证窗 S3——E-0317 Skirmish MapListBox 行渲染·点击导航·MapInfoPane 全链；零桥＋Unicorn 真字节 38/38 PASS）

- **任务与开工核**：第二站「单人游戏主干」S3 纯取证窗（M18 前置面）；基点 `f2339ee0`；零 REA job、零 `crates/` 行为码、零 War3.exe 启动/attach；任务记录 `.zcode/plans/maplist-ui-ev-20261202.md`。
- **核心取证与勘正**：
  - **勘 E-0316①**：真 `CSkirmish::slot55=0x6f2bfcd0`（虚表 `0x6f9843a4`）登记偏好基址 **`0x42 + clamp(DAT_6fb592f0,0,1)`**（RoC=`0x42`／TFT=`0x43`；LMCreate=`0x44`；原 E-0316① `0x46` 实属 BN 自定义建房屏）；同步闭 E-0243 未决①（`FUN_6f2b4730` 七对帧归 `AdvancedOptionsPane` 子屏）与 E-0316 未决③（`FUN_6f29aa70/a980`=列表事件 type 6/type 8 注册）。
  - **自动装载与回落**：`FUN_6f29b820`（Skirmish case1 调）先调 `FUN_6f2a16f0(id,0,1)`，未命中则选首条非目录项（`type∉{5,6}`）并滚动对位。
  - **case8 联动闭合**（E-0123 Partial→闭合）：`FUN_6f2d9970` 以 `FUN_6f292200` 判有效选中→有效走 `FUN_6f29be90`＋`CMapInfoPane::SetMapPath`＋tick/路径缓存，目录/空走 `CMapInfoPane::Clear`＋隐藏 `TeamSetup`。
  - **导航与行渲染**：`CMapList::vt[3]=0x6f2966d0` 双击跳表（0..4→Play，5→下行，6→上行）＋Backspace→`FUN_6f292190`；`CMapListBoxItem`（7 项行图标表 `0x6f9757fc`、玩家数角标仅 `type∈{0,1}` 显示、可用宽 `row_w-icon_w-0.015f`、选中底框 `0x990000ff`、四色 `0xffffffff`/`0xffffcc00`/`0xffaaaaaa`/`0xff666666`）。
  - **`CMapInfoPane` 全链**：14 帧绑定 `0x6f2be7a0`、200ms 防抖门（`SetMapPath`＋`Tick` `0x6f2d8330`）、`Clear`、`UNKNOWNMAP_*`×5、`MaxPlayersIcon`×3、`AuthIcon`×4、`[MapSizes]`/`[TileSets]` 查表。
- **验证**：`evidence/parsers/probe_e0317_maplist_ui_emu.py`（sha256 `39ddda96…95995b`）→ `evidence/summaries/e0317-maplist-ui-emu.txt`（sha256 `28ad271a…7aaca9`）**38/38 PASS** 双跑同哈希；`evidence_index_format` 5/5 绿。
- **登记**：`docs/evidence/e0317.md`（契约 C1–C4 定稿）、`docs/evidence/e0316.md` 勘正注记、`docs/EVIDENCE.md`（314→315，E-0317 新行＋E-0316 增补列）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：纯消费写码窗 M18——消费 E-0317 契约 C1–C4 落地 Skirmish 偏好基址修正＋列表行渲染＋点击选图/双击导航/Backspace 上行＋MapInfoPane 14 帧联动。

## 第 88 轮（2026-12-02，菜单纯消费写码窗 M18——E-0317 契约 C1–C4 全落：Skirmish MapListBox 行渲染·点击/双击/Backspace 导航·MapInfoPane 200ms 防抖与 .w3i 联动；纯消费零新 job）

- **任务与开工核**：开工基点 `0524277b`（E-0317 取证提交后）；任务记录 `.zcode/plans/maplist-ui-consume-20261202.md`（契约 C1–C4 与验收 T1–T5 先于改码落笔）；零 REA job、零 War3.exe 启动。
- **落码**：
  - `glue/maplist.rs`：Skirmish 偏好基址勘正 `0x42`（RoC=`0x42`/TFT=`0x43`，保留 `0x44` LMCreate / `0x46` BNCreate）、`autoload_or_fallback`（`FUN_6f29b820`）、`has_valid_map_selection`（`FUN_6f292200`）、`dir_up`（`FUN_6f292190`）、`reload_current`（`..` type=6）、`double_click_action`（`0x6f296760` 跳表 0..6）；
  - `glue/mapinfo.rs`（新）：7 项行图标表、五色 ARGB、`row_avail_text_width_ui`/`row_badge_text`/`row_effective_text_color`/`hit_test_row`、`MapInfoPaneState`（200ms 防抖：安静期首点立载、200ms 内连点防抖抑至 +201ms）＋`parse_map_info_from_w3i_bytes`（复用 `mapload::w3i::parse_w3i_info`）与 `UNKNOWNMAP_*`×5 回退；
  - `render/frameui/{widgets.rs,../frameui.rs,../mod.rs}`：`MapListRowOverlay`＋`MapInfoIconOverlay` 接入 `WidgetRenderOverlay`／`emit_overlays`；
  - `menuflow/{maplist,runtime,mouse,window}.rs`：屏 5 `MapListContainer` 左键行点选／双击进入子目录／双击文件 Play（`dispatch_case(5, 0xb, 8)`）、Backspace 目录上行、`pump_case_timers` 推进 MapInfoPane 防抖、`refresh()` 叠加渲染与 `fontraster` 文本发射。
- **验证**：`menu_maplist_ui_e0317` **5/5**、`menu_maplist_e0316` 5/5、`menuflow::tests` **30/30**（含 `skirmish_maplist_ui_click_descend_backspace_and_dblclick_play`）、`menu_options_widgets_e0315` 6/6、`menu_nav_e0270_e0271` 9/9、`glue_cases_skirmish_e0229` 16/16、`game_client_menu` 11/11、`menu_all_screens_seq_e0306` 5/5、`menu_timer_wallclock_e0270` 5/5、`evidence_index_format` 5/5；`cargo check --workspace --all-targets`＋`--features fontraster` EXIT=0；`./war3rs.ps1 build` EXIT=0（release 34.07s）。
- **登记**：`docs/evidence/e0317.md` 消费注记一、`docs/EVIDENCE.md` E-0317 行（已落码）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：单人主干下一面——Campaign/CustomCampaign/LoadSaved/ViewReplay 文件列表与战役选择取证（S4）或 Skirmish `TeamSetup`/`CPlayerSlot` 槽位联动取证。

## 第 89 轮（2026-12-02，菜单纯取证窗 S4——E-0320 单人四子页共享列表与战役选择全链；零桥＋Unicorn 真字节 33/33 PASS）

- **任务与开工核**：第二站「单人游戏主干」S4 纯取证窗（M19 前置面）；基点 `e8ad6ccf`；零 REA job、零 `crates/` 行为码、零 War3.exe 启动/attach；任务记录 `.zcode/plans/sp-pages-ev-20261202.md`。
- **核心取证与闭环**：
  - **闭 E-0243 未决③**：`FUN_6f2910d0` 四模式目录根表（0=`Maps\`、1=`FUN_6f2a2070` 三分支 `Save\Multiplayer\`/`Save\<Profile>\`/`Save\WorldEdit\`、2=`Replay\`、3=`Campaigns\`、`>3` 早退）＋`FUN_6f29e5b0` 写 `+0x658/+0x244/+0x348`、清 `+0x44c`、复位状态；`CMapList` ctor 设 `+0x65c=0x4f` 禁写偏好；
  - **三文件列表屏统一接线**：CustomCampaign(6, mode=3)／LoadSaved(14, mode=1)／ViewReplay(13, mode=2) 全锚 `FileListFrame`、全注册 `type 6→case 2`／`type 8→case 0`、全在 `count>1` 时自动选下标 1；
  - **闭 E-0243 未决②**：CampaignMenu(7) `DifficultySelect` 为直绑 `CPopupMenu`（2 项 `NORMAL`/`HARD`；档案难度 `2→1 HARD`，其余 `0 NORMAL`）；`CampaignListBox` 尺寸 `0.28f×0.375f`、RIGHT→RIGHT 偏移 `(-0.01f, +0.0125f)`、type 6→case 2。
- **验证**：`evidence/parsers/probe_e0320_sp_pages_emu.py`（sha256 `c4051cc6…68b30ef`）→ `evidence/summaries/e0320-sp-pages-emu.txt`（sha256 `1949944d…3bdede`）**33/33 PASS** 双跑同哈希；`evidence_index_format` 5/5 绿。
- **登记**：`docs/evidence/e0320.md`（契约 C1–C3 定稿）、`docs/EVIDENCE.md`（317→318，E-0320 新行）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：纯消费写码窗 M19——消费 E-0320 契约 C1–C3 落地单人四子页（CustomCampaign 6／Campaign 7／ViewReplay 13／LoadSaved 14）运行态、文件列表渲染/点选/OK 与 Campaign 难度控件。

## 第 90 轮（2026-12-02，菜单纯消费写码窗 M19——E-0320 契约 C1–C3 全落：单人四子页 CustomCampaign/ViewReplay/LoadSaved 统一 FileListFrame 列表＋Campaign 难度状态机；纯消费零新 job）

- **任务与开工核**：开工基点 `406c2251`（E-0320 取证提交后）；任务记录 `.zcode/plans/sp-pages-consume-20261202.md`（契约 C1–C3 与验收 T1–T5 先于改码落笔）；零 REA job、零 War3.exe 启动。
- **落码**：
  - `glue/maplist.rs`：`FILE_LIST_CONTAINER_FRAME`、`mode_root_dir`（四模式＋Save 三分支）、`init_mode`（`pref_id=0x4f` 禁写偏好）、`load_mode_root`（`count>1` 自动选下标 1）、`CampaignMenuState`（`NORMAL`/`HARD` 2 项＋档案难度 `2→1`＋`CampaignListBox` 四常量）；
  - `menuflow/maplist.rs`：`SkirmishMapListState` 泛化 `screen_id`/`container_frame`/`ok_case`＋`new_file_list`/`load_from_root`，并切用 E-0315 自适应文本布局解算容器矩形（修复 `CustomCampaignMenu` `FileListFrame` 锚定无显式尺寸 TEXT 时的丢解）；
  - `menuflow/{assemble,runtime,mouse,window}.rs`：挂入屏 6/13/14 文件列表与屏 7 `campaign_state`，屏 5/6/13/14 共享懒装载、行渲染叠加、`fontraster` 文本发射、点选/双击目录/双击文件派发 `ok_case`（屏 5=`0xb`、屏 6/13/14=`0`）及 Backspace 目录上行。
- **验证**：新套件 `menu_sp_pages_e0320` **4/4**、`menuflow::tests` **31/31**（含 `single_player_four_subpages_filelists_and_campaign_difficulty`）、`menu_maplist_ui_e0317` 5/5、`menu_maplist_e0316` 5/5、`menu_options_widgets_e0315` 6/6、`menu_nav_e0270_e0271` 9/9、`glue_cases_skirmish_e0229` 16/16、`game_client_menu` 11/11、`menu_all_screens_seq_e0306` 5/5、`menu_timer_wallclock_e0270` 5/5、`evidence_index_format` 5/5；`cargo check --workspace --all-targets`＋`--features fontraster` EXIT=0；`./war3rs.ps1 build` EXIT=0（release 31.26s）。
- **登记**：`docs/evidence/e0320.md` 消费注记一、`docs/EVIDENCE.md` E-0320 行（已落码）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：单人主干全页（Options 3 / SinglePlayer 4 / Skirmish 5 / CustomCampaign 6 / Campaign 7 / ViewReplay 13 / LoadSaved 14）均已接入交互与渲染骨架；下一刀可选 Skirmish `TeamSetup`/`PlayerSlot`＋`AdvancedOptionsPane` 槽位交互联动（消费既有 E-0277）或 `Campaign` 战役清单/任务列表深化取证（S5）。

## 第 91 轮（2026-12-02，菜单纯取证窗 S5——E-0321 Skirmish 深层三子面板全链：AdvOpt 切换与默认旗标/9B 槽带与观战门/WorldEditData 查表与小地图预览；零桥＋Unicorn 真字节 30/30 PASS）

- **任务与开工核**：第二站「单人游戏主干」S5 纯取证窗（M20 消费刀前置面）；基点 `083da78e`；零 REA job、零 `crates/` 行为码、零 War3.exe 启动/attach；任务记录 `.zcode/plans/skirmish-deep-ev-20261202.md`。
- **核心取证、闭环与勘正**：
  - **Q1 `CSkirmish` 面板切换＋`CAdvancedOptionsPane`（闭 E-0243 未决①完整表；勘正 E-0229⑤）**：`FUN_6f2e94c0(panel_id)`（构造尾 `[+0x440]=0` MapInfoPanel；case 9 `AdvancedOptionsButton` 传 `0` 切回 MapInfoPanel、case 10 `MapInfoButton` 传 `1` 切到 AdvancedOptionsPanel；淡出 tag 7 → case 7 → case 4 淡入 tag 6 → case 6）；`CAdvancedOptionsPane::slot55`（`0x6f2b7180`）7 对控件精确表、`FUN_6f2b4730` 七对使能开关（Skirmish 禁用 3 `RandomRaces` 与 5 `Observers`）、默认旗标 **`0x648`**（`FUN_6f2e5de0`=`LockTeams|TeamsTogether|MapVisibility=Default`）；勘正 E-0229⑤（`+0x198=ObserversMenu`、`+0x19c=MapVisibilityMenu`）。
  - **Q2 `CTeamSetup`/`CPlayerSlot` 9B 槽记录带＋10 帧名＋观战门（闭 E-0277 未决③④；精化 E-0277②）**：`FUN_6f290c90` 10 帧名；`FUN_6f29a690` 9B 槽记录带逐字段 `[player_id, download%, status, is_computer, team, color, race, ai_diff, handicap]`，特值 `team==0x0c` 走 `OBSERVER`/`REFEREE` 清隐三连；精化 E-0277② 三 setter 角色（`6f29c5d0`=DownloadValue、`6f29c260`=Color、`6f29d1c0`=Team）及残障档 `[60,69]→4, <60→5`；`FUN_6f29eac0` 观战门下拉构造。
  - **Q3 `WorldEditData` 配置查表＋`MinimapImage` 预览优先级（闭 E-0317 未决①；登记 M18 手写表勘误）**：`0x6fb6a310..0x6fb6a4d0` 56 项配置表中运行态（`flag=1`）恰 3 档：`UI\MiscData.txt`、`UI\WorldEditData.txt`、`UI\WorldEditGameStrings.txt`；`FUN_6f701fe0`/`FUN_6f702230` 查 `[MapSizes]`/`[TileSets]` 并经 `FUN_6f7002c0` 展开 `WESTRING_*`；登记 M18 手写 `map_size_label`/`tileset_label` 待 M20 替换为真实 MPQ 配置表解析；`FUN_6f294f60`/`FUN_6f76e450`/`FUN_6f6e90d0`/`FUN_6f29c760` 预览优先级：`flags&1` 隐藏或失败落 `UI\Widgets\Glues\Minimap-Unknown.blp`，否则 `war3mapPreview.tga` > `war3mapMap.tga`（+`war3map.mmp`）。
- **验证**：`evidence/parsers/probe_e0321_skirmish_deep_emu.py`（sha256 `0fe2d67f…7fd4af4`）→ `evidence/summaries/e0321-skirmish-deep-emu.txt`（sha256 `e37d9cde…dda49da`）**30/30 PASS** 双跑同哈希；`evidence_index_format` 5/5 绿。
- **登记**：`docs/evidence/e0321.md`（契约 C1–C4 定稿）、`docs/EVIDENCE.md`（318→319，E-0321 新行）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：纯消费写码窗 M20——消费 E-0321 契约 C1–C4 落地 `AdvancedOptionsPane` 切换/控件状态机、`TeamSetup` 9B 槽记录带解码与 setter 精化、`WorldEditData.txt`/`WorldEditGameStrings.txt` 真实配置表替换 M18 手写表、及 `MinimapImage` 预览解析与叠层渲染。

## 第 92 轮（2026-12-02，菜单纯消费写码窗 M20——E-0321 契约 C1–C4 全落：AdvOpt 切换与 0x648 默认旗标/9B 槽记录带与观战门/WorldEditData 真实配置表替换手写表/MinimapImage 优先级；纯消费零新 job）

- **任务与开工核**：开工基点 `1816dfb3`（E-0321 取证提交后）；任务记录 `.zcode/plans/skirmish-deep-consume-20261202.md`（契约 C1–C4 与验收 T1–T5 先于改码落笔）；零 REA job、零 War3.exe 启动。
- **落码**：
  - `glue/mapinfo.rs`：新增 `WorldEditLookupTable::parse` 解析生效 MPQ 链 `UI\WorldEditData.txt`（`[MapSizes]`/`[TileSets]`）与 `UI\WorldEditGameStrings.txt`（`WESTRING_*` 展开），彻底移除 M18 手写近似表；新增 `MinimapPreviewSource` / `resolve_minimap_preview` / `MINIMAP_UNKNOWN_TEX`；
  - `glue/teamsetup.rs`：新增 `SkirmishPanelMode`、`ADV_OPT_PAIRS`、`ADV_OPT_DEFAULT_FLAGS (0x648)`、`AdvancedOptionsState`（Skirmish 禁用 3/5、`pack_flags` 精确复现 `FUN_6f2c1510`）、`PS_TEN_FRAME_NAMES`、`SlotRecord9B`（9B 槽记录带逐字段与 `team==0x0c` 观战哨兵）、三 setter 精化与 `team_popup_entries`；
  - `menuflow/{maplist,assemble,runtime}.rs`＋`menuflow.rs`：装配期读真实 `UI\WorldEditData.txt`＋`UI\WorldEditGameStrings.txt` 喂入 4 文件列表屏、初始化并驱动 Skirmish case 9/10 面板显隐切换、`LOAD-REQUEST` 透传 `adv_flags`、发射 `Minimap-Unknown.blp` 叠层；`menu_maplist_ui_e0317.rs` 同步改传 `WorldEditLookupTable`。
- **验证**：新套件 `menu_skirmish_deep_e0321` **4/4**、`menuflow::tests` **32/32**（含 `skirmish_deep_panels_worldedit_table_and_adv_options`）、`glue::teamsetup::tests` **10/10**、`menu_maplist_ui_e0317` 5/5、`menu_sp_pages_e0320` 4/4、`menu_maplist_e0316` 5/5、`menu_de_consume_e0277` 6/6、`menu_options_widgets_e0315` 6/6、`menu_nav_e0270_e0271` 9/9、`glue_cases_skirmish_e0229` 16/16、`game_client_menu` 11/11、`menu_all_screens_seq_e0306` 5/5、`menu_timer_wallclock_e0270` 5/5、`evidence_index_format` 5/5；`cargo check --workspace --lib --bins`＋`--features fontraster` EXIT=0；`./war3rs.ps1 build` EXIT=0（release 32.93s）。（注：并行对局窗在途 `tests/battle_fx_env_e0313.rs` 暂未编译，不属本窗范围。）
- **登记**：`docs/evidence/e0321.md` 消费注记一、`docs/EVIDENCE.md` E-0321 行（已落码）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：`Campaign` 屏 7 战役进度（`Campaigns.w3v` / `CampaignListBox` 任务解锁与点击进图）或列表滚轮/滚动条运行期接线＋`war3mapPreview.tga`/`war3mapMap.blp` 地图小地图纹理实时解码（S6 取证或消费）。

## 第 93 轮（2026-12-02，菜单纯取证窗 S6——E-0322 Campaign 战役表/64 位解锁位/难度回写、CustomCampaign `.w3f` 信息面板与 `CListBoxWar3` 滚轮滚动全链；零桥＋Unicorn 真字节 37/37 PASS）

- **任务与开工核**：第二站「单人游戏主干」S6 纯取证窗（M21 消费刀前置面）；基点 `c8f00aa4`；零 REA job、零 `crates/` 行为码、零 War3.exe 启动/attach；任务记录 `.zcode/plans/campaign-scroll-ev-20261202.md`。
- **核心取证、闭环与勘正**：
  - **Q1 Campaign 战役表装载、64 位解锁位与两级列表填充（闭 E-0191 未决深层、闭 E-0320 未决①）**：勘正 `+0x408` 战役配置装载源为 `UI\War3Skins.txt` `"CampaignFile_V%d"`（`V0=UI\CampaignStrings.txt`、`V1=UI\CampaignStrings_exp.txt`，MPQ 无 `CampaignInfo.txt`）；`FUN_6f2b0110`/`FUN_6f2b0070` 跳过 `[Index] CampaignList` 空串按紧凑下标存取（勘正 `FUN_6f2b0070` 为节名反查非背景路径）；完整 64 位战役存档位掩码（`bits 0..58` 任务解锁、`bit 59` Mission0 自动启动、`bit 60` OpenCinematic 已播、`bit 61` EndCinematic 列表可见、`bit 62` OpenCinematic 列表可见、`bit 63` 战役解锁）与新档案初值 `FUN_6f2199e0`（`DefaultOpen!=0 → 0xC8000000_00000001`、`==0 → 0x08000000_00000000`、`ShowScreen=0`/`TutorialCleared=0`/`Difficulty=1`）；存档节名 `FUN_6f215470`（`"Campaign"`/`"Campaign1"`）；`FUN_6f2eac70`/`FUN_6f2eb500` 两级填充（含 `Mission%d` 第 4 值自动解锁与 `.mdl/.mdx` 判 `type=4`）。
  - **Q2 Campaign 难度读写回写与 3D 背景路径**：`FUN_6f2c09e0`（`DAT_6fbe5388` 自定义战役路径门 vs 官方战役 `DifficultySelect +0x3f0→+0x1f0` `{0,1,2}→{1,2,3}` 回写 `"Difficulty"`）；`FUN_6f2ce650` Background 键经 `"%s_V%d"` 查 `UI\War3Skins.txt` 映射 TFT 四战役 3D 模型路径与雾/环境音 6 键。
  - **Q3 CustomCampaign `.w3f` 二进制格式与 `CampaignInfoPane`（闭 E-0320 未决② `.w3f` 面）**：`FUN_6f706cb0` 全字段精确偏移（`version ∈ {0,1}`、`>1` 拒、4 定长串、`flags` bit0 可变难度/bit2 嵌套地图预览、`v1` 雾参数 6 项、`CampaignScreenButton` 0x1ccB 数组与地图表 0x220B）；case 2 `FUN_6f2db540`：`AuthIcon` RSA 校验 `1→Icon-Map-Blizzard.blp` 否则 `Icon-Map-Authenticated.blp`，`flags&1` 显 `"VARIABLE"`＋显 `DifficultyPanel`＋置 `DifficultySelect=1`。
  - **Q4 `CListBoxWar3` 反向滚动条与滚轮输入全链**：`vt[3]=0x6f296640` 跳表 `0x6f2966b0`（`ev.type=5 → vt[19]=0x6f297b00`）；反向值域（顶=`max=total-visible`、底=`0`、`step=1.0f`、`first_visible = max - cur`）；滚轮 `delta>0` 上滚加 step、`<=0` 下滚减 step 并经 `FUN_6f0ab3b0` 钳制；`FUN_6f29b710` 选中行对齐与 `FUN_6f29b7a0` 末项置底。
- **验证**：`evidence/parsers/probe_e0322_campaign_scroll_emu.py`（sha256 `c9a901bb…e8e9`）→ `evidence/summaries/e0322-campaign-scroll-emu.txt`（sha256 `37a94e54…ae378`）**37/37 PASS** 双跑同哈希；`evidence_index_format` 5/5 绿。
- **登记**：`docs/evidence/e0322.md`（契约 C1–C4 定稿）、`docs/EVIDENCE.md`（319→320，E-0322 新行）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：纯消费写码窗 M21——消费 E-0322 契约 C1–C4 落地 Campaign 屏 7 战役表/64 位解锁位/难度回写与 3D 背景路径解析、CustomCampaign 屏 6 `.w3f` 解析与 `CampaignInfoPane`、以及四文件列表屏 `CListBoxWar3` 反向滚动条与滚轮运行态接线。

## 第 94 轮（2026-12-02，菜单纯消费写码窗 M21——E-0322 契约 C1–C4 全落：Campaign 屏 7 战役表/64 位解锁位/难度回写与 3D 背景、CustomCampaign 屏 6 `.w3f` 信息面板、`CListBoxWar3` 反向滚动条与滚轮全链；纯消费零新 job）

- **任务与开工核**：开工基点 `83c58f6d`（E-0322 S6 取证提交后）；任务记录 `.zcode/plans/campaign-scroll-consume-20261202.md`（契约 C1–C4 与验收矩阵 T1–T5 先于改码锁死）；纯消费已登记证据，零新取证、零 REA job、零 War3.exe 启动。
- **落码**：
  - `glue/campaign.rs`（C1）：`War3SkinsLookup::parse`（`UI\War3Skins.txt` → `CampaignFile_V0`/`V1` 与 `<Background>_V<ver>`）、`CampaignCatalog::parse`（真 MPQ `CampaignStrings*.txt` 含空串分隔符与紧凑索引 `FUN_6f2b0110`/`FUN_6f2b0070` 忽略大小写反查、`DefaultOpen`、`Mission%d` 第 4 值自动解锁与 `.mdl/.mdx` 判 `type=4`、雾与环境音 6 键）、`CampaignProgress`（`FUN_6f2199e0` 初值 `0xC8000000_00000001`/`0x08000000_00000000`、64 位全读写、`Campaign`/`Campaign1` 节名、`FUN_6f2c09e0` 官方 `{0,1,2}→{1,2,3}` 回写与自定义战役门、`TutorialCleared`）、`build_campaign_select_items`/`build_mission_select_items`。
  - `glue/w3f.rs`（C2）：`parse_w3f_bytes`（精确复现 `FUN_6f706cb0` v0/v1/v2 拒、4 串、`flags` bit0/bit2、v1 雾 6 项、按钮与地图数组）＋`CampaignInfoDisplay::from_w3f`（`FUN_6f2db540`：`AuthIcon` Blizzard vs Authenticated、`flags&1` `"VARIABLE"`+`DifficultyPanel` 显示+`DifficultySelect=1`、`flags&4` 小地图预览分支）。
  - `glue/scroll.rs`（C3）：`ListScrollState`（精确复现 `FUN_6f291b10` 反向值域 `first_visible = max - cur`、`FUN_6f297b00` 滚轮 `delta>0` 上滚/`<=0` 下滚与 `FUN_6f0ab3b0` 钳制、槽 71 `total > visible` 显隐与 `max` 联动、`FUN_6f29b710` 选中行对齐、`FUN_6f29b7a0` 末项置底）。
  - `menuflow/{campaign,assemble,runtime,maplist,mouse}.rs`（C2/C3/C4 桥接）：装配期从生效 MPQ 链初始化 `CampaignRuntimeState` 并解析 3D 背景路径；屏 5/6/13/14 `SkirmishMapListState` 与屏 7 `CampaignRuntimeState` 全接 `ListScrollState` 与 `menuflow::mouse::feed_wheel` 滚轮路由；屏 6 选中 `.w3n` 自动解析 `.w3f`、同步 `DifficultyPanel` 可见位并在 `CampaignInfoPane` 发射认证与小地图叠层。
- **验证**：新套件 `menu_campaign_scroll_e0322` **5/5**（T1–T5）、新增 lib 单测 **3/3**（含 `MenuRuntime::assemble`+`feed_wheel` 端到端）、同域菜单＋索引回归 12 套件 **81/81**、`--features fontraster --test game_client_menu` **13/13**；`cargo check --workspace --lib --bins`＋`--all-targets`＋`--features war3/fontraster` 全 EXIT=0（M21 新增代码 0 warning）；`./war3rs.ps1 build` EXIT=0（release 37.14s）。
- **登记**：`docs/evidence/e0322.md` 消费注记一、`docs/EVIDENCE.md` E-0322 行（已落码）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：单人主干余项（`Campaigns.w3p` 存档盘 I/O、`CustomCampaign` OK 进屏 7 自定义战役模式、`LoadSaved` `.w3z` / `ViewReplay` `.w3g` 元数据直读、或小地图 `war3mapPreview.tga`/`war3mapMap.blp` 实时纹理渲染）。

## 第 95 轮（2026-12-03，菜单纯取证窗 S7-EV——单人菜单收官五项尾项闭合：E-0329 契约 C1–C5；零 `crates/` 行为码、零 REA job）

- **任务与开工核**：开工基点 `fbb9a143`（`War3.exe` `487622df…5e0f2`、`Game.dll` `e04d1716…0c3a`）；任务记录 `.zcode/plans/menu-sp-closure-ev-20261203.md`；纯取证窗零 `crates/` 修改、零 REA job、零 War3.exe 启动。
- **取证闭合（E-0329 契约 C1–C5）**：
  - **C1（Q1 `Campaigns.w3p`，闭 E-0322 未决①）**：实证为纯文本 `CProfile` INI（`fopen("wt")` 无加密压缩）；64 位解锁掩码经 `FUN_6f18b3c0` 以有符号 `%I64d` 写出（`0xC8000000_00000001` → `"-4035225266123964415"`）、`FUN_6f18b0b0` 经 `Storm.dll!#577`（`_atoi64`）读回；含逗号自动加双引号；与 `Campaigns.w3v` 游戏缓存独立。
  - **C2（Q2 `CustomCampaign` 进屏 7，闭 E-0322 未决②）**：`FUN_6f2d9fd0` 空选弹 `NETERROR_NOCAMPAIGNSELECTED`，选中写 `DAT_6fbe5388` 与 `[0x6fb69018]=-3` 切屏 7；`FUN_6f2eae90` 按 `unlocked || (visible & 1)` 从 `.w3f` 构造任务列表；进度归属键 `"%s_%s"`（`profile_name` + `_` + `w3n_stem`）；Cancel 经 `case 0x15` 按 `(DAT_6fbe5388[0] != 0) * 2 + 4` 分叉返屏 6 / 屏 4。
  - **C3（Q3 `LoadSaved`/`ViewReplay` 填 `MapInfoPane`，闭 E-0320 未决②＋E-0322 未决③）**：`ViewReplay` case 2 (`FUN_6f2dc0a0`) 读 `.w3g` 传地图路径给 `MapInfoPane::SetMapPath (FUN_6f2e74c0)` 并写玩家数 `"%d"` 到 `NumPlayersValue (+0x2f8)`；`LoadSaved` case 2 (`FUN_6f2dbb90`) 经 `CSaveGame (FUN_6f22fb40)` 读 `.w3z` 传摘要 (`FUN_6f2e4ff0`)、地图路径与 6×u32 版本字段。
  - **C4（Q4 `war3map.mmp` 光栅叠加，闭 E-0321 未决①）**：`u32 version`（忽略）+ `i32 count` + `count × 16B {u32 icon_type, i32 x, i32 y, u32 bgra}`；`WorldEditArt` 5 键 `16×16` 图标；`color != 0xFFFFFFFF` 时 `(icon * color) / 255`；`clamp(coord - 8, 0, dim)`；严格 `f32` BGRA Alpha 混合且目标 alpha 不变（12 组真字节像素向量逐字节一致）。
  - **C5（Q5 `CPlayerSlot` 5 组控件权限矩阵，闭 E-0321 未决②）**：`FUN_6f282960` 5 项跳表 `0x6f282a98` 全部受 `allow_edit ([this+0x0C] != 0)` 总门控，Unicorn 1,600/1,600 穷举逐位一致。
- **验证**：`probe_e0329_menu_sp_closure_static.py` **19/19 PASS**（双跑同 SHA-256 `dffd5ac9…f87a107`）；`probe_e0329_menu_sp_closure_emu.py` **22/22 PASS**（双跑同 SHA-256 `24e4502d…d5639df`）；`evidence_index_format` **5/5 PASS**。
- **登记**：`docs/evidence/e0329.md`、`docs/EVIDENCE.md`（E-0329 新行）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：纯消费写码窗 M22——消费 E-0329 契约 C1–C5 完成单人菜单全闭环。

## 第 96 轮（2026-12-03，菜单纯消费写码窗 M22-W——单人菜单收官五项尾项 E-0329 契约 C1–C5 全落：w3p INI / CustomCampaign 进屏 7 与 Cancel 分叉 / w3z·w3g 元数据直读 / war3map.mmp 光栅叠加 / CPlayerSlot 权限矩阵；纯消费零新 job）

- **任务与开工核**：开工基点 `ed025d1b`（已含 S7-EV `43403eba` E-0329）；任务记录 `.zcode/plans/menu-sp-closure-consume-20261203.md`（契约 C1–C5 与验收矩阵 T0–T5 先于改码锁死）；纯消费已登记证据，零 REA job、零 War3.exe 启动、严避并行对局线与世界渲染在途文件。
- **落码**：
  - **C1（`glue/campaign_profile.rs`＋`glue/campaign.rs`）**：`CampaignProfileIni` 纯文本 INI 序列化/反序列化（`[Section]\nKey=Value\n`、含逗号自动双引号包裹、无加密压缩、`PROFILE_NEEDDISKSPACE` 磁盘门、64 位有符号十进制 `%I64d` 写出与 `_atoi64` 还原往返，`0xC8000000_00000001 → "-4035225266123964415"` / `0x08000000_00000000 → "576460752303423488"`）、`Save\Profile%d\Campaigns.w3p` 1..=99999 空位扫描（与 `Campaigns.w3v` 独立）及整档案与 `CampaignProgress` 双向往返。
  - **C2（`glue/campaign.rs`＋`glue/screenmgr.rs`＋`glue/screenmgr/route.rs`＋`menuflow/campaign.rs`＋`menuflow/runtime.rs`）**：`GlueMgr::set_custom_campaign_path`（复现 `FUN_6f2e5d40` 写 `DAT_6fbe5388` 与 `[0x6fb69018] = 0xFFFFFFFD`，`None` 不改哨兵）、`route_case(7, 0x15)` Cancel 分叉 `(DAT_6fbe5388[0] != 0) * 2 + 4`（自定义返屏 6／官方返屏 4）、屏 6 OK 空选弹 `NETERROR_NOCAMPAIGNSELECTED`（选中有效但 `.w3f` 读不出时不弹空选窗）、选 `.w3n` 按 `"%s_%s"` 查/建进度并按 `unlocked || (visible & 1)` 构造 `type=1` 任务列表切入屏 7（显 `MissionSelectFrame` 隐 `CampaignSelectFrame`）。
  - **C3（`glue/sp_meta.rs`＋`glue/mapinfo.rs`＋`menuflow/maplist.rs`）**：`extract_w3g_metadata`（复用 `replay::parse`＋`decode_w3g_stat_string` 解 0x10 游戏设置块与 0x16 玩家数）与 `extract_w3z_metadata`（复用 `save::read_savegame` 解摘要、地图路径与 6×u32 版本字段）；精化 `MapInfoPaneState::set_map_path`（cap `0x104-1`、脏标与 200ms 时间戳）并接入屏 13/14 选中联动与无效选中清空。
  - **C4（`glue/mmp.rs`＋`glue/mapinfo.rs`）**：`parse_mmp_bytes`（忽略 version、读 count 与 16B 记录）、`WorldEditArt` 5 键表、`tint_bgra_u32`（`(icon*color)/255`）与 `overlay_mmp_icons_bgra`（`clamp(coord-8,0,dim)`＋严格 IEEE-754 `f32` 向零截断 BGRA Alpha 混合且保留 `dst.A`）。
  - **C5（`glue/slot_perm.rs`＋`glue/teamsetup.rs`）**：`player_slot_control_enabled`（`FUN_6f282960` 5 组布尔公式）与 `player_slot_control_mask`（叠加外层 `[CPlayerSlot+0x190]` 门）。
- **验证（聚焦口径，全量 `war3rs.ps1 test` 未跑）**：新套件 `menu_sp_closure_e0329` **6/6**（T0 摘要 SHA-256 锚、T1–T3 业务全链、T4 12 组像素向量 SHA-256 逐字节一致、T5 1,600 组权限矩阵逐位一致）；lib 单测 `campaign_profile` **2/2**、`menuflow::` **45/45**、`glue::teamsetup::tests` **10/10**；同域 14 套件 **92/92**；`--features war3/fontraster --test game_client_menu` **13/13**；`cargo check --workspace --all-targets`＋`-p war3 --features fontraster --lib --bins` EXIT=0；`./war3rs.ps1 build` EXIT=0（release 39.43s）。
- **登记**：`docs/evidence/e0329.md` 消费注记一、`docs/EVIDENCE.md` E-0329 行（已落码）、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：单人菜单主干已全链闭合；后续按优先级转入他机真机像素验收或 P3 联机/其他轨道任务。







## 第 97 轮（2026-12-03，菜单写码窗——局域网真网络刀：E-0325 增补一取证＋C6–C8 全落＋屏 8/11 交互缺陷修复；零 REA job）

- **任务与开工核**：奉用户令两段推进（「都不能创建地图和加入游戏啊」屏障修复 →「继续」真网络取证与落码）；基点 `5635c6cb` 前工作树；`Game.dll` sha256 `e04d1716…0c3a` 核吻合；任务记录 `.zcode/plans/lan-net-e0325-20261203.md`；零 REA job、零 War3.exe 启动/attach。
- **取证（E-0325 增补一，零桥 PE32+Capstone 真字节 32/32 PASS 双跑同哈希 `1cd7c323…2d5dc4ed`）**：`NetProviderLTCP` 工厂 `0x6f84ab40`（`0x6bc`B，`NetProviderLTCP.cpp`）＋40 槽 vtable `0x6fa67654`；UDP `6112=0x17e0` 绑定 `vt[3]=0x6f84a960` 与接收回调 `0x6f84a720`（魔数 `0xF7`、最大载荷 `0xffb`、总长校验）；5 分支跳表 `0x6f84b400/0x6f84b484`（`0x2f..0x33`）；UDP 五包逐字段（`0x2F` 搜索/`0x30` 房信息+`GameInfoBlock 0x6f83f3e0`/`0x31` 建房/`0x32` 刷新/`0x33` 撤房）与 `5000ms=0x1388` 广告刷新定时；TCP 15 包（`0x01 PING/0x04 SLOTINFOJOIN/0x05 REJECTJOIN/0x06 PLAYERINFO/0x07 PLAYERLEFT/0x09 SLOTINFO/0x0A/0x0B COUNTDOWN/0x0F CHAT_FROM_HOST/0x1E REQJOIN/0x21 LEAVEGAME/0x28 CHAT_TO_HOST/0x3D MAPCHECK/0x42 MAPSIZE/0x46 PONG`）与四公共子块（`0x6f83f530` 玩家身份/`0x6f83eb10` 16B sockaddr/`0x6f83f5a0` 20B SHA-1/`0x6f866690` 聊天头）。
- **屏障修复刀（用户报障根因链，三处）**：①`vk_of` 导航早退门截死编辑键（屏 8 玩家名打不了字→空名门拦死创建/加入）——修 `edit_engine_key_of` 前置分发＋IME Commit 接入＋`set_ime_allowed`；②`DialogWar3` 弹窗鼠标全拦＋无文字渲染——修 `try_click_war3_dialog` 按钮命中关闭＋弹窗层 fontraster 文案/按钮文字发射；③`feed_wheel` 漏屏 9/10——补接。
- **落码（C6–C8）**：`glue/w3gs.rs`（协议编解码单源，单测 7/7）＋`menuflow/lan_net.rs`（`LanNetworkHost` 四态机：UDP 广播找房去重键 `(host_counter, game_name)`、TCP `6112..+8` 顺延建房、5s 刷新、`0x1E` 分座、`0x09` 槽位/`0x0F` 聊天/`0x13` 种族/`0x0A+0x0B` 开始/退房 `0x07+0x33` 同步）＋四屏联动（进屏 8 自动 Discovery、每帧 `pump_lan_net`、`LanChatroomState` 多人态三字段与四方法、聊天/Join/Start 网络路径）。
- **验证**：`glue::` 183/183、`menuflow::` 50/50（含 `lan_net` 双实例真 socket 回环 e2e 2/2 全链）、9 套菜单回归 44/44 全绿、`cargo check --workspace --all-targets` 零错误、rustfmt 全绿；`package-milestone` 双跑 REPRO match（`11d1b3e1…5c2dce42`）。
- **登记**：`docs/evidence/e0325.md` 增补一＋消费注记、`docs/EVIDENCE.md` E-0325 行增补列、本节、任务记录。
- **下一入口**：真机双实例联机验收（他机或本机双开）；对局内锁步帧同步（`0x0c/0x1c/0x26/0x27`）与地图分片下载取证（归对局联机面）；屏 11 房主槽管理面多人权矩阵。

## 第 98 轮（2026-12-03，LAN 对局内纯取证窗：E-0325 增补二——装载就绪转场/地图分片传输/锁步帧同步/掉线卡顿全链；零码零 REA job）

- **任务与开工核**：E-0325 增补二纯取证窗（零桥 PE32+Capstone+`uc_emu32` 真字节；零 REA job 可走、零 War3.exe 启动/attach、零 `crates/` 行为码）；基点 `HEAD = 7271d848`（`origin/main = 5635c6cb`），`Game.dll` sha256 `e04d1716…0c3a` 核吻合；任务记录 `.zcode/plans/lan-ingame-ev-20261203.md`；认领块先登记于 `docs/evidence/e0325.md`（增补二认领节）再开工。查库复引（不重证）：E-0109/E-0200（CNetMessage 9/CNetCommand 77/CNetEvent 51 全谱）、E-0210（命令泵 68 分支/发送带）、E-0219（记录外层/泵批次）、E-0231（CNetSession 状态机/时钟泵/出站冲刷）、E-0271（Maps\Download 回调对）。
- **取证产出（探针双跑同哈希）**：静态 `probe_e0325_w3gs_ingame_static.py` **52/52**（`b9c1b224…7819`）＋emu `probe_e0325_w3gs_ingame_emu.py` **6/6**（`fad696a2…32c6f1`；CRC32 整函数 4 向量＋4 个中段真指令窗口：回合 gap/op 选择、MAPSIZE 进度算式、批量泵等待式、0x26 总长式）。三张 TCP 收包跳表全解（Client_cb1 `0x6f85e440` 13 包/Client_cb2 `0x6f860ff0` 37 包/Router_cb `0x6f871f70` 35 包）＋C→H 28 包/H→C 28 包序列化带＋全 `.text` 带外零帧写站负结论。
- **核心定谳**：①就绪链 `0x23`（CNetClient vt[25] `0x6f863cc0`，state6＋旗 0x10000 门）→Router 收（state3＋观察者 0x400000 门）→广播 `0x08 [u8 slot]`（`0x6f86e0f0`）→Client 全员 bit0→state7（`0x6f85c620`）＋倒计时对 `0x0A/0x0B`（`0x6f8755a0`：Client state 5→6）；②地图分片 `0x3D`（8 MiB 门）→`0x42 [file_idx][state][offset]`（state<6 门＋进度 `0→0xFF/5→0xFE/else offset*100/total`，total==0 跳过）→调度器 `0x6f86efb0`（供者池+同队位掩码配对）发 `0x3E/0x3F`→`0x43` 分片（上限 `0x5A2=1442B`、严格顺序、逐片 IEEE CRC32、首波 8 片在途）→`0x44` ACK 滑窗／`0x45` NOT OK 重置→整档 CRC 不符全档重传；③锁步：上行 `0x26`（批量泵 `max(200,(n*1000&0xFFFFFFFF)*0xD1B71759>>42)ms`）→Router 收（≤0x400+尾 CRC32+lag 节点）→回合下发 `0x6f874a10`（op `0x48` 有 pending/`0x0C` 空；gap 只在 0x0C 支 `max(1,now−last)` cap `latency×4`，last==0→latency 怪癖）→Client 收 `0x0C/0x48`（≤0x5ae+CRC16+EMA×8 延迟+64 槽 journal+`0x48` 冲账）→`0x27` ACK（≤0x60 组 memcmp 合并）→到齐归并 `0x6f870250`；节拍=每帧 tick `0x6f86e6b0`（state<6 大厅/==7 保活/==6 回合+lag 看门）＋`[0x6fbf1558]` 延迟重复定时器；④掉线卡顿：`0x21 [u32 reason]`→`[client+0x44]`＋剔除 `0x1B`（空载荷）＋`0x06` relay；保活门 `{30s,10s(对局),30s}`、lag 硬超时 60s、累计 cap 45s、ping 对 `0x29/0x14`、lag 投票 `0x10/0x11`＋CNetClient vt[23]/[24]。
- **契约**：**C9–C12 就绪**（C9=w3gs.rs 地图传输族+IEEE CRC32 单源；C10=lan_net.rs 锁步帧同步；C11=掉线卡顿面；C12=屏 11 Start→对局世界接线，命令面复用 E-0210 wire＋E-0250 tick_exec）；未决①..⑦登记于 `docs/evidence/e0325.md` 增补二节（0x6f870250 归并体逐句/0x40 16B 块/对局内 0x07 通道/lag 投票载荷/0x50/51/旗位业务名/0x26 tick 装填站）。
- **登记**：`docs/evidence/e0325.md` 增补二节＋认领块、`docs/EVIDENCE.md` E-0325 行增补列、`docs/TRACKS.md` TR-GLUE 待取证⑤＋前沿③、对局台账附节、本节、任务记录。
- **下一入口**：LAN 对局内消费写码窗（消费 C9–C12：`glue/w3gs.rs` 扩展＋`menuflow/lan_net.rs` Host/Client 对局内态机＋屏 11 Start 接 world_runtime 命令面；headless 双实例 socket e2e 扩到对局内回合）。

## 第 99 轮（2026-12-03，LAN-INGAME-W 纯消费写码窗——E-0325 增补二 C9–C12 全落：地图分片传输族＋锁步帧同步＋掉线剔除＋屏 11 Start 交接；零 REA job）

- **任务与开工核**：纯消费写码窗；基点 `HEAD = c21d28a2`，`Game.dll` sha256 `e04d1716…0c3a` 核吻合；任务记录 `.zcode/plans/lan-ingame-consume-e0325-20261203.md`；零新 E-ID、零 REA job、零 War3.exe 启动/attach；增补二消费认领块先登记于 `docs/evidence/e0325.md`。
- **落码**：
  - **C9（`glue/w3gs.rs`＋`menuflow/lan_net.rs`）**：op `0x08/0x1B/0x1C/0x23/0x26/0x27/0x29/0x14/0x3E/0x3F/0x41/0x43/0x44/0x45` 编解码；IEEE CRC-32 单源（`0xEDB88320` 表＋`crc32_ieee`＋`crc16_of`）；`send26_len`/`batch_wait_ms`/`map_progress_byte`/`turn_gap_ms`/`keepalive_interval_ms`/`lag_accumulate`；下载 6 态记录（`0x3D`→state1，`0x3F`→4，`0x3E`→2，整档 CRC→5 落盘 `Maps\Download\`）、首波 8 片在途窗口＋`0x44` 滑窗、`0x45` 重置重报、房主直供/客机供者两路调度。
  - **C10（`lan_net.rs`）**：Host 收 `0x26`（≤0x400＋前导 CRC32＋lag 节点）入 pending；单在途回合泵（state6、25ms、pending→`0x48` gap=0 / 空→`0x0C` gap 算式、`[router+0x1ac]` 仅空支写）；Client `0x0C/0x48` 收帧（≤0x5ae＋CRC16＋同 tick 去重＋EMA×8＋64 槽 journal）→`0x27` ACK（≤0x60 组）；到齐归并 `TurnMerged`。
  - **C11**：`0x21`→`0x1B` 剔除＋`0x06` relay；被踢 `Kicked`；`0x1C`→`LeaveReason`；保活门 `{30s,10s,30s}`＋lag 硬超时 60s＋累计 cap 45s＋`0x29/0x14` ping 对；`0x10/0x11` 投票按未决④不结构化。
  - **C12**：Host `0x0A/0x0B`→router_state3→`0x23`→`0x08` 广播→全齐 state6；Client 状态机 5→6→7；回合载荷按 E-0219 泵批次 `[sender][len][cmd_stream]` 解包产出 `TurnActionRecord`（未改 `tick_exec.rs`）；对局内事件走独立 `LanIngameEvent` 通道（`menuflow/runtime.rs` 零改动）。
- **勘正（真字节为准，不占新 E-ID）**：回合下发帧 `len`=总长=8+data（空 0x0C=6B）；`0x26` CRC 为首部 u32；客户机 `0x3D` 后记录置 state1（`0x3E/0x3F` 门）；E5 为长度函数 `6+count+plen`（实呼 plen=8+payload）。
- **验证**：见任务记录回填（`./war3rs.ps1 test` 实际输出为准）。
- **登记**：`docs/evidence/e0325.md` 增补二消费注记、`docs/EVIDENCE.md` E-0325 行、`docs/TRACKS.md`、本节、任务记录。
- **下一入口**：总装窗消费 `LanIngameEvent` 接 `netcmd` 命令泵与对局世界（屏 11 Start→world_runtime）；`0x10/0x11`/`0x40`/`0x50/0x51` 未决面待取证。

## 第 100 轮（2026-12-03，LAN 对版纯消费窗 LAN-PARITY-W——用户回执「局域网截图与原版还差很多」（原版 2559×1440 全屏参考图）：暗色饰框全缺＋静态标签全灭双根因定谳并落刀①②；零 REA job）

- **任务与开工核**：用户令（原版 LAN 屏参考截图＋「与原版还差很多」）；基点 `HEAD = a927d961`（fetch 后与 origin/main 一致，取号 R100 前核对）；`Game.dll` sha256 `e04d1716…0c3a` 核吻合；任务记录 `.zcode/plans/lan-parity-consume-20261203.md`；零 REA job、零 War3.exe 启动/attach（零桥反汇编直读 Game.dll + 产物离屏驱动取帧，均只读）。
- **机械定因（对拍=dist/menu-preview 稳态帧 vs 原版截图，确定性像素分析；配方与读数存 `.local/lan-parity-20261203/`）**：
  - **①角层编排白名单滤除 LAN 四屏**：`cornerseq.rs frame_sync_window` 屏沿白名单只含 8 个非联机核心屏（M12 按「联机屏 P3 后置」边界排除）→ E-0325⑥ 已落表的 LAN 入场序列（屏 8=`battlenetcustom(0xe)`、屏 9/10=`battlenetcustomcreate(0xf)`、屏 11=`multiplayerpregamechat(0xb)`）从未在窗口帧同步路径触发 → 左右两块大饰板缺失=暗色饰框整体缺失（角层语料普查：TL BattlenetCustom Stand 250,620px 覆 x[0,427]、TR 201,686px 覆 x[426,799]，合计约 94% 屏覆盖）。读数：P1 区 162/165/217 vs 原版 47/48/61。
  - **②文本发射镜像缺自适应宽高**：`atlas.rs TextLayoutMirror::solve_frame` 无 E-0315① `CTextFrame::sub[6/7]` 分支（frameui 主 walker 有、镜像漏）→ 所有「单锚+无显式 Width/Height」静态 TEXT 帧（标题/标签/说明）`rect=None` 零发射，并级联拖死锚在其上的 Value 帧（探针实证：GameListTitle/PlayerNameLabel/GameCreatorValue 全 `rect=None`，文字本地化正常、可见旗标正常；按钮文字走「无锚→父矩形」回退不受影响）。此缺陷同时影响 Options/Skirmish 等屏静态标签。
  - **③子屏未实例化（未落刀，登记未决）**：原版 `CLocalMultiplayerJoin::slot55 (0x6f2bdd90)` 经 `FUN_6f0909c0` 按名建 `ListBoxWar3`/`MapInfoPane`/`AdvancedOptionsDisplay` 子屏并 `FUN_6f0bd750` 锚装配到 `GameListContainer`/`MapInfoPaneContainer`/`AdvancedOptionsContainer`（零桥直读实证）；`CMapInfoPane` 布局体 `0x6f2b3f50`（MinimapImage 锚位/[0x194] 位控四对标签显隐/`0x184` 录像门）与标签·值对放置体 `0x6f2de920`（空值时标签移列锚 7/非空锚 1·x=0.0115）逐句在案未登记——产品侧三子屏+TeamSetup 均未实例化 → 列表框内景 P3 46 vs 原版 20、MapInfoPane 三行标签+小地图框缺。
- **落码（纯消费）**：①`cornerseq.rs`——`frame_sync_window` 白名单加 LAN 四屏（E-0325⑥ 序列既有实现接通）＋模块边界注记改写（Battle.net 族维持后置）；②`atlas.rs`——镜像 solve_frame 接 `is_text_frame`→`default_text_extent_ui`+`text_factor_or_measured`（与 frameui `LayoutSolver` 同契约同源；真实字形度量沿留）。回归测试 `menu_lan_e0325` 新增 T6（窗口帧同步路径四屏入场 Birth 序列断言）/T7（静态标签矩形解出+级联 Value 帧，fontraster 门内）。
- **验证**：`menu_lan_e0325` **7/7**；受影响域 13 套件 **101/101** 全绿（font_atlas_e0224 11/font_menusel_e0275 22/font_shadow_e0234 4/game_client_menu 13/menu_all_screens_seq_e0306 5/menu_campaign_scroll_e0322 5/menu_corner_seq_e0306 7/menu_maplist_ui_e0317 5/menu_nav_e0270_e0271 9/menu_options_widgets_e0315 6/menu_skirmish_deep_e0321 4/menu_sp_closure_e0329 6/menu_sp_pages_e0320 4）；`menuflow` lib **49/49**；`cargo check --workspace --all-targets` 零错误；rustfmt 绿。产物重跑像素对拍（800×600 离屏驱动）：屏 8 均值 113→44.6；P1/P2/P4/P5/P6/P8/P9/P10 全区落入原版 ±5 RGB（如 P1 43/44/58 vs 47/48/61、P5 50/74/91 vs 48/76/92）；标签行位对齐（玩家名 y78 vs 原版 74、游戏： y155 vs 148、创建者/速度 y271·288 vs 267·282）；`SEQ-REQUEST screen=8 tl/tr=Some(40)`（BattlenetCustom Birth）、9/10→`Some(43)`；`TEXT-EMIT screen=8 frames=11`（修前静态标签 0）。
- **未决**：③子屏实例化刀（`ListBoxWar3`/`MapInfoPane`/`AdvancedOptionsDisplay`/`TeamSetup`——先补 `0x6f2b3f50`/`0x6f2de920` 真字节取证登记再消费）；标签真实字形度量接入（估测承载——设置信息行折行差 1 行）；P7 左缘色调（9.7 vs 32.4，量级低）；`_fired` 接续事件窗口层未消费沿留。
- **登记**：本节、任务记录；不占新 E-ID（两刀均纯消费在库证据 E-0325⑥/E-0315①/E-0306）。

## 第 101 轮（2026-12-03，LAN-PARITY-W 续刀③——用户回执「说明行换行了」：文本发射镜像接入真实字形度量（E-0315① 原版语义）；零 REA job）

- **回执与定因**：用户报 LAN 底栏说明行（CustomCreateInfo）折成两行。串源核对：生效链（War3XLocal/War3Patch 覆盖 `UI\FrameDef\GlobalStrings.fdf`，47,867B→69,972B）=「如要设置一个自定义游戏，那么请点击下面的一个按钮。」/标题「多人模式设置」；基档 war3.mpq=旧串「按下列按钮之一，建立一个自定义游戏。」——产品经链序（键降序 Patch 先查）已取**生效串**（R100 产物 quad 审计 25 字形实证），串没错、**折行错**。根因：R100 刀②估测面两缺口——`default_text_extent_ui` 读未本地化原始键（`Text` 属性=键名）＋`text_font_height_ui` 查 `Font` 恒 miss（FDF 实名 `FrameFont`，落 0.015 缺省）→盒宽≈195px<真实 325px→第 14 字后溢出折行。原版 E-0315① GetWidth=不折行真实单行宽→单行（原版实测 y503.8-515.0 单行 h=11.3）。
- **落码（纯消费）**：①`frameui/text.rs` `walk_markup_rows_e0224` 升 pub(crate)；②`atlas.rs` `TextLayoutMirror` 增 `text_measure` 实测回调（发射路径=provider 同一推进源 max_width=∞ 走查：宽=各行真实行宽最大值、高=行数×行高，+0.75px 往返噪声余量；无 provider 面（`frame_rect_px`）回退估测）；③`widgets.rs` `text_font_height_ui` 兼查 `FrameFont`/`Font`。回归测试 `menu_lan_e0325` T8（单行锁：行带跨度<20；war3.mpq 语料=基档串 18 字形，单行契约同生效串）。
- **验证**：`menu_lan_e0325` **8/8**；受影响域 13 套件 **101/101**；`menuflow` lib **49/49**；workspace check 零错误；rustfmt 绿。产物重跑：说明行**单行**（y508-519 h=11 x30-336）。
- **未决**：CJK 字形步进差（产品 13px/字 vs 原版 9.4px/字——单行宽 306 vs 235px；dfst 度量面/字号链差异，归字体度量后续刀）；子屏实例化刀（R100 未决③）不变。

## 第 102 轮（2026-12-03，LAN-PARITY-W 续取证窗——用户问「创建游戏菜单剩余需要重新取证嘛」：E-0331 子屏三件与 CMapInfoPane 布局链登记；零 REA job 零行为码）

- **任务与开工核**：用户追问创建游戏菜单剩余面取证需求。基点 `HEAD = a0ea9960`；`Game.dll` sha256 核吻合；号位 E-0331 全库 grep 零占用。零桥 PE32+Capstone、零 War3.exe 启动/attach、零 `crates/` 行为码（探针+摘要+详情档+索引+TRACKS）。
- **查库先行**：E-0243（槽55 子屏偏移审计表）/E-0059③（工厂链）/E-0140③（锚装配）/E-0317⑤（CMapInfoPane 绑定/Clear/防抖）/E-0321③/E-0169⑦/E-0198——机制面在库；本窗补实名/初值/布局体逐句。
- **登记（E-0331，探针 21/21 双跑同哈希 `9e68e1bf…f21385`）**：①屏 9 slot55 三子屏实名 `MapListBox`/`MapInfoPane`/`AdvancedOptionsPane`+三容器锚装配（屏 8 同构：`ListBoxWar3`/`MapInfoPane`/`AdvancedOptionsDisplay`）；②CMapInfoPane ctor——**`[+0x194]=0xffff` 可见位初值全开（唯一静态写方）**+slot55 清位 7+`[+0x3a0]=1`；③Layout 体（0x6f2b3f50）——MinimapImage 双锚位（非录像=锚 0 (0.025,−0.0325)）、`+0x194` 位 1/10/20/40/80 五门、四对经放置体；④对放置体（0x6f2de920）——值空→标签锚 7 负 x/值在→锚 1 x=0.0115/标签空→锚 2 y=0.0125+回写级联；⑤七对设置体（0x6f2b4730）7 案跳表 vt+0x10c。契约 C1–C3 就绪。
- **未决**：①`[pane+0x194]` 位 1/10/20/40 运行期调整写方（全 .text 立即写仅 ctor+slot55；**逆向线性扫描对不齐=假阴性风险实录**）；②AdvancedOptionsDisplay 七值帧文本填充方；③LAN 游戏行文本装配。
- **验证**：`evidence_index_format` 5/5（索引计数 328→329 同步）；探针双跑同哈希。
- **登记**：`docs/evidence/e0331.md`、EVIDENCE 索引行、TRACKS TR-GLUE（LAN 前置解锁注记改写）、本节。
- **下一入口**：消费写码窗——C1（子屏装配）+C2（CMapInfoPane 布局）+C3（七对布局）；未决①②③可并行小取证。

## 第 103 轮（2026-12-03，WARP 定因只读窗 WARP-BISECT-W——`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand` 像素钉值二分：首坏提交＝`45c1a4df`、判「证据驱动的基线漂移」；跨机 part#9＝适配器相关读数差（非同因）；零行为码零 REA job 零 War3.exe）

- **任务与开工核**：用户令只读定因（不改产品码与测试基线；主目录仅落任务记录与本节）；基点 `HEAD = 991deb55`（fetch 后与 origin/main 一致）；`War3.exe`／`Game.dll` sha256 核吻合；任务记录 `.zcode/plans/warp-bisect-20261203.md`；全部实跑在 `.local/warp-bisect-20261203/` 隔离树（`git archive`＋testdata Junction＋逐树独立 target；树已清、日志与探针源保留）。
- **二分实跑（本机 WARP `Microsoft Basic Render Driver` driver `10.0.26100.9818`，wgpu 30.0.1；四树各冷编 96 单元、零 LNK1104、测试 exe sha256 互异）**：`2a8120cd` 绿 3/3 ＝ `a9835c5f` 绿 3/3 → `45c1a4df` 红 ＝ `92644a79` 红（`part#13 4331≠4446`）。part#0–12 四树逐数相同（7200／7800／78975／6000／10383／7952／1993／0／546／2990／1728／1791／3690），仅 part#13 由 4446（`x[684,798] y[518,599]`）变 4331（`x[693,798] y[519,599]`）；每树 12 次复跑读数恒同；HEAD 读数同修后列（GREEN-W 全量门日志）。**首坏提交＝`45c1a4df`**（父＝`a9835c5f`，邻接两点定界；在档 M13／W15／harness-json-strict 的内容归因经实跑成立）。
- **性质＝证据驱动的基线漂移**：同二进制（`45c1a4df`）单变量 A/B——把 `TEXS.flags` 强制 `|3`（＝修前硬编码 Repeat）part#13 回到 4446、按文件旗标 4331；part#13 用 `TEXS[6] Textures\GlueScreen-Panel-GearRail.blp`（`flags=0x0`→双轴 CLAMP，E-0303 增补七第 1 条），UV 恰 `[0,1]²`；掩码差 115 像素全落 `y=518` 一行（v≈0 顶边；贴图顶行 alpha 全 ≤3、底行均值 232.91），其余 part 三变体逐字节相同；旧侧（`a9835c5f`）三变体全同＝修前不消费 TEXS 旗标。方向合契约；测试头注意图「既有件仍保持非零」仍成立。旧钉 4446 系修前渲染器的自产读数（`evidence/summaries/e0307-panel-pixels.txt`），非引擎派生值。
- **跨机 part#9（2990 对 2991）＝非同因**：①同二进制 A/B 中 part#9（`TEXS[2] flags=3`）Repeat／Clamp 逐字节相同；②本机同一探针 exe 换硬件适配器（Intel Arc 130T）即读 2991，#10／#11 同步 +1（1729／1792）、#13＝4332，两档各自多次复跑恒同、bbox 全同——计数钉随适配器 ±1，TEXS wrap 的 −115 两档都成立（4446→4331、4447→4332）；③在档：`45c1a4df` 与 `998d0f81` 均为他机提交（本机 reflog 为 fetch／pull 到达），`998d0f81`（早于 `45c1a4df`）提交说明已记 part#9 2991。他机实际适配器未验，复核配方在任务记录 §6.4。
- **验证**：只读定因口径——定向套件 `menu_panel_alpha_fix_e0307` 四树实跑＋探针 A/B（WARP／硬件／旧侧）；无全量门（本窗零码）。主目录零改动（仅任务记录与本节）。
- **未决（交用户裁决，归菜单线所属窗落码）**：①part#13 重钉值（本机 WARP＝4331；他机待复核）；②逐像素计数钉的跨适配器口径（精确计数只对特定适配器成立；bbox 两适配器一致）；③review-fix 记录「part#9：11-29 绿后某刀打破」与本窗结论相抵（该测试 12-01 18:43 才诞生，他机在档首跑即红），建议该窗改述；④他机机械复核（适配器实名、`2a8120cd`／`a9835c5f` 读数、part#10–13 读数）。
- **登记**：本节、任务记录；不占新 E-ID（纯引用 E-0303 增补七／E-0307 事实④⑤）。

## 第 104 轮（2026-12-04，LAN-SUBSCREEN-W 纯消费写码窗——E-0331 增补契约 C1／C2′／C3′／C4 全落：屏 8/9/11 子屏三件实例化＋`CMapInfoPane` 布局＋高级选项双面＋屏 8 选中联动；产物读数暴露并修两处缺口；零 REA job）

- **任务与开工核**：纯消费写码窗；开工基点 `HEAD = dbf39e2f`（写码前 fetch 核对 `991deb55`＝origin/main；终态验证基 `ec92a2b0`）；`Game.dll` sha256 `e04d1716…0c3a` 核吻合；任务记录 `.zcode/plans/lan-subscreen-consume-20261203.md`；零 REA job、零 War3.exe 启动/attach、零视觉判读、零新 E-ID。
- **落码**：
  - **C1**：`menuflow/lan/subscreen.rs`——`SUBSCREEN_SPECS` 9 行（屏 8 `ListBoxWar3/MapInfoPane/AdvancedOptionsDisplay`→`GameListContainer/MapInfoPaneContainer/AdvancedOptionsContainer`；屏 9 `MapListBox/MapInfoPane/AdvancedOptionsPane`→三容器；屏 11 `TeamSetup/MapInfoPane/AdvancedOptionsDisplay`→三容器），每件独立帧池＋编译树、根矩形＝宿主容器布局矩形，刷新期合成进同一帧。
  - **C2′**：`glue/mapinfo/layout_e0331.rs` 状态机（ctor `+0x194=0xffff`、屏 8/11 清位 7、`Layout` 写序列、顶行三帧居中 `top_row_writes`）＋`menuflow/lan/mapinfo_pane.rs` 应用面（值帧文本／图标显隐／占位小地图）。
  - **C3′**：屏 9 `AdvancedOptionsPane` 七对（勾选态叠层＋子屏命中）；屏 8/11 `AdvancedOptionsDisplay` 按 `SetFlags (0x6f2e7510)` 填 7 值帧（`0x648` 隐藏整板）。
  - **C4**：屏 11 三子屏；屏 8 case 4 选中联动（清空体→创建者截断文本／速度键／地图路径后缀门→`SetMapPath` 防抖装载）。
- **产物读数暴露并修复**：①屏 9/10 帧泵未泵 `CMapInfoPane::Tick`（既有缺口，换选后右栏停留入场首项）→ 按 `file_list_for_screen_mut` 全部屏泵送；②列表框子屏整批在宿主表之后并入、半透明背板压暗列表行（本窗 C1 首版缺陷）→ 列表框子屏先于宿主表并入。两条均先红后绿留档。
- **验证**：见任务记录（批 d 终态，HEAD `ec92a2b0`＋本窗改动）——套件 19/19、lib menuflow 55/55、同域 7 套件全绿、两特性 `check --workspace --all-targets` rc=0、rustfmt 14 文件 rc=0；单刀聚焦口径，未跑全量。
- **产物读数（同机基线对拍，确定性分析，无视觉判读）**：屏 8 列表内景均值 41.1/42.2/50.0→26.4/26.9/31.9（原版转录 ≈20）；右栏面板标签行无→y217–227／232–243／≈249–259（原版转录 ≈214/229/245）、小地图框饰件出现；屏 9 换选右栏名行墨迹异或 2→598 px；列表选中条／未选行文字亮度回到基线水平（6868／246，对基线 6868／284）；高级选项面板七对出现。
- **未决**：原①③沿留；新登记——屏 8 高级选项旗标源（`glue/w3gs.rs` statString 布局与增补 Q10 相抵，白名单外）、`MapDescValue` 多行截断体 `FUN_6f2a23d0`、`FUN_6f17fa90` 内环与 `FUN_6f2a2540` 退位环措辞差、文本宽估测承载（真实字形度量未接）、存档局支、归档内小地图真图、屏 11 入房客机端旗标、产物残差（列表内景仍亮 6–8、面板行位低 2–3 px）。原版一致性未验收。
- **登记**：`docs/evidence/e0331.md` 消费认领节、`docs/EVIDENCE.md` E-0331 行、本节、任务记录；`docs/TRACKS.md` 未改（他窗在途）。
- **下一入口**：他机原版侧同口径读数对版（列表内景残差／面板行位）；协议层按 Q10 勘正 statString 后接屏 8 高级选项旗标；归档小地图真图与 `MapDescValue` 多行截断取证。
## 第 105 轮（2026-12-04，OPTIONS-ALIGN-W 纯消费写码窗——用户回执「选项子菜单要默认点击游戏性才出现背景框，还有有些操作和文字没有对齐」：问题①=证据链定谳原版入场即无 tab 面板（不改码，交用户核对）；问题②两根因修复＝行格内基线（全屏文字偏低 2–3px）＋自适应文本双路径同源真测（标签锚链 +0.75/跳下推、滑条右偏 15.6px、「快」压滑条）；四处证据勘误在档；零 REA job、零新 E-ID、零 War3.exe）

- **任务与开工核**：纯消费写码窗；基点 HEAD `3923ba70`；`Game.dll` sha256 核吻合；任务记录 `.zcode/plans/options-align-20261204.md`；读数工场 `.local/options-fix-20261204/`（离屏驱动+确定性读数+在库 raw 转录）。
- **问题①（背景框）**：槽 55 `FUN_6f2902c0` 入场隐三面板+OKButton（E-0167③）、E-0315① 三面板=纯显隐容器、离场对 tab==3 有专支、TL geoset 26–31 仅「Stand Alternate」可见——原版入场同样无面板，点 tab 才出现；发布包帧差分同形。**不改默认**（自动展开=用户覆写非还原），交用户在原版核对。
- **问题②根因①**：原版基线=行格顶+`+0x1b4`×(行高/像素高)（`FUN_6f0d9360`→`FUN_6f0e2b10`→`FUN_6f0e2a50` 不变量 `A−B=asc−bitmap_top`；`+0x1b4=round_half_away(asc/(|desc|+asc)×像素高)` e0236a 汇编窗），quad 跨整行格；产品旧形把 E-0224①「y=−行高」（实为行格底沿）当基线→全屏文字偏低（dfst@13=2px、FRIZQT@13=3px）。**勘误三处**：E-0224③「+0x40 加四角 x」实为加四顶点 y（=e2a50 B 支补偿，轴误读销账）；E-0150④「天际线/shelf」实为纯算术三支表；E-0236⑤占比非 em 比。
- **问题②根因②**：E-0315① `CTextFrame::sub[6/7]` 真实度量此前只供出字镜像且带 +0.75px 余量（101 轮引入，锚链逐跳下推：标签行格心 +2.25px、聊天支持 +3.375px）；控件布局求值器走英文键估测（`text_measurer` 恒 None）→滑条 `LEFT←「慢」RIGHT` 右偏 15.6px、「快」压滑条。修=两路同取 `render::text_extent_of` 无余量真测（余量 `TEXT_WRAP_SLACK_PX` 只进折行预算）＋Options 接 `owned_text_extent_measurer` 真测回调。
- **落码**：`font/metrics.rs`（`ascender_ratio`/`ascender_px_e0236`/`glyph_cell_place_e0150`/`descender_units`）；`render/frameui/text.rs`（`GlyphProvider::cell_baseline` 缺省=行高旧形、真 face 覆写）；`render/atlas.rs`（行数钳 `min(rows,格高)`、真测、回调工厂）；`menuflow/options_widgets.rs`+`assemble.rs`（接线）；`render/mod.rs` 导出；新套件 `font_cellplace_e0150`。
- **验证**：新套件 7/7；既有锚按勘误更新（font_chain 判别锚 965/−250@13→10；font_atlas Middle/Top 基线锚 asc@10px=8、@9px=7；font_cjk 槽高=钳后）；同域 53 目标×两配置**仅 2 红均 HEAD 存量**（e0307 part#13=103 轮已定因待重钉；font_pixels 8.9px=zh 语料陈旧阈值——隔离 HEAD 树同值 A/B 已证）；变异红证 M1–M4 全命中+字节级还原绿；rustfmt 触及文件全过（CRLF 保持）；临时探针 5 件删。修后读数：复选框标签墨心 162.5–163.5 对控件心 163.0、滑条 [58,345]、「快」左=355 不压滑条（套件断言非目测）。
- **未决**：问题①请用户核对原版；e0307 重钉与 font_pixels 阈值归各自归属窗；e0224 新未决 i（水平左沿 pen 对产品 pen+bearing_x）/j（H 装载点 OUTLINE 差 2）/k（出结构指代）；非 FIXEDSIZE 整格缩放 s=L/fontpx 未折；其余自适应文本屏未接线（估测）；下拉框/编辑框文字未出字另刀；设备带 ±0.5 角偏置沿留。
- **登记**：`docs/evidence/{e0150,e0224,e0236,e0315}.md` 勘误/消费注记、`docs/EVIDENCE.md` 四行增补 token、本节、任务记录；`docs/TRACKS.md` 未改（他窗在途件在途）。

## 第 106 轮（2026-12-05，M-TEXT-W 菜单纯消费写码窗——文字面三件收尾：Options 下拉框标题出字（运行期文本覆写通道＋父链字体一跳＋MIDDLE）＋自适应文本真测接全产品叠层屏集＋测量句柄随 `resize_host` 定标；编辑框文字定谳＝证据洞转取证；零 REA job、零新 E-ID）

- **任务与开工核**：派工窗（非用户回执）；基点 HEAD `4b94aef2`（提交时 `07ec75a9`，仅 AGENTS/CLAUDE 令文）；`Game.dll` sha256 核吻合；任务记录 `.zcode/plans/menu-text-emission-20261205.md`；读数工场 `.local/menu-text-20261205/`（隔离树＋离屏探针＋确定性读数＋静态语料普查）；零 REA job、零 War3.exe 启动/attach、零视觉判读、零新 E-ID。
- **①定因（逐站，确定性读数）**：下拉框标题断在两站——**文本解析**（出字器只读编译期 `node.text`，FDF `PopupMenuTitleText` 无 `Text`；运行期文本在 `PopupMenuState::title_text()`，旧覆写表全库零消费方）＋**字体选择**（子 TEXT 帧无 `FrameFont`，原版经 `FUN_6f0999d0` 父链取父 TEXTBUTTON 的 0.011——定因中途勘正，初判「字体规则全在自身声明」有误）。编辑框断在证据面：`CEditBox+0x254` 文字帧 ctor 侧字体/对齐/色未取证（E-0108 未决③开、ctor `FUN_6f0ae290` 无体）→ 不写猜测回退，登记转取证窗。
- **落码（纯消费）**：`render/frameui/widgets.rs`（`RuntimeText`/`RuntimeTextMap`/`WidgetRenderOverlay::adaptive`）；`render/atlas.rs`＋`atlas/emit.rs`（`emit_screen_text_quads_with_state`：发射镜像同取覆写文本、`inherited_frame_font` 父链一跳、`scale_tracked_text_extent_measurer`；文本源选择单点＝覆写在场即顶替、皆无或为空＝估测回退）；新模块 `menuflow/text_measurer.rs`（`TextMeasurerHandle`＋`SharedTextMeasurer` 持 ui_scale 单元，`refresh` 写入）；`menuflow/options_widgets.rs`（`popup_title_runtime_text`：11 框标题→TEXT 子帧、Middle）；`menuflow/assemble.rs`＋`runtime.rs`＋`mouse.rs`＋`lan.rs`＋`lan/{subscreen,mapinfo_pane}.rs`＋`maplist.rs`（共享句柄分发到产品建叠层的屏集 {3,5,6,8,9,10,11,13,14}；`MapInfoPane` 顶行 `w_name` 接真测）。红线：选项页入场 tab 面板默认未动；e0307 part#13 未动；超千行文件只落接线行。
- **读数（探针，host 800×600／ui_scale 1000）**：A′ 全 Glue 语料静态普查——按钮下无自有字体 TEXT 帧 134 个全是下拉标题文字模板、带静态文本 0 个 ⇒ 父链一跳对全部屏静态文本零波及；B 接线前基线估测 vs 真测差帧 93（逐屏 1:1/3:25/4:1/5:1/6:2/7:3/8:5/9:3/10:1/12:10/13:1/14:1/15:24）；P 接线后产品叠层＝真测叠层逐屏同值，逐帧左缘与 y 不变、仅右缘左移 26–189px、无容器帧位移；S LAN 子屏内部 8 件差帧全 0；T 标题出字——接线前每标题 0 quad，接线后 tab0 21→22 帧（「默认的」3 quad）、tab1 19→28 帧（9 框全出字，如「800x600x32」10 quad）、tab2 19→20 帧（「Miles Emulated 3D」17 quad），墨盒落 11px 行格、行格心＝标题矩形心；W MapInfoPane 顶行名宽估测 78.65→真测 77.00px、名称走查矩形由退化变为 13px 高、顶行整体右移 0.825px（按 E-0331④ 登记，不调参）。
- **验证（定向口径；全量未跑——多窗口令 2026-12-05）**：隔离树，新套件 `menu_text_emission_e0315` 8/8（T1–T2 默认门、T3–T8 `fontraster` 门内）；`fontraster` 门定向 10 套件 84/0＋lib 过滤 89/0；默认门定向 60/0＋88/0；`cargo check -p war3` 双配置 rc=0；rustfmt 本窗 hunk 过；`war3rs.ps1 build` EXIT=0（令文入库时已在队列中的一步）。`war3rs.ps1 test` 中途按令终止、`--no-fail-fast` 未启动——**未取得全量读数**。过程环境红一条：`lan_net` 回环测试连红 4/4＝本机用户自启 `war3.exe` 占 `127.0.0.1:6112`（测试房主绑 `0.0.0.0:6112`），该进程退出后两配置均绿，未改测试。
- **操作纪律偏差（如实）**：取改动前包离屏基线帧时驱动选窗失误（5ms 轮询抢到 18×18 辅助窗），产品主窗口在屏约 15–20 秒（11:36:20–11:36:38，主菜单屏），当场报用户；驱动重写为巡视线程覆盖本进程全部顶层窗口＋在屏超 0.1s 杀进程＋累计暴露超限杀＋不抢焦点启动；约 12:36 新包 LAN 首次尝试在他窗 cargo 争用下主窗口在屏超 0.1s 阈值、被巡视按设计杀进程（在屏闪现约 0.1–0.2 秒，启动当轮未点击），随后杀阈值放宽到 0.5s＋累计暴露计量＋逐窗暴露时长输出；带计时三跑主窗口在屏 10.1／12.0／15.7 ms。
- **产物读数（同机基线对拍，确定性分析，无视觉判读）**：包 `dist/menu-preview/menu_preview.exe` sha256 `968ca8ee13573470dcb22edb2021b10b1c72a88319b3846147ede43e7fc5ec12`（源 `02ddab12`；隔离树 package-milestone 双跑 `result=match`、四方哈希一致）；基线＝改动前包 4b7ef8a9 版，两包各跑两轮。①Options 标题墨迹>0——base→new 标题矩形内变化 px：ChatSupportMenu 152／ResolutionMenu 290／ModelDetailMenu 62／AnimQualityMenu 55／TextureQualityMenu 43／ParticlesMenu 51／LightsMenu 52／ShadowsMenu 59／OcclusionMenu 45／SpellFilterMenu 72／ProviderMenu 309（两轮同值；墨盒如 (113,464)–(143,474)、(156,159)–(214,168)、(137,359)–(238,369)），同包双跑标题矩形内全 0；quad 结构对拍（屏 3 全 29 帧块按序配对）差异**仅为新增标题字形 quad**（入场/游戏性 tab +3、视频 tab +18、声音 tab +17），除版本号数字逐轮切换外**无既有 quad 被移除/移位/改色**；编辑框 `GamePortEditBox` 矩形变化 0 px（证据洞，符合定因）。②LAN 屏 8/9/10——终帧 quad 多重集 265/319/67 逐项相同；标签矩形内变化 0–5 px、标签墨迹像素数两包相等；覆盖区内残余 8–140 px 全在版本号数字行（同包双跑同类 51–130）⇒ **接线前后既有 UI 逐项不动**、无可登记位移。
- **工场结论**：产品整屏像素差不可作信号——LAN 屏 UI quad 仅覆盖 480000 px 的 0.9–5.4%，其余为持续动画的全屏背景精灵层 `GlueSpriteLayerBackground_V1`（`MainMenu3D_exp.mdx`），整屏差 93–99% 落在覆盖区外＝背景动画相位，相位随跑间帧率变（75 fps／60 fps／卡顿 `FPS: 18`、`FPS: 1`）；改用「quad 导出多重集对拍＋覆盖区内像素分账」（`quadcmp.py`／`quadphase.py`／`coverdiff.py`，任务记录产物读数节）。
- **未决**：①编辑框文字帧出字规则（转取证）；②展开菜单项文字；③编辑框光标 x 估测；④标题 `JustV=1` 增补登记请求（`0x6f0b38c0..0x6f0b38cf`）；⑤字体父链只消费一跳＋CTextButtonFrame ctor 内帧哨兵 `inner+0x30 |= … | 2` 未登记；⑥`fit_game_creator_text` 仍估测（`0x6f0db5c0` 内环未展开）；⑦屏 6/7 战役下拉标题同通道未接；⑧屏 1/2/4/7/12/15 产品不建叠层（是否改自适应走查归各屏消费窗）；⑨顶行 0.825px 位移登记。
- **登记**：`docs/evidence/e0315.md` 消费注记三、`docs/EVIDENCE.md` E-0315 行、`docs/TRACKS.md` TR-GLUE／TR-FONT 前沿各一句、本节、任务记录。

## 第 107 轮（2026-12-05，M-TEXT-EV 菜单纯取证窗——文字面证据洞五问闭卷：编辑框文字帧、展开菜单项帧、字体父链、逐码点适配内环；E-0334 契约闭合）

- **任务与开工核**：派工窗（M-TEXT-W 第 106 轮转出的文字面证据洞闭卷，交写码窗契约）；开工 HEAD `daf5db8b`（登记时 `94438d9a`，其间 UANIM-W/BOOLEXPR-2/HUD-EV 三窗收班）；`Game.dll` sha256 `e04d1716…` 核符；零 REA job、零 War3.exe 启动/attach、零 crates 行为码、零视觉判读；任务记录 `.zcode/plans/menu-text-ev-20261205.md`。
- **证据（零桥两通道）**：Capstone 线性反汇编（盘面文件直读）＋`uc_emu32` Unicorn 真字节执行台；语料＝E-0130 基线两档全 FDF（War3Patch 60 件 zlib59+stored1／War3xLocal 37 件 explode，档 sha256 对基线即红）。新登 E-0334（契约闭合，343/343 双跑同哈希 `5f116e85…`）；增补/勘误落 e0315（Q5 只登记＋C5 缺口闭＋UpdateTextInset 第三站＋属性名 `EditTextOffset`）/e0108（未决③ EditBox 半边载入，销案候选）/e0331（Q11 内环闭合）/e0275（`FUN_6f0ca1d0` 精化：非屏帧 ctor，SetFont 只作用惰性 CMessageFrame 子帧）/e0224（对步进 W=min、行宽式、db920 恒除 X、缓存键、+0xa4/+0x1b0 分工、JustV ctor 显式 0、RGBA 存储序）。
- **五问结论（可落码分支）**：Q1 编辑框 `+0x254` ctor 终态（柄0/字号0/JustV 2/JustH 0/白/旗标 0x3008）＋负结论双通道（ctor 真体域 `[0x6f0ae290,0x6f0ae858)` 零字体写方·深度1·全 .text 取针追踪 104 站仅 2 直调站；执行台终态）＋写方全集四路＋ctor 第 4 栈参＝初始文本（运行时类传 0）＋槽66 测宽实参（柄=父链/len=游标/旗标 0xC000）；Q2 项帧＝CListBoxItem（项帧自身即文字帧，JustV 1/JustH 0/项字号=菜单 +0x208）；Q3 父链四分支终止条件＋缺省档槽 0=FRIZQT @0.012＋CTextButtonFrame 习语 `[内帧+0xc]|=[内帧+0x10]|2`（D-s 写站唯一）；Q4 适配环/测宽环全式（预算/首超/CJK/斜体/FIXEDSIZE/字距/+0xa4 与 +0x1b0 分工/db920 无斜体例外恒除 X）；Q5 标题 JustV=1 只登记。语料映射：本地屏编辑框三件走 EditTextFrame→模板 MasterFont 0.015、两件无字体属性走内建 +0x254。
- **验证**：`evidence/parsers/probe_e0334_menu_text_fonts_emu.py` `--write` 双跑同哈希＋`--check` OK（343/343，74,404B；缺 MPQ 306/1 SKIP）；`cargo test -p war3 --test evidence_index_format` 5/5 绿。全量未跑（多窗口令 2026-12-05）。
- **未决（交后续）**：①编辑框运行期初始文本 SetText 调用站（ctor 侧已闭）；②项内逐项内缩写方；③真实屏根帧是否自设字体；④字形度量生成侧与真字体 +0xa4/+0x1b0 关系；⑤kerning 包装带真体与 kern 原始单位；⑥定义域外输入（max_w≤0/NaN、x87 双舍入）；⑦`FUN_6f0b0350` 调用站；⑧格式化旗标 0x200/0x400 源名；⑨`FUN_6f2a2540` 外层。
- **登记**：`docs/evidence/e0334.md`（新）、EVIDENCE.md 332 条、TRACKS TR-GLUE/TR-FONT 前沿各一句、五档增补、本节、任务记录。

## 第 108 轮（2026-12-05，M-CARET-W 菜单纯消费写码窗——用户回执「创建游戏输入框的竖线超出输入框高度、且不闪」：光标＝`'|'` 字形帧＋0.5 s 闪烁；零 REA job、零新 E-ID、零 War3.exe）

- **任务与开工核**：用户当面回执（屏 8 `LocalMultiplayerJoin` 的 `PlayerNameEditBox`；同族屏 11 `ChatEditBox`、屏 3 `GamePortEditBox`）；开工 HEAD `2343135f`（登记时 `3b159791`，其间 INPUT-EV 收班）；`Game.dll` sha256 `e04d1716…` 核符；零 REA job（全部既有在库证据＋基线零桥字节直读）、零 War3.exe 启动/attach、零视觉判读；任务记录 `.zcode/plans/menu-editbox-caret-20261205.md`。
- **定因（确定性读数）**：产品此前光标＝硬编码实心矩形（`lan.rs::editbox_caret_rect`：屏 8 读数 `[77.25, 92.0, 78.75, 124.0]`＝宽 1.5px×高 32px，编辑框 `[26.25, 88.0, 396.25, 128.0]` 高 40px、文字行高仅 11px）、x＝字符数×7px、无闪烁逻辑、零测试锚。原版＝`CEditBox` 内建 `CTextFrame +0x258` 以主文字同字体画 `'|'`（E-0334 事实①②）、槽 66 每轮 `SetPoint(LEFT←容器 LEFT, x=前缀真测宽)`、单 LEFT 锚纵向以容器中线居中（E-0222 事实②）、高＝一行行高（E-0315 事实①）、槽 11 每 0.5 s 翻转显隐（E-0108d；周期＝ctor `0x3f000000`）。
- **落码**：`EditBoxState` 闪烁状态机（焦点进入/离开 `FUN_6f0b0260`、抬起槽 15、每帧槽 11）；新模块 `render::frameui::editbox`（光标帧出字描述＋`SlotQuadEval` px 域求解＋`'|'` 字形发射＋容器裁切）；走查器撤实心 quad；屏 8/11/3 同通道；泵挂 `pump_case_timers`（窗口主循环＋headless）；屏 8/11 正文同取缺省档 0.012／0x3008／容器矩形；`sync_caret_visual`（失焦落在未消费的鼠标按下时补走画面——`fontraster` 档 e2e 暴露的残留光标）。
- **验证（定向口径）**：新套件 `menu_editbox_caret_e0315` 默认 8/8、`fontraster` 9/9；crate 内 e2e `menuflow::lan::tests::e2e_t7` 两档；同域 6 套件默认 45/0、`fontraster` 57/0；lib 过滤 `menuflow::`/`render::frameui`/`glue::widgets::` 61/0、62/0；`cargo check -p war3 --all-targets` 双配置零错误。全量未跑（多窗口令 2026-12-05）。
- **未决（交后续）**：任务记录①–⑩——槽 66 选区滚动算术、屏 3 编辑框正文未出字（编辑框出字面刀）、E-0334 未决③、`FUN_6f0a3680` dt 钳位写方、`EditTextOffset` 读名、槽 15 抬起路由（无证据未接线）、`(vt+0x20)(1)` 槽 8、光标帧文字旗标块；下一刀候选＝用户对修正后包的目测回执。
- **登记**：e0315 消费注记四、e0108 增补Z（槽 11 显隐位 `+0xb0` 勘误）、EVIDENCE.md E-0315/E-0108 两行、TRACKS TR-GLUE/TR-FONT 前沿各一句、本节、任务记录。
## 第 109 轮（2026-12-05/06，M-TEXT-2 菜单纯消费写码窗——E-0334 契约 C1–C9＋R1 消费全落：逐码点适配与测宽环纯核、字体高链四分支、EDITBOX 八属性站、展开菜单项字面、内建文字帧习语、屏 3 编辑框正文出字；C3 光标面沿 M-CARET-W 第 108 轮不重做；零 REA job、零新 E-ID、零 War3.exe）
- **证据面**：E-0334 全文为权威契约（事实①–⑧、落码契约 C1–C9＋R1、验收向量表、勘误候选六条、未决九条）；上游只引不重取（E-0108/0315/0224/0222/0331 Q11/0275②/0111/0217/0234/0236⑤/0096/0105）。预期值全部机械解析自 `evidence/summaries/e0334-menu-text-fonts-emu.txt`（探针 343/343 真字节全等档）与探针源夹具——零手抄预期。
- **落码（A–F 六段，各自成刀面）**：
  - **F 段（C8/C9）**：新模块 `render/frameui/fit_e0334.rs`＝引擎域逐式转录（解析器/格式化/对步进/等宽步进/半元取整/旗标重映射/视口/适配环/测宽环/两包装体）；预算式两条 x87 指令（fdivr/fadd）按 64 位有效数最近偶数**有理数精确仿真**（自适应定标逐位长除——未决⑥「Rust f64 双舍入边界未逐值排除」以此消解）；F1–F11 全向量位级复现。度量源抽象 `GlyphTable`＝真字体适配接缝（未决④⑤沿留）。
  - **A 段（C1/C4）**：屏 3 `GamePortEditBox` 正文出字（`editbox_text` 叠层通道＋`editbox_main_text_quads`；旗标 0x3008/JustH Left/单行等价 Middle/`EditTextHeight`>0 取之否则缺省档 0.012/`EditTextColor` 缺省白/面板可见门）——M-CARET-W 未决②⑩销案；`EditTextInset`→`EditTextOffset` 改名（勘误候选 6，未决⑤销案）；TEXT 子帧通道映射纯核 `editbox_text_frame_face`（三件带 EditTextFrame 编辑框屏未实现，接线点登记）。
  - **B 段（C2）**：`EditMaxChars`/`EditText`/`EditTextHeight` FDF 读站补齐（apply 序先读、slot55 硬值 5 后施）；`EditBoxState::set_text_height`（变值才写＝零广播承载；六帧同写＋广播为帧组 ctor 语义，产品承载值本身——登记）。
  - **C 段（C5）**：`PopupMenuState` 增 `item_font_height`/`highlight_argb`＋`add_item_at` 位置规则（字节门 `8B7D0C477906`@`0x6f0b3082`）＋`listbox_item_face`（JustV 1/JustH 0/白/`+0x204`/字号≤0→父链）；展开菜单悬停色撤硬编码改接证据值（语料 `0xFFFCD211`）；项宽估测沿留工程承载（接线点＝测宽环适配）。
  - **D 段（C6）**：`font/chain.rs` 高链 `resolve_font_height` 四分支＋`handle_px_height_to_ui`（÷Y×0.6，执行台读数 17/600×0.6 位级锚）＋柄链独立保持；cjk=LANGID 集合即 `locale_flag`（E-0096 C4 单源）；未决③前提注记在档。
  - **E 段（C7）**：`text_button_inner_flags_idiom`＋`inner_text_frame_hit_skippable`＋`FRAME_FLAG_HIT_SKIP`（字节门 `8B8EE40100008B411083C80209410C`@`0x6f0b20d3`、`F6470C02`/`7516`）；R1＝产品既有承载（第 106 轮标题 MIDDLE），本轮补字节门入套件。
- **验证（定向口径——全量未跑，多窗口令 2026-12-05）**：新套件 `menu_text_e0334` 13/13（T1 字节门 25 处／T2–T8 F1–F11 向量位级／T9 C6 高链／T10 C5 规则与打包／T11 C2 真语料站＋11 菜单高亮 0xFFFCD211／T12 C7／T13 C4 语料模板通道）；同域定向回归＝`menu_editbox_caret_e0315`/`menu_lan_e0325`/`menu_lan_ingame_e0325`/`menu_lan_subscreen_e0331`/`menu_options_widgets_e0315`/`menu_text_emission_e0315`/`font_cellplace_e0150`/`font_chain_e0236`/`font_kern_e0234`/`font_emit_e0224`/`frameui_e0216`/`frameui_slotquad_e0222`/`glue_controls_e0108`——默认档 14 套件 120 过 0 败、`fontraster` 档 15 套件（＋`fontraster_e0217`）139 过 0 败（隔离树 `git archive HEAD 8d5d77ab…`＋本窗文件＋独立 target；日志 `.local/mtext2-20261205/reg_*.log`）；`cargo check -p war3 --all-targets` 两档零错误；触及文件逐个 `rustfmt --edition 2021`。
- **坑实录**：①预算式 x87 仿真初版 `num<<96` 定标溢出 i128（适配环首向量 count=0 假红）——改自适应定标逐位长除（余数<den 每步不溢出）＋负定标丢位并入舍入判定；②长除位序初版把 num 位放低位（×2^t 丢失）同症状；③探针摘要 F9c/nobd 行无 `h=/max_w=/旗标=` 参数——nobd 行输入夹具改自探针源同参、F9c 用 pxh=13 表；④色出参首对弃用读错偏移（FF123456≠FF345678）——pair(4/6/8)；⑤`FUN_6f2a2300`（E-0331「|r 不在此列」）与 `FUN_6f0cf4f0`（本档 F6）是两个函数体——不以后者改前者；⑥语料 OptionsMenu 经纯 war3.mpq 读缺 `SpellFilterMenu`（10/11）——FDF 读通道改 `ArchiveChain`+安装根优先序与既有套件同形后 11/11；⑦`OptionsConfirmState` 系列的结构体字面量测试因加字段需 `..Default::default()`（menu_options t5 既有写法已兼容）。
- **沿留（交后续）**：真字体 `(取整宽,原宽,kern)` 三元组适配器（未决④⑤；`fit_text_ellipsis`/`fit_game_creator_text` advance 估测为外层承载近似，档注已更新接线点）；`FUN_6f0b0350` 调用站与 `FUN_6f099ac0` 调用方（未决⑦）；格式化旗标 0x200/0x400 的 FontFlags 源名（未决⑧，仅登记向量）；外层 FUN_6f2a2540 后续处理（未决 9 沿 E-0331）；展开菜单项文本发射与项内内缩（无承载屏/未决②，接线点登记）；E-0334 未决③（屏根帧自设字体）前提注记沿守。
- **登记**：e0334.md 消费注记（本轮回填）、EVIDENCE.md E-0334 行开发列、TRACKS TR-GLUE/TR-FONT 前沿句＋台账末节索引菜单行、本节、任务记录 `.zcode/plans/menu-text2-consume-20261205.md`。
## 第 110 轮（2026-12-06，PKG-W 出包窗——用户令「重新打包」：第 106 轮包（`968ca8ee…`，源 `02ddab12`，12-05 12:33）之后的菜单码（第 108 轮 `e4eac14d`＋第 109 轮 `ccf5be0c`）未随包发布，重出预览包；零码、零 REA job、零新 E-ID、零 War3.exe）
- **任务与开工核**：用户令「重新打包」为本窗唯一输入（派工窗，非回执）。基点 HEAD `d5d8787a`（`git fetch` 后 origin/main=`4b94aef2`，本机 ahead 31、对端无新轮——轮号 110 无撞）；出包前 `window_stage.py sentinel --fix` clean。主目录 `crates/` 有他窗在途件（worldrender-upres 刀：`render/selection_circle*`、`render/team_colors*`、`render/unit_shadow*`＋upres 套件未提交）——按第 106 轮同法**隔离树出包**：`git archive d5d8787a` 解至 `.local/pkg-r110-20261206/tree/`（无 testdata Junction——打包仅 `cargo build`，全仓 build.rs 零读 testdata；`CARGO_TARGET_DIR` 复用主目录 `target/`、`CARGO_NET_OFFLINE=true`）。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `5d7ad9ce41621f936c9fd94536c8313448eb1e9f070eaaf6ff7d3df4fc968f62`（10,516,480 B；manifest `source-commit=d5d8787a2536273d2e6fed435707c505c24665ce`，features `render, fontraster, win32`，build-profile release）。隔离树 `war3rs.ps1 package-milestone` 双跑：首跑 EXIT=0（release Finished 1m16s，18 条 warning 零错）`REPRO first-run`→二跑 EXIT=0（0.38s）`REPRO result=match`；manifest source-commit 与归档提交逐字相等（隔离树位于主仓 `.local/` 内，脚本 `git rev-parse HEAD` 走主仓 HEAD——出包时点主仓 HEAD 与归档基一致，无他窗新提交混入）；四方哈希一致＝隔离树 dist／`target/release`／发布 `dist` 三份 exe 全等 `5d7ad9ce…`；旧包（`968ca8ee…`＋manifest）备份 `.local/pkg-r110-20261206/base/`，双跑日志 `repro-run{1,2}.txt`＋`fourway-hashes.txt` 在档。
- **相对第 106 轮包的新增面（均各自轮定向验证，本窗零码零改）**：第 108 轮 `e4eac14d`（编辑框光标＝`'|'` 字形帧＋0.5 s 闪烁，撤硬编码实心矩形，失焦残留补齐）＋第 109 轮 `ccf5be0c`（屏 3 编辑框正文出字、字体高链四分支、展开菜单项字面、内建文字帧习语、逐码点适配环纯核）；同窗期 battle 六笔（`f6e41eac`→`ebc5265d`）同 crate 在档、不在 menu_preview 链接面。打包构建本身即 `render fontraster win32` 特性组合的编译验证（该组合以 package-milestone 为唯一编译入口——feature 组合验证缺口）；全量未跑（多窗口令 2026-12-05）。
- **登记**：本节、任务记录 `.zcode/plans/pkg-r110-20261206.md`、TRACKS 台账末节索引菜单行（109→110）、README 菜单线下一刀句改指本包；EVIDENCE 零改动（无新证据面）。隔离树已清（可再生：`git archive d5d8787a`）。

## 第 111 轮（2026-12-06，M-TEXT-EV2 菜单纯取证窗——文字面第二班：槽 66 选区滚动算术与长文本滚动逐体（E-0108 摘要「未逐体」闭）＋E-0334 未决②③④⑤⑥⑧⑨闭·①⑦收窄＋展开菜单悬停高亮绘制站＋光标面余项（M-CARET-W 未决 4/6/7/8/9 闭）；零 REA job、零新 E-ID、零 War3.exe）

- **任务与开工核**：派工窗（第 12 批补位六；承接第 107–109 轮移交未决）；开工 HEAD `d5d8787a`（收班 HEAD `62c27715`，其间 PKG-W 第 110 轮出包 `6682bd12`＋对局三刀）；`Game.dll` sha256 `e04d1716…` 核符；uc_emu32 selftest 10/10；台账末节重读＝第 110 轮（PKG-W 占号），本班顺延 **R111**；任务书「现末节第 109 轮」已过时按实顺延。零 crates/ 行为码、零视觉判读；全量未跑（多窗口令）。
- **证据（零桥两通道）**：探针 `probe_e0334b_menu_text_ev2_emu.py`（基础设施复用 probe_e0334）→ 摘要 `e0334b-menu-text-ev2-emu.txt`（**133/133 PASS**，23,525B，sha256 `49021dce…`，--write 双跑同哈希＋--check OK）。新增面全数入 `docs/evidence/e0334.md`「增补（M-TEXT-EV2）」节（A–F 六节＋增补契约 C10–C12）；收窄注记落 e0108（增补Z2：槽 66 滚动逐体）与 e0315（增补Y2：消费注记四沿留①闭）。
- **六问结论**：Q1 槽 66 `FUN_6f0b0a70` 全式（滚动态 +0x22c 迁移／左 15 字保留带／右越界 vw×0.5−w_cursor／第三分支 min 钳／滚动域钳入／GetRect 门＝布局子对象槽 4 FUN_6f0bce10／槽 8 实参＝禁用∨焦点；长文本＝单行水平滚动＋容器裁切，scroll_y 恒 0；V1–V13 位级）；Q2 CScreenFrame 真 ctor＝FUN_6f0c9bf0 零字体写（三创建点同零；执行台 +0x30/+0x34＝0——缺省档 0.012 前提成立，未决③闭）；Q3 项内缩＝负结论双通道（布局子对象表 0x6f95baf4＝自适应宽高；+0x214 缺省 −0.015f；活写方 FUN_6f0a9390 32 站，四独立 setter 死体）＋悬停高亮站＝项 slot66→惰性 CHighlightFrame 子件（色选 +0x240/+0x244 经 apply[15]，语料恒 0→可见高亮走 +0x1f8 文字色通道）；Q4 度量链 FUN_6f0e1200 真体（+0xa4/+0xa8 斜体−2/+0x1b0＝+0xa4 直拷/+0x1b4 占比半元取整/+0x1c4＝x_ppem÷unitsPerEm）＋字形条目生成站 FUN_6f0d9360（+0x28/+0x30/+0x34）＋kern＝mode2 驱动级原始值＝字体单位（站 0x6f0d775a；cmovs 只取负；未决④⑤闭）；Q5 光标余项（dt 钳位使能零写方门恒闭＋上限缺省 0.5f 站 0x6f0a2cdb；槽 8 体＝换全局焦点帧 0x6fbb9d94；光标帧旗标 0x3008；槽 15 路由＝查库命中 E-0244 事实③④〔链序有 INPUT-W R110 勘误候选，归属窗定谳〕）；Q6 初始文本（GamePort＝配置槽 0x2f 经 "%u"；PlayerName＝三通道负结论空）、6f0b0350 四站（三站聊天带出范围）、FontFlags 八名表全录（0x200＝HIGHLIGHTONMOUSEOVER 有名／0x400 无名）、FUN_6f2a2540 外层（截断→字符界裁尾→拼 "..."＝0x6f974f6c）、6f7712e0 域外＝CRT FP 异常通道（未决⑥⑧⑨闭）。
- **验证**：探针 --write 双跑同哈希＋--check 逐字节一致；`cargo test -p war3 --test evidence_index_format`（收班执行，实数见任务记录）；全量未跑（多窗口令 2026-12-05）。坑实录：容器布局子对象表＝CScrollFrame 覆写 0x6f95aabc（非 CFrame 基表）；rect 字段序＝top/left/bottom/right（vw=rect[3]−rect[1]）；DAT_6fbbd358 为 int32（float bits 误写＝1.14e9 假红）；desc 词 0xFA06＝−1530 非 −250（0xFF06 才是 −250）；线性反汇编遇无效字节早停＝假零写站（重同步扫描翻案 +0x1a8 有 ctor 缺省站）；uc_emu32 钩首挂胜（重挂静默无效）。
- **未决（交后续）**：CTextFrame::SetText 直写 +0x254 旁路通道未逐站（PlayerName 旁路）；FT slot→像素换算体（FUN_6f0e2ac0 内部）；+0x244 第二 def 色块偏移未录；apply[23] 归属帧型；FUN_6f34f480 语义（聊天面）；E-0244 目标链序勘误候选举证。
- **登记**：e0334.md 增补节＋e0108.md 增补Z2＋e0315.md 增补Y2＋EVIDENCE.md E-0334 行增补 token＋TRACKS TR-GLUE/TR-FONT 前沿句＋台账末节索引菜单行（110→111）＋本节＋任务记录 `.zcode/plans/menu-text-ev2-20261206.md`。
## 第 112 轮（2026-12-06，PKG-W 出包窗第二班——用户令「重新打包」：第 110 轮包（`5d7ad9ce…`，源 `d5d8787a`，01:23 发布）之后的入库码重出预览包；零码、零 REA job、零新 E-ID、零 War3.exe）
- **任务与开工核**：用户令「重新打包」为本窗唯一输入（派工窗，非回执）。基点 HEAD `418653ad`（`git fetch` 后 origin/main=`4b94aef2`，本机 ahead 38、对端无新轮；菜单台账在档末节 R111〔M-TEXT-EV2〕——本轮取号 R112 无撞）；出包前 `window_stage.py sentinel --fix` clean。主目录 `crates/` 有他窗在途件（battle-hud2：`game_hud/*`；菜单 frameui 消费窗：`render/frameui*`；unit-anim-behavior 任务档在案）——按第 106/110 轮同法**隔离树出包**：`git archive 418653ad` 解至 `.local/pkg-r112-20261206/tree/`（零 testdata Junction、`CARGO_TARGET_DIR` 复用主目录 `target/`、`CARGO_NET_OFFLINE=true`）。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `c6c0cbe33e0598b678052905970af50807004e3b58a029c7d3057baf7d40a814`（10,512,896 B；manifest `source-commit=418653ad087764ce015a5fea93cee79cfebeb67e`，features `render, fontraster, win32`，build-profile release）。隔离树 `war3rs.ps1 package-milestone` 双跑：首跑 EXIT=0（release Finished 1m18s，19 条 warning 零错）`REPRO first-run`→二跑 EXIT=0（0.30s）`REPRO result=match`；manifest source-commit 与归档提交逐字相等（隔离树位于主仓 `.local/` 内，脚本 `git rev-parse HEAD` 走主仓 HEAD——出包时点主仓 HEAD 与归档基一致，无他窗新提交混入）；四方哈希一致＝隔离树 dist／`target/release`／发布 `dist` 三份 exe 全等 `c6c0cbe3…`；上包（`5d7ad9ce…`＋manifest）备份 `.local/pkg-r112-20261206/base/`，日志 `repro-logs.txt` 在档。
- **相对第 110 轮包的新增面（入库差异，本窗零码零改）**：worldrender `d968a28c`（E-0264 ②④⑤⑦⑧⑨⑩ 落码——选圈半径乘链／队色过滤／单位阴影等对局呈现路径）＋battle `f240f54c`（E-0264 ⑥ 属性提供者发布体）／`62c27715`（E-0335 六件消费刀——对局输入域纯核）＋纯文档四笔（`6682bd12` 本台账 R110、`01736ba1`／`2b2f28a2` R111 M-TEXT-EV2、`418653ad` 世界渲染取证）——**无新入库菜单码**（frameui 消费窗在途未提交，不入包），菜单可见面与第 110 轮包同源；worldrender/battle 均不在 menu_preview 链接面。打包构建即 `render fontraster win32` 组合编译验证（package-milestone 为该组合唯一编译入口），零错；全量未跑（多窗口令 2026-12-05）。
- **登记**：本节、任务记录 `.zcode/plans/pkg-r112-20261206.md`、TRACKS 台账末节索引菜单行（111→112）、README 菜单线下一刀句改指本包；EVIDENCE 零改动。隔离树已清（`git archive 418653ad` 可再生；目录句柄一度占用，`rmdir /s /q` 收清）。

## 第 113 轮（2026-12-06，M-TEXT-3 菜单纯消费写码窗·断电接手——E-0334 增补契约 C10–C12 消费全落：槽 66 滚动状态机＋编辑框滚动/裁切承载三屏接线＋悬停高亮子件色通道改接＋GlyphTable 真字体显式输入适配器；零 REA job、零新 E-ID、零 War3.exe）
- **班面与接手**：前任同任务书窗（2026-12-06 02:45 开工）03:54 断电中断、会话不可恢复；盘上在途件（三纯核新模块＋接线行＋新套件）逐段核对后保留复用（A/B/C 段核对表见任务记录 `.zcode/plans/menu-text3-consume-20261206.md`；patch_tests/patch_tests2 两轮套件修补已应用逐处确认），未从头重做。开工 HEAD `7d58a267`（前任隔离树基 `2b2f28a2` 落后五笔均他窗件——本窗整树重建）；Game.dll `e04d1716…` 前班已核（零新取证）。台账盘面 R108/R109 边界一枚游离空行（他窗未提交底稿）未随本窗入库（HEAD blob 重建配方）。
- **落码**：新 `render/frameui/editbox_scroll_e0334b.rs`（C10 槽 66 滚动状态机纯核：+`0x22c` 迁移／左支 15 字保留带〔前缀 0→−0.0 位级〕／右越界半视口居中／第三分支两态 min 钳〔±0.0 相等取 bound——探针模型逐字〕／`clamp_scroll` asm 钳形＋退化支登记〔V10 下界=min_x 本身，A 节叙述简写勘注〕／GetRect 门〔门闭=滚动域不动、槽 8 不调、五站已发〕／槽 8 实参 (禁用∨焦点)?1:0／选区端 +0x214/+0x218 消费 103.5/107.5 位级）＋新 `render/frameui/listbox_highlight_e0334b.rs`（C11 项 slot66 全链纯核：域B 0x100 粘滞门→惰性子件→+0x170→色选变值才写→显隐＋禁用位 2∧域B 0x10 例外）＋新 `render/frameui/glyph_real_e0334b.rs`（C12 度量链 FUN_6f0e1200 全式 E1–E4 位级＋生成站 FUN_6f0d9360 存储转录＋`RealGlyphTable` 显式输入适配器——产品栅格通道缺原宽/kern 原值，登记所需输入输出不猜值）；接线＝`editbox.rs` 旧「正文不裁切不滚动」承载替换（滚动平移＋容器裁切＋光标滚动平移，旗标 0x3008 单行不变）＋`widgets.rs`/`walk.rs`/`options_widgets.rs` 悬停 quad 色通道改接（`hover_color`→`highlight_child_color`，子件色 0 不画——语料两色恒 0；可见高亮沿 +0x1f8 通道 C5 不变）＋屏 3/8/11 编辑框滚动承载（屏 8/11 主文字改走 `editbox_main_text_quads` 同一承载；**本窗增量＝屏 8/11 光标滚动平移补齐**：`WidgetRenderOverlay.editbox_scroll` 携出面＋`lan.rs` helper＋走查光标站解析序——前任版光标位移读 `editbox_text` 而局域网屏不设＝恒 0 的缺口）。既有套件零锚改。
- **验证（定向口径）**：新套件 `menu_text3_e0334` 17/17 两档（预期值全部机械解析自本班摘要 sha256 `49021dce…` LF 归一身份钉与旧摘要 F7 行，零手抄）；同域定向 22 套件两档全绿（默认 10 套件 79 过／`fontraster` 15 套件 137 过，含门内 `font_*` 6＋`fontraster_e0150/e0217`＋`game_client_menu` 13；点名 8 套件 fontraster 档复跑全过）；`cargo check -p war3 --all-targets` 两档零错；单文件 rustfmt＋行尾按字节核（runtime.rs CRLF 翻转复原）。隔离树基 `6dc6d35c`（收班追基；开工基 `7d58a267`）＋本窗文件（独立 target＋testdata Junction）。全量未跑（多窗口令 2026-12-05）。
- **未决（交后续）**：槽 66 持久态槽位（+`0x22c`/`+0x168..+0x17c` 产品字段未建＝工程承载近似、迟滞臂不可复现；当前产品正文全文适配视口 scroll≡0 行为不变）；选区端写方（粘贴体 `FUN_6f0b0770` 站 0x6f0b09b6/e9——产品无选区承载，纯核＋接线点登记）；apply[15] 两色属性承载（def+0x1fc..+0x208×255 打包，属性名未取证）；C12 产品字体源接线（栅格通道增原宽 f32 出参＋face 级 kern 原值查询后即接）；`glue/widgets.rs caret_click` 槽 15 路由条件补注（不在本窗文件面）；增补 B/E/F 节随段消费／只登记清单见 e0334.md 消费注记二。
- **登记**：e0334.md 消费注记二（M-TEXT-3）、EVIDENCE.md E-0334 行开发列、TRACKS TR-GLUE/TR-FONT 前沿句＋台账末节索引菜单行（112→113）、本节、任务记录。README 菜单线无指向本刀现成句未动（下一刀句仍指第 112 轮包目测回执）。
## 第 114 轮（2026-12-06，PKG-W 出包窗第三班——用户令「重新打包」：第 112 轮包（`c6c0cbe3…`，源 `418653ad`，03:25 发布）之后的入库码重出预览包；零码、零 REA job、零新 E-ID、零 War3.exe）
- **任务与开工核**：用户令「重新打包」为本窗唯一输入（派工窗，非回执）。基点 HEAD `f7dbb177`（`git fetch` 后 origin/main=`7d58a267`、本机 ahead 7 无分叉；菜单台账在档末节 R113〔M-TEXT-3〕——本轮取号 R114 无撞）；出包前 `window_stage.py sentinel --fix` clean。主目录 `crates/` 出包时点仅 1 件他窗在途——仍按第 106/110/112 轮同法**隔离树出包**（`git archive`＋`CARGO_TARGET_DIR` 复用主目录 `target/`＋`CARGO_NET_OFFLINE`；零 testdata Junction）。
- **追基实录（出包期间他窗连落两笔，首两建作废）**：首建归档 `ea097361`——release 1m18s 双跑可复现（产物 `2cbe632c…`，**未发布**），但 manifest `source-commit` 被 12:17 落库的 `b33fd408` 顶走（隔离树内 `git rev-parse HEAD` 走主仓 HEAD）＝溯源失配，按预登记处置作废；二建归档 `b33fd408`——树清理期再被 12:18 `f7dbb177` 顶掉（且旧树清理遇句柄占用 EBUSY 弃用）；三建归档 `f7dbb177` 终成。两树目录先后遇句柄占用（EBUSY），`cmd /c rmdir /s /q` 收清。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `453ccdf3a5e6f993f15c908c3c64f9bcef7135c48f7be2183c34a01fc140dcb3`（10,523,136 B；manifest `source-commit=f7dbb177a229aec51b1951304186bf527a78bdb6`，features `render, fontraster, win32`，build-profile release）。隔离树 `war3rs.ps1 package-milestone` 双跑：首跑 EXIT=0（release Finished 1m19s，19 条 warning 零错）`REPRO first-run`→二跑 EXIT=0（0.35s）`REPRO result=match`；manifest source-commit 与归档提交逐字相等；四方哈希一致＝隔离树 dist／`target/release`／发布 `dist` 三份 exe 全等 `453ccdf3…`；上包（`c6c0cbe3…`＋manifest）备份 `.local/pkg-r114-20261206/base/`，三建全程 `repro-logs.txt` 在档。发布时点实录：用户目测进程（PID 39536，12:21 起跑第 112 轮包）占用发布位，待其退出后完成拷贝与四方核（本节读数为完成态回填）；发布完成后主仓又进两笔 battle 线（`6b62b54c` INPUT-EV3／`06dc832b` 账目）——不在本包（本包源=`f7dbb177`，manifest 溯源成立；battle 线不在 menu_preview 链接面）。
- **相对第 112 轮包的新增面（入库差异，本窗零码零改）**：**菜单码一笔**＝第 113 轮 `419061ad`（M-TEXT-3：E-0334 增补契约 C10–C12——槽 66 滚动状态机＋编辑框滚动/裁切承载三屏接线＋悬停高亮子件色通道改接＋GlyphTable 真字体显式输入适配器；16 文件 +1833/−70，新套件 `menu_text3_e0334`）——**本包菜单可见面首次自第 110 轮包起更新**（编辑框长文本滚动/选区滚动面）；battle `6dc6d35c`（E-0336 ①–⑦ 精灵事件核消费落码）＋worldrender `043ee278`（WRES-EV 三档旧账收口）＋取证/账目纯文档若干（`30b0d8e1`／`b33fd408`／`7d58a267` 及本台账 R112 三笔）——battle/worldrender 不在 menu_preview 链接面。打包构建即 `render fontraster win32` 特性组合编译验证（package-milestone 为该组合唯一编译入口），零错；全量未跑（多窗口令 2026-12-05）。
- **登记**：本节、任务记录 `.zcode/plans/pkg-r114-20261206.md`、TRACKS 台账末节索引菜单行（113→114）、README 菜单线下一刀句改指本包；EVIDENCE 零改动。隔离树已清（`git archive f7dbb177` 可再生）。

## 第 115 轮（2026-12-06，LMCREATE-W 屏 9 创建游戏设定消费写码窗——用户对第 114 轮包附原版截图回执「这个是war3的创建游戏的内容和当前的菜单预览包差很多啊」：对拍缺口三分（可消费面／证据洞／渲染线全局项），可消费四面落码＝速度滑条拇指公式＋鼠标反算＋FDF 初值/值域 apply＋速度值标签运行期文本出字＋合成纯色载体走混合（α 覆盖累加载体管线）；零 REA job、零新 E-ID、零 War3.exe）
- **任务与开工核**：用户回执（2559×1440 原版 1.27a「创建游戏设定」截图，DotA v6.83d 选中）为本窗输入；先只读机械诊断（第 112 轮包 `c6c0cbe3…` 与第 114 轮包 `453ccdf3…` 两包屏 9 quad 清单同形），用户令「继续」后开写码窗。开工 HEAD `93328b11`（收班 HEAD `e896d34f`——他窗 SPLAT-EV 两笔纯文档零 `crates/`，取数基守卫无变）；`Game.dll` sha256 `e04d1716…` 核符；台账末节重读＝第 114 轮 ⇒ 本轮 R115 无撞。任务记录 `.zcode/plans/menu-lmcreate-widgets-20261206.md`。
- **对拍口径（机械定谳）**：胶合屏在 16:9 下原版把 0.8×0.6 域铺满整幅——帧坐标 x×3.2、y×2.4（列表框 `[26,144,401,434]` 与 FDF 导出矩形逐像素合）；**文字不拉伸** ⇒ 参考文字宽度 ×4/3 才能和产品 800×600 比（第 101 轮记的「CJK 步进 13 vs 9.4 px/字」是没折算的假缺口）。参考图只作汇报对照，不作实现依据。
- **缺口三分**：(a) 已有证据/FDF 可直接消费——②拇指公式（E-0315③ `vt[69]`；产品旧硬编码 `track_ui=0.14`）／④入屏初值（FDF `SliderInitialValue 2`→「快」；入屏写方＝E-0331 探针 Q1-4 slot55 体内 `call 0x6f2e6440`＋E-0325③ 四键表；产品旧硬编码 `NORMAL`）／⑤速度值标签（应走帧自身模板出字；产品旧直发站取空文本帧零宽→两字竖排 5×8）／③局部＝纯色载体走混合（本刀落）；(b) 证据洞七条（归取证窗）：列表内容内缩/行锚公式〔E-0169 事实⑦只登记值未登记角色——**不是现成证据**〕、行顶内缩、`MinimapImage` 装载体 `FUN_6f294f60`、显示名提取 `FUN_6f76dfc0`、auth kind `FUN_6f76e060`、介绍多行与链接着色、行选中高亮帧原版纹理与不透明位；(c) 渲染线全局项（只登记）：BLEND 档 α 通道自混渗漏（会动 α=191 锚）。不计：语料差／背景层差异／CJK 笔画偏暗＝分辨率效应。
- **落码**：`menuflow/lan.rs`——`LanCreateExtras` 重写（`SliderState`＋`apply_fdf_slider` FDF apply 面＋`sync_speed_from_slider` 键表＋`update_speed_from_x` 改走 `set_value_from_coord`；`apply_to_overlay` 把拇指偏移入 `ov.slider_thumbs`、标签入 `ov.runtime_text`）；`menuflow/assemble.rs` 装配期 apply 并挂 `lan_create_extras`；`menuflow/runtime.rs` 撤销屏 9 `GameSpeedValue` 直发站＋`FrameVisual::append` 载体档；`render/frameui.rs` `SOLID_FILL_BLEND_MODE=0xff`（产品内建哨兵，不占原版 AlphaMode 枚举 0..5）＋`render/frameui/backend.rs` 载体专用管线（RGB 同档 2、α `(ONE, ONE_MINUS_SRC_ALPHA)`——两段合成与原版单段 GL 的 RGB 相等的充要条件＝目标 α 为覆盖度；仅「走混合」会把 Options 暗幕 `0xaa000000` 由 33% 场景亮度变成 56%）。新套件 `menu_lmcreate_widgets_e0325`（T0 身份门／T1–T3 K3·K1·K2／T4–T5 K4／T6 K5）；既有套件锚仅 `menu_lan_e0325` t3 两条旧缺省钉（被修缺陷的锚）改两段断言，其余零改。
- **验证（定向口径）**：隔离树基 `93328b11`。新套件默认 6/6＋`render fontraster` 7/7；lib 过滤 `menuflow::` 62/0＋63/0；同域定向 25 套件默认档 25/25 二进制 194 过/0 红、`render fontraster` 档 24/25 二进制 207 过/1 红（唯一红 `font_pixels_e0235::menu_tree_text_scale_bands`＝HEAD 存量，OPTIONS-ALIGN-W 2026-12-04 已记同读数与定因）；`cargo check -p war3 --all-targets` 两档零错；`evidence_index_format` 隔离树 5/5。产品离屏复测（本刀构建 `menu_preview` `bf074491…`，仅拷 `.local/` 未发布）：拇指 quad x `104..120`→`256..272`；标签 2 字形 5×8 两行→单字形 13×13 一行＋阴影；选中条像素 `(19,20,255)`→`(13,14,170)`；`builtin://solid_white` 逐纹理档 `mode=0`→`255`。混合域核对＝菜单窗 UI 目标恒非 sRGB `Rgba8Unorm`（混合在存储值域，与原版固定管线同域）。全量未跑（多窗口令 2026-12-05）；原版一致性未验收。
- **事故如实记**：定向回归驱动首版在 `cd` 后读相对路径的套件清单失败 ⇒ `--test` 参数为空 ⇒ `cargo test` 跑成整 crate 全部测试目标约 9 分钟（违多窗令）；发现即停、逐 PID 清本窗残留进程链（他窗进程未触碰），驱动补三道门后重跑得上列读数。
- **未决（交后续）**：屏 9 证据洞七条＝下一取证班入口；渲染线 BLEND 档 α 自混渗漏全局项（单刀重制锚）；同族未动＝屏 8 `GameSpeedValue`／屏 11 `GameNameValue` 直发站、屏 9 重入复位语义、拇指宽回退 `0.016` 工程缺省。本刀码未随包发布——下一刀＝屏 9 证据洞取证班→重打包目测。
- **登记**：本节、任务记录、e0325.md 消费注记二、e0315.md 消费注记五、e0331.md 消费注记三、e0223.md 消费注记六、EVIDENCE.md 四行开发列 token＋状态句用户回执、TRACKS（台账末节索引菜单行 114→115／TR-GLUE 总览行·可写刀·待取证⑦·前沿⑨／TR-RENDER 可写刀·待取证⑨·前沿）、README 菜单线下一刀句。

## 第 116 轮（2026-12-06，取证·零码）MENU-EV3 收旧账取证窗

纯取证零 REA job 零 War3.exe 启动/attach 零 crates/ 行为码零新 E-ID；任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md` 预备任务书 MENU-EV3；任务记录 `.zcode/plans/menu-misc-ev3-20261206.md`。全量未跑（多窗口令 2026-12-05）；evidence_index_format 隔离树绿（见任务记录）。

- **Q1 勘误裁决（E-0244 事实③）**：六链位（c8 体 FUN_6f09bb60＋五 helper FUN_6f09bcc0/bc10/bc80/bbd0/bd40）整函数 sha256 钉＋链核 20 字节同构＋uc_emu32 六体×九组合（8 非零＋全零）派发目标逐臂全合——**生效序一律 9d80（捕获）＞9d90（活动控件）＞9d8c（接管者）**，事实③「80→8c→90」＝嵌套 if 误读，勘误节入 e0244.md（原文不改）；第五臂＝FUN_6f09bcc0（c9 主派，原枚举漏 c9 臂）；c9 体新观察（副派链仅 80 else 8c＋[9d90]=0 清站＋[事件+0x18]==0 门）＋cA 臂壳无 &2 离场门；受波及面 glue/mousehit.rs TargetChain::resolve＋route.rs 构造点＋router_arms.rs 只读登记（改序小刀=下一 glue 消费刀）。
- **Q2 E-0331 未决③ 闭**：FUN_6f2c5c80 行文本＝局名（截断）＋` |CFFFED312`＋`(%u/%u)`＋观察者/裁判标签＋`|R`——键选=adv_flags bit4/bit0x16（Q10 解码体）→'GAMELIST_OBSERVERS'/'GAMELIST_REFEREES'；Storm!#578 snprintf `"(%u/%u)%s"`（首 %u←块+0xb8、次←块+0xb0）；截断=FUN_6f2a2540（max_w=0.3375−测宽）；列装=Storm!#501 覆写＋#503 ×3 追加；Storm 四序号真体 uc_emu32 定性（#501 覆写/#503 追加/#506 strlen/#578 委托 _vsnprintf）。
- **Q3 E-0271 未决③④ 闭＋E-0238 未决③④**：会话挂接门三体（FUN_6f840080 tag 分派 'BNET'/'LOOP'/'NPCT'＋错误码 {1,4,6}＋FUN_6f840010=vt+0x94 状态字节＋FUN_6f83fa50=vt+0xc 转发）＋FUN_6f30e610=(ecx=tag, edx=hook 值) 十站 tag 表（LOOP×8／NPCT×1=MM case3 LAN／BNET×1）；FUN_6f2ed9d0=自激活+音频+CEventTimer(this+0x16c).start(remaining,2,this,0)；FUN_6f154da0=GetTickCount×0.001f（{0.0,2^32} 符号修正表）；E-0238 未决③=满标度 FUN_6f186590(1,4) 返回=装载条动画对象序列表记录 +0x14 标量（三重 FLDZ 门）＋未决④=七站全常数（0.0×5＋0.05×1＋0.1×1，合并直方图入档）。
- **Q4/Q5 E-0273 未决③（＝E-0287 未决①）闭＋④余量＋②⑤通道**：屏 21 槽3 转发体 FUN_6f296640 逐句（可见门→vt 槽 68/69/70/19 转发，(ecx=this,栈参=this) 双传形）＋TeamSetup 槽3 十一臂 handler 族逐句＋行域子原语写站（+0x188/+0x18c/+0x194/+0x198 四格）＋case0xb 花名册摘除环＋PlayerSlot 槽3 六臂＋种族码 {1,2,8,4}／档位 {0x5a,0x50,0x46,0x3c}＋事件 0x2422 工厂站；FUN_6f29f350 hover 文本装配（BNET_ICON_TIP1/2 两段 snprintf＋'|N'）＋FUN_6f0aa210 tag 比较脏站；未决②=+0x168 写形 149 站普查（双通道负结论，P3 维持）；未决⑤=SetScreen 20 站字面零 17/18＋0x11 哨兵写站恰四（读法② 侧证）。
- **Q6 E-0334 四件**：SetText +0x254 旁路站＝CTextFrame ctor 0x6f0ae404 子帧槽（SetText 全体零写）；apply[15] +0x244 支＝def+0x20c..+0x218 ×255.0f 打包；apply[23] 与 apply[15] 同全局表 0x6f95a4a0（分派器 FUN_6f095a50 索引=[def+0x2c]，idx=FDF 域运行期值）＋写 def 色通道两格（动态供给侧）；FUN_6f0e2ac0=谓词体（0xa8/0xaa 键门→FUN_6f7c3a10 布尔）。
- 探针六份（evidence/parsers/probe_e0244b_menu_ev3_{static,emu}.py／probe_e0331c_menu_ev3_rowtext.py／probe_e0271b_menu_ev3_loadgate.py／probe_e0273b_menu_ev3_teamsetup.py／probe_e0334c_menu_ev3_misc.py；39+30+32+49+39+25 断言全绿，--write 双跑同哈希、--check 逐字节一致）＋摘要五份（evidence/summaries/ 同名 .txt）。
- 账目：e0244.md 勘误节＋e0331/e0271/e0238/e0273.md 各增补（MENU-EV3）节＋e0334.md 增补节（Q6）＋EVIDENCE 六行增补 token＋TRACKS TR-GLUE 挂号句/台账末节索引菜单行/前沿行⓪＋本节＋任务记录；全部共享文档自 HEAD blob 重建仅本窗增量。

## 第 117 轮（2026-12-06，S9ROWS-EV 屏 9 列表行渲染与地图信息装载体纯取证窗——LMCREATE-W 洞单「先取证」用户令：屏 9 证据洞七条逐问收口（行锚公式／MinimapImage 装载体／显示名提取／auth kind／介绍多行截断／行高亮帧纹理身份）＋RTTI 勘误候选；零 REA job、零新 E-ID、零 War3.exe、零 crates/ 行为码）
- **任务与开工核**：用户令「先取证」（对第 115 轮收班给出的两岔：先打包或先取证）为本窗输入。开工 HEAD `4bd9b934`（期间他窗连落数笔均非菜单线）；`Game.dll` sha256 `e04d1716…` 核符；菜单台账末节重读＝R116（MENU-EV3）⇒ 本轮 **R117**。查库先行逐地址 grep `docs/evidence/` 全文：**洞③ MinimapImage 装载体主链已在库**（E-0321「M18 消费项勘误定谳」节：`FUN_6f294f60→FUN_6f76e450→FUN_6f6e90d0("war3map",1)`、`.w3i flags&1`@+0x440、占位贴图 `Minimap-Unknown.blp`）——LMCREATE-W 洞单第③条实为「已有证据未检索到」，本窗转引用＋补 `FUN_6f294f60` 分派薄壳逐句；余六问确认真洞。任务记录 `.zcode/plans/menu-s9rows-ev-20261206.md`。
- **探针与验证**：`evidence/parsers/probe_s9rows_ev_static.py`（零桥 PE+Capstone，台架复用 e0324 助手）→摘要 `evidence/summaries/s9rows-ev-static.txt`（**129/129 PASS**，5054B，sha256 `2d6e89df97cd1f4f7d4549d4cd7b46189352b773b9355eba79cdd2003e3b8499`，--write 双跑同哈希＋--check 逐字节一致）。
- **七问结论**：Q1/Q2 行锚公式定谳（闭 E-0169 未决④）——CListBoxWar3 ctor 四内缩全 0.013125f（`+0x200`=顶/`+0x204`=横向（行 x 与行宽 w−2×）/`+0x208`=底/`+0x20c`=右（滚动条 x））＋行高 `[+0x230]`=0.02f＋行距增量 `[+0x234]`=0；槽 72 `FUN_6f28df10`：行 `SetPoint(TOPLEFT→容器 TOPLEFT, x=[+0x204], y=−([+0x200]+i×([+0x230]+[+0x234])))`、`SetHeight([+0x230])`、`SetWidth(w−2×[+0x204])`、容量=(h−顶−底)/行高（负域 1−x 取负）、滚动条 SetHeight(h−顶−底)＋SetPoint(TOPRIGHT, −[+0x20c], −[+0x200])；行创建钩=[列表 vt+0x128] 虚调＋观察者三体 type 3/4/5＋数组扩体 `FUN_6f29c320`；行项类＝RTTI **CListBoxItemWar3**（勘误候选：E-0317④ 名 CMapListBoxItem）。Q3 装载体＝e0321 链引用＋分派薄壳逐句（门序/w3i+0x440 旗/装载站/贴帧站）。Q4 显示名（闭 E-0316 未决2 半边）——`FUN_6f76dfc0`＝缓存 `0x6fbee080`＋`[record+0x8c]&0x4000`→`FUN_6f705370` 门＋`rep movsd 0x1f`（0x7cB）拷 `record+0x18`；`FUN_6f76dba0`＝E9 别名（勘误候选：非「战役版」；战役装载体=0x6f76dbb0 另体沿留）。Q5 auth kind（闭 E-0317 未决②）——LoadMapInfo 选站（kind=[面板+0x18c] 缓存、==2 时记录 `+0x38b8` 刷新、表 0x6f97b954={kind,name}×4 线性搜、**kind==2＝无认证图标**）；`FUN_6f76e060`＝开档记录构建体全式（缓存 0x6fbee058/是否地图门/开档 war3map/记录入缓存/句柄拷+0x18/三域填充/三出参）；kind 填充内环（WorldLoad 域）沿留。Q6 介绍截断（闭 E-0331 未决 b）——`FUN_6f2a23d0` 全式：max_lines=(A/B)＋空格折行 `FUN_6f17fda0`＋min 截取＋逐行 0x200B 上限拼接＋**无省略号**；A=[pane+0x180]、B=度量链出值；链接着色＝串内 |c 色码（数据面）。Q7 行子件构造（补 E-0317 事实④）——两高亮框＝**CHighlightFrame 纯色帧**（ctor `FUN_6f0a66a0`、+0x170 模式槽（创建站=2）/+0x28c 色槽（选中 `0x990000ff`、次级 **0x228888ff** 新钉）/SetAllPoints/隐；ctor 体零 SetTexture＝「原版纹理」问定谳**无纹理**）＋图标 `FUN_6f0a4700`（SetPoint 0.005/0.001、0.019f 见方、七项表）＋角标（字体键 MapListBoxMaxPlayers、**主色 0xFFFCD211**＝`FUN_6f0aa210` 主色站）＋显示名（MapListBoxItem、影 ±0.002f、JustV MIDDLE）。
- **验证**：探针 --write 双跑同哈希＋--check 一致；全量未跑（多窗口令 2026-12-05）；零视觉判读。
- **未决（交后续）**：kind 值填充内环（WorldLoad 解析域）；`FUN_6f76df00`（记录名填充体）；`FUN_6f6f0e90` record+0x18 内环（0x6f6f 域）；战役装载体 `0x6f76dbb0`；观察者 type 3/4/5 语义名；产品写码消费＝屏 9 行锚/显示名/auth kind/介绍折行/高亮纯色承载（E-0317④ 勘误候选 CListBoxItemWar3 归归属窗核）。
- **登记**：e0169.md/e0316.md/e0317.md/e0331.md 四档「增补（S9ROWS-EV）」节＋EVIDENCE 四行增补 token＋TRACKS 四处（总览 TR-GLUE 行/台账末节索引菜单行 116→117/TR-GLUE 待取证⑦闭/TR-GLUE 前沿⑩）＋本节＋任务记录收班。
## 第 118 轮（2026-12-06，M-MISC-W1 菜单纯消费写码窗——MENU-EV3 三件消费：(a) E-0244 事实③勘误 `glue::mousehit::TargetChain::resolve` 改序 capture→active→takeover＋五处旧序注改写；(b) E-0271 增补消费 lansession 门三体纯核族＋loadingpump arm_wait＋evtrt 字段注；(c) E-0238 增补消费 progress 满标度查询门与七站定值；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **(a) 改序刀**：`TargetChain::resolve` 旧序 capture→takeover→active 改真序 **capture→active→takeover**（emu §E1 九组合全表：CAT/CA0/C0T/C00→CAP、0AT/0A0→ACT、00T→TAKE、000→零派发返 None）；五处旧序注改写（头注③、⑧命中定位链目标行、结构体注、方法注、内联测试注，注明「E-0244 事实③ 勘误（MENU-EV3，cdba4aab）」）；内联测试 `target_chain_priority` 旧四断言（含「接管者优先于活动控件」）改九组合全表断言；不受波及面只读核过（router_arms.rs 已真序〔E-0335 先落面〕不碰、route.rs 构造点仅填 active 两序等价、battle_input_e0335/mousehit_e0244/input_mouse_click 全数回归绿）。
- **(b) 静态钉级**：lansession.rs 新增 `provider_attach`（六出口：AlreadyInitialized(6)／UnknownTag(4)／ConstructorFailed(4)／ConnectFailed{code,teardown,arg3_zeroed}／Attached{registered,singleton_write,ret=1}）＋`lan_gate_from_attach`＋`attach_status_byte`（无 provider→0）＋`TAG_SITES` 十站表（§L2 逐站钉 9 站＋`E8_TOTAL_CALLERS=10` 计数钉——第 8 个 LOOP 站无逐站钉不补猜）＋`time_source_secs`（GetTickCount→有符号 dword→{0.0,2^32} 符号修正→×0.001f→f32 秒；f64 域乘有意口径标注）；loadingpump.rs 新增 `arm_wait`（双门→StateSet1/CaptureSetter/Slot7Activate 三步＋remaining>0 起 ArmTimer{tag 2, deadline=now+remaining}；**未接进 pump_case1 事件日志**——既有断言锁 log.last()==BudgetWait，接线点归消费注记）；evtrt.rs 仅 `lan_gate` 字段注；四处「未证」注改写；PROVIDER_TCPN 常量名不改（原版 tag 串 'NPCT' 同 dword，注已补）。
- **(c) 静态钉级**：progress.rs 新增 `bar_value_query`（三重 FLDZ 门逐条判按原序：30 空→desc+0xc 空→(≤1 ∧ arg2&3==0)；记录标量=运行期序列态显式输入不设默认）＋`SLICE_STATIONS_NON_IMM32`（七站 0.0×5/0.05×1/0.1×1，站址沿用模块内无 0x6f 前缀形）＋`SLICE_STATION_HISTOGRAM`（合计 43）；头注「余 7 站未逐站定值」注退役、`new` 注改「满标度=序列表记录 +0x14 标量」、SLICE_005/SLICE_STEP 站数注改合并数；step() 不动不接调用方。
- **预期值机械解析**：全部自三份摘要（e0244b-emu 30 检／e0244b-static 39 检／e0271b-loadgate 49 检）经生成器 `.local/menu-misc-w1/gen_tables.py`（四 helper 网格交叉一致＋直方图合计 43＋tag 计数配平＋时间向量按摘要点名算式合成；不手抄）；新套件 `tests/menu_misc_ev3_consume1.rs` 十测。
- **验证（实际输出）**：见下方「验证结果」；全量未跑（多窗口令 2026-12-05）。
- **沿留移交**：E-0244 c8 激活支/c9 副派链 emu 向量（§E2/§E3）＝game_input 面已取证未消费；E-0271 未决①②／tag 构造器三体/FUN_6f8401f0 注册体/FUN_6f04f010 单例写未逐体建模（出口语义级）；arm_wait 定时器=loadingpump 局部三字段形（evtrt::CaseTimer 屏绑定域本臂未钉屏号不伪造）；E-0238 未决⑤/序列表定位全链（FUN_6f1837e0）未逐体。
- **登记**：e0244.md「消费注记·mousehit 改序刀」＋e0271.md「消费注记二」＋e0238.md「消费注记」（本档首个）＋EVIDENCE 三行开发列 token＋TRACKS 三处（TR-GLUE 挂号句/台账末节索引菜单行 117→118/前沿行 ⓪ 换轮·R116 降此前）＋本节＋任务记录 `.zcode/plans/menu-misc-consume1-20261206.md`。

## 第 119 轮（2026-12-06，PKG-W 出包窗第四班——用户令「重新打包」：第 114 轮包（`453ccdf3…`，源 `f7dbb177`）之后的入库码重出预览包；零码、零 REA job、零新 E-ID、零 War3.exe）
- **取号与开工核**：在档盘面末节第 118 轮（M-MISC-W1）为他窗在途未提交（committed 末节＝117）——本节按盘面取号 119 不占他窗号。用户令「重新打包」为本窗唯一输入；基点 HEAD `35370aa4`（origin 同步后本机 ahead 1、无分叉）；出包前 `window_stage.py sentinel --fix` clean。主目录 `crates/` 多窗在途件照常不入包——第 106/110/112/114 轮同法**隔离树出包**（`git archive`＋`CARGO_TARGET_DIR` 复用主目录 `target/`＋`CARGO_NET_OFFLINE`；零 testdata Junction）。
- **追基实录（一笔）**：首建归档 `d3dae25d`（release 2m57s，磁盘被并行编译拖慢）manifest 被 21:34 落库的 `35370aa4`（HUD-W3 账目核账、纯文档）顶走＝溯源失配作废；二建归档 `35370aa4`——编译 0.49s 零变化（纯文档提交二进制逐位同 `058ae7b8…`），manifest 溯源终成立。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `058ae7b8c4e2b092e67e0eebfbd4af32972d5bf1a6a54904b89cd6744fcb18a6`（10,525,696 B；manifest `source-commit=35370aa4ebd920ee841cc1469a712a539c3dde90`，features `render, fontraster, win32`，build-profile release）。隔离树 `war3rs.ps1 package-milestone` 双跑 `REPRO result=match`（终建首跑 0.49s〔源与缓存同〕／二跑 0.29s；首建全量链 2m57s 产物同哈希）；四方哈希一致＝隔离树 dist／`target/release`／发布 `dist` 三份 exe 全等 `058ae7b8…`；上包（`453ccdf3…`＋manifest）备份 `.local/pkg-r119-20261206/base/`。发布无阻塞（出包时点无目测进程在跑）。
- **相对第 114 轮包的新增面（入库 29 笔，本窗零码零改）**：**菜单码一笔**＝`7b4d7cf8`（第 115 轮 LMCREATE-W：屏 9 速度滑条／值标签／纯色载体消费刀）——菜单可见面新增＝创建游戏屏速度滑条族；菜单取证两笔（`cdba4aab` MENU-EV3 收旧账／`68fa0bbf` S9ROWS-EV 屏 9 列表行渲染取证）不入行为面；battle 十余笔（`996be9e1`＋`d3dae25d` HUD 屏上发射两刀、`e03c698f` FXENV-W、`7e8a3842`/`838eb447` BOOLEXPR-3/4、`6b62b54c` INPUT-EV3、`580ca555` UANIM-EV3、`9498a4de` JGAP-EV 等）＋worldrender 两笔（`28d6a41b` SPLAT-EV／`42f6785e` SPLAT-W 落码）——均不在 menu_preview 链接面。**M-MISC-W1（盘面 R118）在途未提交，不入本包**。打包构建即 `render fontraster win32` 特性组合编译验证（package-milestone 为该组合唯一编译入口），零错；全量未跑（多窗口令 2026-12-05）。
- **登记**：本节、任务记录 `.zcode/plans/pkg-r119-20261206.md`、TRACKS 台账末节索引菜单行（117→119；118 节由其窗在途落）、README 菜单线下一刀句改指本包；EVIDENCE 零改动。隔离树已清（`git archive 35370aa4` 可再生）。

## 第 120 轮（2026-12-06，M-MISC-W2 菜单纯消费写码窗——MENU-EV3 余三件：E-0331 未决③ 装配体纯核／E-0273 增补转发体与 case 表勘误／E-0334 Q6 三纯核；零 REA job、零新 E-ID、零 War3.exe、三刀各自成提交）

- **开工核账**：HEAD `85d1eea7`（派出时）；收班 HEAD 六笔前移（BOOLEXPR-4 R122／HUD-W3 R123／两核账笔／出包窗第 119 轮 `5e674df3`／M-MISC-W1 第 118 轮 `c7e1af11`／UANIM-W4 R124 `704161cc`）——与本窗文件面零交集，共享文档按收班时 HEAD 重建追加；本节号顺延＝120（盘面曾见 118 在途/119 出包，均先落保号，本窗后到顺延）。任务记录 `.zcode/plans/menu-misc-consume2-20261206.md`。
- **刀(a) E-0331 未决③ 消费**（`glue/lansession/lmjoin_sel_e0331.rs` 追加段）：Storm 串三原语纯核（`storm_str_501` 覆写＋NUL 收尾＋cap−1 截断／`storm_str_503` 首 NUL 有界追加＋无 NUL 仅守卫 NUL@cap−1／`storm_str_506` strlen；§R5 六向量位级）＋`storm_str_578_capped` 承载形＋`game_list_row_text` 七站序纯核（键选 obs bit4→ref bit0x16→两假空回落；`(%u/%u)%s`；测宽；截断 max_w=0.3375−宽；#501+#503×3 列装 cap 0x40）。**接线点登记不接线**：「行」缓冲归属未钉＋E-0317 C2 是屏 5 面⇒lan.rs 第 256 行不改（齐备即接，所需＝vtable 归属或唯一调用站＋行缓冲出参/字段定性）。
- **刀(b) E-0273 增补消费**（新子模块 `glue/teamsetup/screen21_forward.rs`＋`teamsetup.rs` 改）：屏 21 转发体纯核＋次表四槽锚＋TeamSetup/PlayerSlot 跳表锚表（§T2/T3 逐项值机械解析）＋内层映射锚（race {1,2,8,4}/tier {0x5a,0x50,0x46,0x3c}/0x2422 工厂）＋case0xb 线性查行环纯核。**case 表勘误采纳**：0xa 非臂（§T2.jt 字节钉）→None、0xb→LinearFindSelect、`EbPerE0273` 撤销；case3/case4 归属按 raw e277a 伪码定谳（`FUN_6f298820`=纯行操作、`FUN_6f298840`=29d1c0+行操作）⇒ `1|2|3→RowOpAt10`、`4→Body14ThenRowOp`——**E-0277 事实② case3/case4 互换＝勘误候选**（归 E-0277 归属窗）；档位表五档不冲突不动。**行域写站四条对拍改**：`RACE_MASK` 0x00ff_ffbf→0xffffffbf（②原文字面）；`set_race` 改「先写 arg 原值＋(arg−1)&~0x40≤0x1f 索引门」（旧「掩码后非位码拒绝」与写序钉相反撤销）；`set_handicap`/`set_color` 补 0x64 尾跳/0xff 工厂特值返回位；TeamSetupEvent 字段随改＋lib 单测与 `menu_de_consume_e0277` RaceSet 锚改（race:0x41）。`fire_playerslot` 返回形不动（ret 4 透传＝引擎 eax 直通面，与写路承载不同面）。
- **刀(c) E-0334 Q6 消费**（新模块 `fdf/fields/listboxitem_apply.rs`＋builders.rs 常量＋listbox_highlight_e0334b.rs 三处注改）：apply[15] 两色支纯核（门 bit0/bit1 独立判、×255→cvttss2si→u8 钳→shl 累或、通道读取序按钉；**通道→shl 装配序＝显式输入枚举 ColourShiftMap 不自拟**——两族先例并存、LISTBOXITEM 体归属未取证，齐备即接）；apply[23] 体序纯核（基 apply→两子对象透传→bit1/bit2 写 def+0x214/+0x20c＝apply[15] 打包源动态供给侧）；`predicate_6f0e2ac0` 四步短路序纯核（闭包注入三体）；builders 增 SetText 整函数 sha 负锚（零 +0x254）＋TEXTFRAME_FRAMED_CTOR（0x6f0ae290，与既有 0x6f0a9000 池对象 ctor 异体同名族）＋vt 0x6f95bcbc＋三子帧槽站。**两件均不接调用方**（apply 表 idx＝FDF 解析域运行期值）；语料两色恒 0 承载不变。
- **验证（定向，全量未跑〔多窗口令〕）**：隔离树 `.local/iso-miscw2`（git archive 85d1eea7＋本窗文件、独立 target、testdata Junction）＝新套件 `menu_misc_ev3_consume2` **11/11**（先红〔E0425〕后绿；§R5 六向量/§T1–T6 静态钉/§X1–X4 静态钉全机械解析自三摘要＋探针）＋定向 19 套件 0 failed（builders_version 5/fdf_factory 11/fdf_fontfields 6/fdf_instantiate 8/font_menusel 22/glue_events 8/menu_de_consume 6/menu_editbox_caret 8/menu_lan 8/menu_lan_ingame 5/menu_lan_subscreen 19/menu_lmcreate 6/menu_skirmish_deep 4/menu_sp_closure 6/menu_text3 17/menu_text_emission 2/mousehit 4/screenmgr_closure 8＋本套件 11）＋`lib glue::` 193/0（含 teamsetup 10/lansession 4）＋`cargo check -p war3 --all-targets` EXIT 0＋rustfmt 十文件全过。测试侧解析器七轮自误如实记（产品零错）；builders 常量撞名两案当轮修（TEXTFRAME_CTOR 既有同名→FRAMED_CTOR；SUBFRAME_254 双行）。
- **登记**：本节＋e0331.md 消费注记四／e0273.md 消费注记二／e0334.md 消费注记三＋TRACKS 三处（TR-GLUE 前沿句／台账末节索引菜单行 119→120）＋EVIDENCE 三行增补 token（E-0331/E-0273/E-0334）＋任务记录。沿留移交＝FUN_6f2c5c80 行缓冲归属（接线点）／apply[15] shl 装配序指令级钉／FUN_6f17fb90 外环真体／E-0277 事实② 勘误候选（归属窗）／hover 文本装配 FUN_6f29f350 与 FUN_6f0aa210（§T7 只登记）。

## 第 121 轮（2026-12-07，出包窗第五班——用户令「结合最新的代码重新打菜单预览包」：第 119 轮包之后的入库码重出 `dist/menu-preview/` 预览包并首次落主仓 dist；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **取号与开工核**：盘面（==committed）末节第 120 轮（M-MISC-W2，`1d12f15c`），本节取号 121。基点 HEAD `4fd9b136`（origin 同步、无分支、工作树净——停令期核账后无新入库）；出包前 `window_stage.py sentinel --fix` clean。
- **现场勘误一笔**：主仓 `dist/menu-preview/` 出包前在盘＝**12-04 10:45 的 OPTIONS-ALIGN 包**（sha256 `97eb7dbc…`，manifest `source-commit=c40976d9`）——第 110/112/114/119 轮四轮隔离树出包的产物均未落主仓 dist（第 119 轮记录所称「发布 dist」实为其隔离树内 dist）；主仓预览包因此落后三天、缺 12-05/06 全部菜单工作。旧包备份 `.local/pkg-r121-20261207/base/`。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `4cfca99594a6f5696efa56b0db3d0506e7fb775ada6e33c613fe0a20ec35af11`（10,493,440 B）；manifest `source-commit=4fd9b136992837d98d0ef597d2637f518b4be342`＝归档提交＝出包时点主仓 HEAD（无追基），features `render, fontraster, win32`、build-profile release。隔离树 `.local/pkg-r121-20261207/tree`（`git archive 4fd9b136`＋`CARGO_TARGET_DIR` 复用主目录 `target/`＋`CARGO_NET_OFFLINE`；零 testdata Junction）`war3rs.ps1 package-milestone` 双跑＝首跑 release 1m05s（20 warning 零错）、二跑 0.33s `REPRO previous=current result=match`；三方哈希一致（树 dist／`target/release`／发布主仓 dist 三份 exe 全等 `4cfca995…`）。
- **相对第 119 轮包（`058ae7b8…`，其树内发布件）的新增面**（`35370aa4..4fd9b136` 入库 12 笔，本窗零码零改）：菜单码五笔——`c7e1af11`（第 118 轮 M-MISC-W1：E-0244 事实③勘误 TargetChain 改序 capture→active→takeover＋E-0271 门三体/arm_wait/时间源纯核＋E-0238 满标度查询门与七站定值）、`fc34e81c`／`a3c06d7e`／`1d12f15c`（第 120 轮 M-MISC-W2 三刀：Storm 三原语＋`game_list_row_text` 行文本装配纯核·屏 21 转发体＋TeamSetup/PlayerSlot 跳表与 case 表勘误采纳＋行域 setter 写序改·apply15/23/谓词三纯核与文本帧小件）；render 面一笔 `c697240b`（TEAMCOLOR-W 队色按键替换——菜单路径 `build_menu` 传 None＝行为零变化，编译入包）；battle 两笔 `704161cc`（UANIM-W4）／`961956a0`（INPUT-W2）——不在 menu_preview 菜单运行面（r119 先例同口径）；其余六笔纯文档（`084971dd`／`c10277dc`／`d0cfb0a7`／`afcd92d0`／`4fd9b136` 账目与派工档代收＋上包提交 `5e674df3` 自身）。
- **验证口径**：打包构建即 `render fontraster win32` 特性组合编译（package-milestone 为该组合唯一编译入口）EXIT=0；全量未跑（多窗口令 2026-12-05）。
- **登记**：本节＋任务记录 `.zcode/plans/pkg-r121-20261207.md`＋TRACKS 台账末节索引菜单行（120→121）＋README 菜单像素面长句包指针段（完整旧句定界替换）；EVIDENCE 零改动。隔离树已清（`git archive` 可再生）；构建日志 `build1.log`／`build2.log` 留 `.local/pkg-r121-20261207/`。菜单线下一刀＝用户对本包（`4cfca995…`，源 `4fd9b136`）的目测回执——重点＝屏 9（创建游戏屏）LMCREATE 四面（速度滑条族/值标签/纯色载体）与第 113 轮编辑框滚动面。

## 第 122 轮（2026-12-07，S9ROWS-W 屏 9 列表行渲染与地图信息区消费写码窗——消费第 117 轮 S9ROWS-EV 四档增补：行锚公式／行子件布局／半边显示名／auth kind 分支／CHighlightFrame 纯色钉值／介绍折行截断；MinimapImage 主链零改复用；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **任务与开工核**：派工令「P1 LAN 创建游戏页（屏 9）写码；消费菜单第 117 轮 S9ROWS-EV 已登记证据，把地图列表和地图信息区的已证行为接入正常菜单入口；第 115 轮已实现速度滑条和值标签，第 121 轮已出预览包」。开工 HEAD `9192a308`；`War3.exe` `487622df…`、`Game.dll` `e04d1716…` 核符（testdata）；台账盘面（==committed）末节第 121 轮 ⇒ 本轮取号 **R122**；共享文档 EVIDENCE/TRACKS 盘面有他窗在途行尾级微差（提交走 window_stage 圈定＋BLOBFILE）。任务记录 `.zcode/plans/menu-s9rows-consume-20261207.md`（证据契约 C1–C7 先于落码）。
- **落码**：`glue/displayname.rs`（新）＝E-0316 闭未决2 半边 `FUN_6f76dfc0` 提取体＋路径缓存（0x6fbee080 承载；装载失败移除不缓存／门旗 0x4000 二次门门败留缓存／0x7c 上限；装载承载＝既有 w3i 解析 cstr_08〔`FUN_6f6f0e90` 沿留〕，门旗承载传 0）；`glue/maplist.rs`＝E-0169 槽 72 布局纯核族（四向内缩 0.013125f／行高 0.02/行距 0/容量/行矩形/滚动条两式）＋E-0317④ 行子件几何（图标 0.005·0.001 偏＋0.019f 见方〔3 MIDDLELEFT→3 MIDDLELEFT＝左沿锚〕/文本距 0.005/角标金 0xFFFCD211/影 ±0.002·±0.001）＋屏 9 行叠层钉面（screen_id==9 门）＋`display_name_cache` 行标题接线（地图项提取/失败回落 title 承载）；`glue/mapinfo.rs`＝`MapInfoDisplay.auth_kind` 显式输入（缺省显式 Unknown=3，kind 值源沿留）＋auth 表线性搜（kind==2=不在表=无图标）＋次级高亮/角标/影钉值＋`map_desc_display_text`（E-0331 闭未决 b 全式：max_lines=(int)(A/B)、行 1 整串支先于 min、逐行 0x200B、'
' 拼接承载、无省略号）；`render/frameui/widgets.rs` `MapListRowOverlay` 增四字段（缺省＝旧承载，他屏零变化）；`menuflow/runtime.rs` 行发射消费新字段（影先主后 `shadow_quads_e0234`）＋屏 9 `MapListBox` 子屏滚动条 slot 72 写站（`MapListScrollBar` 帧）；`menuflow/lan/mapinfo_pane.rs` 顶行认证状态＝`auth_kind` 直传（`AUTH_STATUS_PRESENT` 硬编码退役）＋MapDescValue 折行接线（A=`st.offset_180`、B=帧 FrameFont 字号、C=Layout w1；回退支不折行）；`menuflow/lan.rs` 两构造点补默认字段。**命中行带行为变化一处**：屏 9 `handle_click` 命中域带上顶/底内缩（顶 13.125px 空带不命中行）＝行锚钉面的必然推论，库内 e2e harness `click_row` 同步钉面几何（E-0169 增补注明）。屏 8/11（同族 ListBox/MapInfoPane）、屏 5/6/10/13/14、屏 21 房间列表文本、全局 BLEND α 渗漏＝非本刀（各自轨道）。
- **验证（定向口径；实际输出）**：新套件 `menu_s9rows_consume_e0169` **7/7**（T0 身份门〔Game.dll sha＋s9rows 摘要 blob `2d6e89df…` 锚＋ctor 值站字节恒等＋影换算〕/T1 行锚与容量〔钉值容量 13、行距步长 20px、首行顶＝容器顶+13.125px、他屏旧承载零变化〕/T2 行子件〔图标左沿锚、文本距 5px、角标金、影位移 (2,2)/(1,1)、目录行无角标、选中 0x990000ff〕/T3 显示名〔w3i 名行标题/失败回落/缓存命中不重装/命中行带〕/T4 auth kind〔表四值贴图、kind2 无图标、顶行 shift 两态〕/T5 折行〔A=0 原样、单行整串、折行截断、0x200 上限、无省略号、屏 9 10 行上限〕/T6 滚动条写站读回）；同域定向 `menu_lmcreate_widgets_e0325` 6/6（速度滑条族零回归）＋`menu_lan_subscreen_e0331` 19/19＋`menu_lan_e0325` 8/8＋`menu_maplist_e0316` 5/5＋`menu_maplist_ui_e0317` 5/5＋`menu_skirmish_deep_e0321` 4/4＋`menu_misc_ev3_consume2` 11/11＋`menu_text_emission_e0315` 2/2（fontraster 档 8/8 含顶行宽同源）＋`evidence_index_format` 5/5；lib 过滤 `menuflow::` 62/62＋`glue::` 199/199（含 displayname 6/6）；`fontraster` 特性档六套件全绿（menu_lmcreate 7/7、menu_s9rows 7/7、menu_lan_subscreen 19/19、menu_lan 8/8、menu_maplist_ui 5/5、menu_text_emission 8/8）。全量未跑（多窗口令 2026-12-05）；收班时点他窗在途件（`render/selection_circle.rs`/`tests/battle_fx_env_e0313c.rs`）使整树 `--all-targets` 门暂不可达——本刀触及面 lib＋定向套件在可编译窗口全数实跑绿，提交前再试全量 check（见下）。
- **事故如实记**：收刀前对本刀触及文件跑 `rustfmt --edition 2024`（仓为 edition 2021）＝整文件 import 重排污染八文件——四文件（lan.rs/subscreen.rs/两测试档）走 HEAD 回退＋本刀改动重贴；四文件（glue/mapinfo、glue/maplist、menuflow/maplist、runtime/mapinfo_pane/widgets）外科还原异味 hunk 至 HEAD 风格后逐 diff 核对（minus 行全部＝本刀真改动）；重贴后全批回归重跑绿。
- **未决（交后续）**：kind 值填充内环（WorldLoad 域）/`FUN_6f76df00`/`FUN_6f6f0e90` 装载内环/门旗 `+0x8c` 产面＝沿留（kind 显式输入维持）；次级高亮框显示条件不在库（只钉 0x228888ff 与构造面）；角标数值源（`entry+0x254` 填充体）不在已登记证据（players=0 承载维持）；字体键→字号绑定链未消费；折行体内环 `FUN_6f17fda0` 行布局沿留（承载口径 E-0331 明示）；屏 8 `ListBoxWar3` 子屏滚动条写站同族未接线；MapArchiveEntry 归档解码与 `.mmp` 叠加＝E-0321 未决①原样；E-0317④/E-0316 勘误候选（CListBoxItemWar3 类名、`FUN_6f76dba0` 别名）归归属窗。下一刀＝重打包目测（屏 9 行锚/显示名/auth 图标/介绍折行/速度滑条族五面并观）。
- **登记**：本节＋任务记录（契约/验证/登记三节回填）＋e0169/e0316/e0317/e0331/e0321 五档消费注记＋EVIDENCE 五行增补列 token（E-0169/E-0316/E-0317/E-0331/E-0321）＋TRACKS 三处（TR-GLUE 可写刀挂号句/前沿行 ⓪ 换轮/台账末节索引菜单行 121→122）＋README 菜单线下一刀句不动（出包窗口径）。
## 第 123 轮（2026-12-07，PKG-W 出包窗第六班——用户令「重新打包」：第 121 轮包（他机 dist）之后的入库码重出预览包（本机 dist 上一包＝第 119 轮 `058ae7b8…`）；零码、零 REA job、零新 E-ID、零 War3.exe）
> **撞号并档注（2026-12-08 合并）**：本节为本机 2026-12-07 刀（源提交 `ffcd68fe`，基点 `1130636d`），与他机 2026-12-08「第 123 轮」（下节，源 `1baae3dd`）两机撞号并档；后继轮次（第 124 轮起）引用「第 123 轮」均指他机节。
- **取号与开工核**：盘面（==committed）末节第 122 轮（S9ROWS-W）——本节取号 123。基点 HEAD `1130636d`：开工 `git fetch` 见本机落后 origin/main 14 笔（他机过夜推进对局台账至 R150），入档文件与主目录在途件零重叠→`sentinel --fix` clean 后 `merge --ff-only origin/main` 快进（无分叉），再行归档出包。主目录在途件照常不入包——第 106/110/112/114/119 轮同法**隔离树出包**（`git archive`＋`CARGO_TARGET_DIR` 复用主目录 `target/`＋`CARGO_NET_OFFLINE`；零 testdata Junction）。
- **两机 dist 勘清**：`dist/` 不入库不同步——第 121 轮包（`4cfca995…`，源 `4fd9b136`，第五班）落于**他机** dist（其节「现场勘误」所见 12-04 包系他机盘面，与本机四轮隔离树发布不矛盾）；本机 dist 在盘为第 119 轮包（`058ae7b8…`，源 `35370aa4`）。本包（源 `1130636d`）为 R121 包后继（含其后全部入库码），发布落**本机** dist。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `c219e8735957cedb1c04a86da870cc573f98b218ab7641fd0d02e99d28919714`（10,522,624 B；manifest `source-commit=1130636d89727996f242e8de4783dcd3f6dd0bf0`，features `render, fontraster, win32`，build-profile release）。隔离树 `war3rs.ps1 package-milestone` 双跑：首跑 EXIT=0（release Finished 2m22s，19 warning 零错）`REPRO first-run`→二跑 EXIT=0（0.29s）`REPRO result=match`；manifest 溯源＝归档提交＝出包时点主仓 HEAD 逐字相等；四方哈希一致（隔离树 dist／`target/release`／发布 `dist`）；上包备份 `.local/pkg-r123-20261207/base/`。发布无阻塞（无目测进程在跑）。
- **相对第 121 轮包的新增面（源 `4fd9b136`→`1130636d`，本窗零码零改）**：**菜单码＝第 122 轮 S9ROWS-W（屏 9 列表行渲染与地图信息区——对用户 12-06 回执「这个是war3的创建游戏的内容和当前的菜单预览包差距很多啊」的第一批消费响应）＋listboxitem 测试修正（`a78c8e14`）**；架构窗 R1–R4 重构落库（softfloat/cvtt 下沉 math、seqreq 迁顶、旧世界接缝销账等）并**全量收口在档**（4413 例＝4409 过＋4 既有红挂）；battle 九笔（对局台账 R142–R150：HUD-W5 屏上发射面、JGAP Q2/Q4–Q8 系列、UANIM-W5 死亡站、INPUT-W3、FXENV-EV4/5/6、存读档交界、E0292-W 等）；worldrender SELVIS-EV／SELCFG-W；验收闸口建档（五层闸口＋D1–D6 映射）。battle/worldrender 不在 menu_preview 链接面；架构重构触及渲染与数学公共层（编译面已由打包构建覆盖 `render fontraster win32` 组合，零错）。全量未跑（多窗口令 2026-12-05，未见解除令文；架构窗全量收口为其窗口径）。
- **登记**：本节、任务记录 `.zcode/plans/pkg-r123-20261207.md`、TRACKS 台账末节索引菜单行（122→123）、README 菜单线下一刀句改指本包（保留第 121 轮回执句原文）；EVIDENCE 零改动。隔离树已清（`git archive 1130636d` 可再生）。
## 第 123 轮（2026-12-08，出包窗第六班 PKG-W——用户回执「创建游戏点击进去还是没有显示地图那些内容，不是改过好几遍了嘛」诊断＋重出包：屏 9 全链产物级驱动读数复验；零码、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读〔读数＝机械墨迹/方差普查〕）

- **取号与开工核**：盘面（==committed）末节第 122 轮（S9ROWS-W，`c9b28e9c`），本节取号 123。诊断期工作树 menuflow 六文件有他窗 rustfmt 残留级 import 重排（未提交，零行为差，本窗零卷入）；出包基点 HEAD `1baae3dd`（归档时点主仓 HEAD，显式钉提交防并窗推进）。
- **诊断定谳（症状根因＝包旧非码旧）**：dist 包 sha `4cfca995…`（源 `4fd9b136`，12-07 09:34 出）早于 R122 消费刀（`c9b28e9c`，12-07 11:54）两小时——用户 12-06 回执所触发的屏 9 五面修复从未进过任何已发布包；本窗两代包同场景驱动对照（旧 `4cfca995`／新树构建）列表行均画出＝数据/渲染链无回归，用户观感差异全部来自包版本。
- **初始态语义核（进屏无选中＝原版钉面非缺陷）**：偏好空→`Maps\` 根枚举（E-0325③）＋自动选首非目录项（`FUN_6f29b820`，E-0317①）——安装语料 Maps 根仅 4 目录→无非目录项→无选中→信息区空＝证据钉面必然表现；注册表偏好核＝HKCU `Warcraft III\Map` 六值全空串（排除偏好毒化）。
- **产物级驱动读数**（离屏驱动 `menu_preview`＋隔离运行根 `runroot`〔语料复制件＋Download 放 DotA v6.83d.w3x〕，全程窗口零出屏 on_screen=0，读数＝机械墨迹行/方差普查非观感）：屏 9 入场列表 4 行墨迹带（R122 钉几何顶带 13.125px、行距 20px）；双击下行 `MAPLIST-DBLCLICK descend dir=Download`；选 DotA 行＝全宽选中带（0x990000ff）＋顶行地图名（y=40..56）＋介绍三行折行（y=214..254）＋建议玩家/尺寸值（y=264..288）全出。小地图框体画、内部空平＝**E-0321 未决①沿留如实呈现**（DotA 内嵌 `war3mapMap.*`→`MapArchiveEntry` 支→`placeholder_tex()` 返 None→占位不落；归档内真图解码与 `.mmp` 叠加未落码）——非本窗新伤，交后续取证消费窗。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `e30ad3a9841b773c9d8428fc3379ea3b3ee1e5ee21e88fe046603e3ebfb3f902`（10,502,656 B）；manifest `source-commit=1baae3dd6dcbad108daa2d1858f67927de9dd539`＝归档提交；features `render, fontraster, win32`、build-profile release。隔离树 `.local/s9-repro-20261208/pkg2`（`git archive 1baae3dd` 显式钉提交）＋独立 `CARGO_TARGET_DIR=.local/s9-repro-20261208/pkg-target`（不共主目录 target，多窗纪律；首跑冷建 EXIT=0、19 warning 零错）；二跑 0.20s 空转＝同源双跑 match（exe hash 不变 `e30ad3a9…`）。发布事务＝暂存哈希核→旧包备份 `.local/s9-repro-20261208/dist-backup/`→原子上位→回读核一致；dist 内仅 exe+manifest（黑名单零违反）。
- **发布包复跑**：`drive_map5.py` 驱动**发布 dist exe** 全链同读数（选中带/顶行名/三行介绍/数值区与 target 构建逐项一致）＝R121「发布包复跑同场景」口径闭合；另核屏 8/9 双代包列表几何差（R122 钉几何顶内缩前后读数在档）。
- **验证口径**：打包构建＝`render fontraster win32` 特性组合编译 EXIT=0；全量未跑（多窗口令 2026-12-05）；零 crates/ 触碰。
- **登记**：本节＋任务记录 `.zcode/plans/pkg-r123-20261208.md`＋TRACKS 台账末节索引菜单行（122→123）＋README 菜单线包指针段（完整旧段定界替换）＋EVIDENCE 零改动。菜单线下一刀＝用户对本包（`e30ad3a9…`，源 `1baae3dd`）屏 9 五面目测回执；E-0321 未决①小地图归档解码取证消费窗待派。


## 第 124 轮（2026-12-08，SP4-LEFTPANEL-W 屏 4 档案板石台消费写码窗——用户回执「单人模式左侧还是没有背景框啊」附截图：定谳＝`refresh()` 帧走查 `widget_overlay` 链屏 4 落 `None`，StandardTitleTextTemplate 族无显式宽高 ⇒ 无自适应求解器时标题帧布局未解 ⇒ ProfilePanel 自它出发整条锚链 SlotQuadEval 哨兵不入表 ⇒ 三枚 `StandardMenuSmallButtonBaseBackdrop` 石台（Button1-SmallBorder）＋编辑框背板（bnet-inputbox-back）帧级 quad 零发射；唯一锚根 SelectProfileBackdrop 幸存＝截图「选择(S) 有台、删除(D) 悬空」机械解释；文字出字走独立自适应通道故文字在）——
- **落码**（`crates/war3/src/menuflow/runtime.rs` 单文件 +155）：`widget_overlay` 链新增 `cur == 4` 臂接 `WidgetRenderOverlay::adaptive`（fontraster 真测／非 fontraster `adaptive(None)` 估测回退）；他屏零波及（屏号门）。查库命中即引＝E-0315 C1（自适应求解器契约）＋E-0334/E-0317 C2/C4/E-0166 读法（零 REA job 零新 E-ID 零 War3.exe）；资源抽件=War3xLocal SinglePlayerMenu.fdf（10,184 B）/StandardTemplates.fdf（42,243 B）read_effective 复核。
- **验收**：新套件（lib 内测）`sp4_profile_panel_backdrops_walk_with_adaptive_overlay` 先红后绿双证（撤修复＝DeleteProfileBackdrop 石台 quad 缺失红）；隔离树 lib `menuflow::` 65/65＋同域六套件（lmcreate 6/lan_subscreen 19/all_screens 5/s9rows 7/editbox_caret 8/campaign_scroll 5）50/50；`cargo check -p war3` 绿＋rustfmt 单文件幂等 CRLF 守恒；主目录 lib 测试目标含他窗在途红（turnsync 迁移中）＝本窗零触碰、定向验证全走隔离树。
- **产物级读数**（离屏驱动 R104 配方，两跑全程 on_screen=0）：基线=包 `e30ad3a9…`：delete_pad (141.4,142.9,163.2) ink0.993／add_pad (176.0,180.2,230.0) ink0.996／select_pad (71.7,75.9,92.2) ink0.619／editbox (167.5,168.2,194.5) ink1.000＝三区域悬空；修复版：delete_pad (85.7,87.4,107.5) ink0.622／add_pad (106.2,108.7,147.7) ink0.625／select_pad 不变（已渲染件零波及）/editbox (87.8,87.8,98.4) ink0.610＝四区域翻转；TEXTURE-LOADING-MISS 双跑 0；两跑 SCREEN-SWITCHED from=2 to=4 path=delayed-main-0x250 一致。
- **登记**：EVIDENCE E-0315 行增补 token「消费注记六（12-08 屏4档案板链详见档）」＋`docs/evidence/e0315.md` 消费注记六节＋任务记录 `.zcode/plans/menu-sp4-leftpanel-20261208.md`＋本节＋TRACKS 菜单行（123→124）。沿留＝屏 2/7/15 同型 None-overlay 面未排查／ProfilePanel 档案列表行与编辑框交互另窗／屏 4 角层模型运行期画面未复验。全量未跑（多窗口令 2026-12-05）。出包接续＝第 125 轮（源=本刀提交）。

## 第 125 轮（2026-12-08，出包窗第七班 PKG-W——R124 屏 4 档案板石台修复随包发布：自归档提交 `489897d1` 隔离树 `.local/sp-leftpanel-20261208/pkg`（独立 `pkg-target`，多窗纪律）重出包——首跑 EXIT=0 release 1m42s（19 warning 零错）exe `0ddbecbb1b9aac12b033ac04d0950de8dc257991e2ddb159d38405f4cd6a856a`；二跑 0.21s 空转＝同源双跑 match（REPRO 同文件口径）；发布事务＝旧包两件备份 `.local/sp-leftpanel-20261208/dist-backup/`（`e30ad3a9…`／`84c47f08…`）→`os.replace` 原子上位→回读逐字节 MATCH；manifest `source-commit=489897d161835737d5aaa62031da74bd353236d4`＝归档提交＝出包时点主仓 HEAD；发布件驱动复核＝屏 2→点 SP 钮→`SCREEN-SWITCHED from=2 to=4 path=delayed-main-0x250`、TEXTURE-LOADING-MISS 0、四区域读数 delete_pad (85.7,87.4,107.5) ink0.622／add_pad (106.2,108.6,147.7) ink0.625／select_pad (71.7,75.9,92.2) ink0.619／editbox (87.8,87.8,98.4) ink0.610 与 R124 隔离树修复版逐项一致（add_pad g 108.6/108.7＝动画场景像素 0.1 级漂移）＝三石台＋编辑框背板落位复核；dist 黑名单零违反〔仅 exe+manifest〕）——
- **登记**：本节＋任务记录 `.zcode/plans/pkg-r125-20261208.md`＋TRACKS 台账末节索引菜单行（124→125）＋README 菜单线包指针段（完整旧段定界替换）；EVIDENCE 零改动、零 crates/ 触碰。验证口径＝打包构建 `render fontraster win32` 特性组合编译 EXIT=0＋双跑同哈希；全量未跑（多窗口令 2026-12-05）。菜单线下一刀＝用户对新包（`0ddbecbb…`，源 `489897d1`）屏 4 左面板目测回执；R124 沿留随包（屏 2/7/15 同型 None-overlay 面/ProfilePanel 档案列表行与编辑框交互/屏 4 角层模型运行期画面）＋E-0321 未决①小地图归档解码取证消费窗待派。

## 第 126 轮（2026-12-08，MENU-MINIMAP-W 屏 9 `MinimapImage` 归档真图与 `.mmp` 图标叠加消费写码窗——闭第 123 轮诊断所指「E-0321 未决①小地图归档解码消费窗」：把 E-0321 Q3 四路链／E-0329 Q4 光栅叠加接到局域网创建游戏屏地图选择的正常入口；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉模型/OCR/截图推断）

- **取号与开工核**：派工令「在 war3rs 开发菜单地图小图，参考基点 main `5b6c6a39`，把已有契约接到屏 9 创建游戏正常地图选择路径」。开工 HEAD `5b6c6a39`（末节第 125 轮）⇒ 本轮取号 **R126**；`War3.exe` `487622df…`、`Game.dll` `e04d1716…` 核符（testdata）。任务记录 `.zcode/plans/menu-minimap-consume-20261208.md`（证据契约 C1–C5＋七项验收向量先行）。收班时点 HEAD 已前移 `666dcaab`（他窗 R184 对局线落地）——共享文档 EVIDENCE/TRACKS 走 BLOBFILE 自最新 HEAD 构造仅含本窗增量。
- **证据回读（零新 job）**：E-0321③ Q3-E3..E6（四路＋占位 `0x6f975d14`）、E-0321 Q3-S2 候选常量、E-0325⑤/ E-0252⑤ 体级链序（`FUN_6f6fe6d0` 后缀循环 `0x6fa53854={".tga",".blp"}`；`FUN_6f6ee3d0` 只挂 Preview 支失败回退族 `FUN_6f6f0640→FUN_6f6ef6b0→FUN_6f6ee3d0`）、E-0329④ Q4（`.mmp` 记录 16B／着染 `(icon*color)/255`／`clamp(coord-8,0,dim)`／严格 f32 alpha 保 `dst.A`）、Q4-S2 五键 `WorldEditArt`、E-0112 事实①（BGRA→RGBA 重排＝上传域）、E-0057（U16 位复制扩展）。**勘正一处**：`MINIMAP_PREVIEW_CANDIDATES` 原把 `Map.blp` 排在 `Map.tga` 前，与后缀循环序相反 ⇒ 改为 `Preview.tga → Preview.blp → Map.tga → Map.blp`。
- **落码**：新 `menuflow/minimap.rs`（`MinimapBitmap` 双域〔叠加 `bgra`／上传 `payload`〕＋`texture_key`＝`mapminimap://<entry>/<w>x<h>/<crc32>`／`MinimapImageSource` 四路／`decode_minimap_image`／`compose_minimap_bitmap`／`resolve_minimap_image`／`load_icon_art`／`is_map_bottom_entry`；文件头四段契约＋三未决）；`glue/mmp.rs`＝`MinimapIconArt`（`Loaded`/`PendingScaling`/`Absent` 三态）＋`MinimapIconArtCache`（五槽）＋`art_texture_candidates`＋`IconArtAbsent`；`glue/mapinfo.rs`＝`minimap_entry_overlays_mmp`＋`WorldEditLookupTable.world_edit_art`（`[WorldEditArt]` 节）；`menuflow/maplist.rs`＝`MapMinimapReadFn`＋装载体四字段＋`refresh_minimap_image`（屏 9 门内，随 `tick_map_info` 同拍）＋`Clear` 支清空＋`MINIMAP-IMAGE`/`MINIMAP-ART` 审计行；`menuflow/lan/mapinfo_pane.rs`＝`MapInfoPaneSync`＋`sync_map_info_pane_with_minimap`（**既有两入口签名与返回值不变**）；`render/frameui/widgets.rs`/`walk.rs`＝`MapMinimapOverlay`＋发射环（`texture_index` 身份键＋`intersect_px`）；`menuflow/lan/subscreen.rs`＝载荷预插环（`load_cache_misses` 命中即跳过链读）；`runtime.rs`＝屏 9 取 `minimap_source()`，屏 8/11 传 `None`（占位面零变化）。
- **落码期自纠两处**：① 上传域——初版把叠加域 BGRA 直接入载荷缓存，核 `rgba8_payload` 对 `Pixels::Bgra` 走 `bgra_to_rgba`（E-0112 事实①，上传格式 `0x1908 = GL_RGBA`）⇒ 会红蓝互换，改双域承载；② 图标缓存开链入参形态——初版 `format!("{}\\", gamedir)` 与装配期 `normalize_gamedir`（canonicalize `\\?\` 形）不同形 ⇒ 装载器早退 `applied=0`，改走同源形并加 `MINIMAP-ART-ERROR` 审计行。
- **验证（定向口径；实际输出）**：屏 9 三测入 `menuflow::lan::subscreen::tests`——`t_screen9_minimap_texture_from_map_archive_preview_then_map_bottom`（正常入口 A/B/C 三段：Preview `war3mapPreview.tga` 256×256 `!mmp_overlaid`／key `…/21f41d08` → Map 底图 `war3mapMap.blp` `records=25 applied=11`／key `…/842fd668`／叠加中心像素 `[00,c0,20,ff]`＝记录[14] `0xff20c000` 着染、底图原字节 `[4e,23,15,ff]`、改写 718 B → A→B→A 身份键复用；三段均「恰一枚 `mapminimap://` quad＋`dst`＝`MinimapImage` 帧矩形＋帧载荷＝上传域字节」）、`t_screen9_minimap_failure_continuation_and_placeholder`（解码拒绝续走／全候选缺席落占位）、`t_screen9_minimap_hidden_flag_and_cleared_selection`（`.w3i flags` 位 0 体内唯一 4B 定位改写＋重解析自证 ⇒ 占位；无有效选中 ⇒ `Cleared` 零叠层）。套件：lib `menuflow::` **68/68**＋`menu_skirmish_deep_e0321` **19/19**＋`menu_sp_closure_e0329` **7/7**＋`menu_lan_subscreen_e0331` **4/4**＋`menu_s9rows_consume_e0169` **6/6**；`cargo check -p war3 --lib` EXIT=0（21 warning 全为他窗在途件既有面）；`rustfmt --edition 2021 --check` 本窗八件 0 hunk（`maplist.rs` 仅余他窗 import 块一处既存偏差，零触碰），行尾逐文件与 HEAD 同档无翻转（`--numstat` 2..436 行/件）。全量未跑（多窗口令 2026-12-05）。
- **资源面（本机语料实测）**：`[WorldEditArt]` 定址 `UI\WorldEditData.txt`（`UI\MiscData.txt`／`WorldEditGameStrings.txt` 零命中）；五键源尺寸 Gold 8×8／NeutralBuilding 8×8／StartLoc 16×16／CreepCampSmall 16×16／CreepCampLarge 32×32 ⇒ 装载器读数 `slots=2 pending_scaling=3`；DotA `war3map.mmp` 408 B／25 条（`{1:14, 2:11}`）⇒ 仅槽 2 可叠故 `applied=11`（type1 因槽 1 挂起缩放不叠）。
- **未决（本窗登记，不猜）**：① 单档内「读成功但解码失败」是否等同「装载失败」（证据只到装载器返 null 粒度；产品按同一续走支承载）；② `FUN_6f7082b0` 16×16 缩放滤波体级（8×8 放大／32×32 缩小）＝独立取证窗；③ `[WorldEditArt]` 键在 3 档运行时配置中的合并优先级（本机仅单档命中）。沿留＝`slot.payload_cache` 按内容 `crc32` 建键，切图长期驻留各自载荷（缓存回收归全局渲染窗）。
- **登记**：本节＋任务记录（契约/落码/勘误/实跑四节）＋e0321/e0329 两档消费注记（R126）＋EVIDENCE E-0321/E-0329 行增补列 token（BLOBFILE 自 HEAD 构造）＋TRACKS 台账末节索引菜单行（125→126）与前沿行；屏 4 档案板／对局 HUD 小地图／全局渲染／出包零触碰（各归其窗）。

## 第 127 轮（2026-12-08，MENU-PARTICLES-PREF-W 菜单背景 PRE2 粒子偏好应用时机消费写码窗——把 Video 的 Particles 偏好接到菜单背景 PRE2 发射器的正常窗口流程；参考基点 main `bd8ce1ab`，开工 HEAD 前移至 `2d4fd2e5`〔他窗 SPLAT-W3 落地〕；纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉/OCR/截图推断）

- **证据回读（零新 job）**：E-0326 增补一 事实⑥⑦（`0x6fb689ec` 初值 `1.0f`；写链 `FUN_6f023310(0x0b)→FUN_6f76f700→FUN_6f19a2c0`；四档 `0.25/0.50/0.90/1.0f`，`RIBB` 零消费）＋消费注记二/三（`prefs::particles_scale`、`Model3dRenderer::apply_particles_pref` 已落码）；E-0127 case `0xb` 批量应用序；E-0315 Options 提交路径；E-0272 增补·刀二（`FUN_6f28c880` OK 差异检测含 `+0x248↔pref 0xb`，仅确认且差异时应用）；E-0289 事实⑤（载入 ListSelect 族对 `0xb` 只调视觉刷新）；E-0121 事实④（OK 写集/取消回滚集均无 `0xb`）。
- **时机定谳**：生效面只在 Options **OK 确认**且与已存值不同（E-0272 刀二）；载入/读取不应用；取消不应用；弹窗选值本身不应用（产品弹窗提交 `case: None`，无 `PrefApplied{0x0b}`）。引擎开局批量应用触发点未闭（E-0175 未决⑥）⇒ 契约维持「从未应用 = `1.0f`」。
- **落码（限 `crates/war3/src/menuflow/window.rs`，+134）**：新增 `BackgroundParticlesPref`——`observe(log, control_value)` 以日志边沿识别 OK/Cancel：`PrefWritten`＝确认侧、`RollbackRead`/`UiRefreshed`＝取消侧、`DelayedWrite{screen:3,value:2}` 为两路共同尾站（E-0127 批量应用序），两侧互斥置位、尾站双清；确认支仅在 `control_value` 与 `ScreenSwitched{to:3}` 基线快照**不同**且不同于已应用档时产出新档（复现「差异才应用」）。`MenuApp::frame` 在 `pump_case_timers` 后消费新档 → `Model3dRenderer::apply_particles_pref`；渲染器首挂/重建支在 `attach_particles2` 后按 `applied()` 重放最近确认档；`None` 保持 `PARTICLE_DENSITY_UNAPPLIED_INIT=1.0f`，临时编辑与取消不改发射率。**RIBB 仍零消费**。
- **交接记录（产品接口缺口）**：产品事件流不能直接读出「偏好已应用」——OK 只发 `PrefWritten`＋写集（无 `0xb`）、载入只发初值读取、弹窗 `case: None`、产品 OK 处理器未镜像 E-0272 的 11 对差异检测；本窗在 `window.rs` 内以「`PrefWritten` 边沿＋`DelayedWrite{3,2}` 尾站＋基线差异」仿真该语义。若后续 `evtrt`/runtime 增设 `PrefApplied{0x0b}` 或 OK 差异对表，本状态机可退化为直接消费事件；开局批量应用触发点仍归取证面。
- **验证（定向口径；实际输出）**：`menu_particles_e0326` **11/11**（新 3 测：`window_particles_pref_initial_edit_confirm_cancel_e0326`／`window_particles_pref_four_tiers_and_mount_rebuild_e0326`／`warp_renderer_particles_pref_confirm_cancel_rebuild_e0326`——四档 f32 位型、初始未应用 `1.0f`、确认后生效、取消不变、重建按已应用档恢复；末测走真实 `MainMenu3d_exp.mdx`＋安装 BLP＋warp 设备）；同域回归 `render_w19_ribb_geoset_prefs` **6/6**、`prefs_apply_e0127` **17/17**、`menu_options_widgets_e0315` **6/6**；`cargo check -p war3 --features render --lib` EXIT=0（21 warning 全为他窗在途件既有面）与 `--features "render fontraster win32" --bins` EXIT=0；`evidence_index_format` 5/5。隔离 `CARGO_TARGET_DIR=.local/menupref-20261208/target`（首跑 LNK1104 共享锁瞬时、重跑全绿）。全量未跑（多窗口令 2026-12-05）。
- **登记**：本节＋任务记录 `.zcode/plans/menu-particles-pref-20261208.md`＋`docs/evidence/e0326.md` 消费注记四＋EVIDENCE E-0326 行增补 token（BLOBFILE 自最新 HEAD `2d4fd2e5` 构造）＋TRACKS 台账末节索引菜单行（126→127）与前沿行；屏 4 档案板窗/角层与对局模型粒子挂载/天气/岸波/PREM 零触碰（归各窗）。

## 第 128 轮（2026-12-08，SP4-PROFILE-W 屏 4 档案板交互消费写码窗——派工令「打通 NewProfileEditBox→AddProfile/DeleteProfile 已证实分支」；消费 E-0122 事实④／E-0273 事实⑤／E-0166 事实②／E-0315 事实⑤／E-0334 事实②③；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉模型/OCR/截图推断）

- **开工核**：开工 HEAD `bd8ce1ab`；`War3.exe` `487622df…`、`Game.dll` `e04d1716…` 核符（testdata）。台账盘面末节第 126 轮 ⇒ 本轮取号 **R128**（原拟 127；同批他窗 `bc312b36` MENU-PARTICLES-PREF-W 先落 127 ⇒ 本节让号取 128）。生效 FDF 两份复核（`SinglePlayerMenu.fdf` 10,184 B `d8bb1230…`／`StandardTemplates.fdf` 42,243 B `5abcba7a…`）：`NewProfileEditBox` 无 `EditMaxChars`/`EditText` 覆盖 ⇒ 15 字上限与空串初值来自槽 55 载体调用；字号 0.015 来自 `StandardEditBoxTextTemplate` 的 `EditTextFrame` 通道。任务记录 `.zcode/plans/menu-sp4-profile-20261208.md`（契约 C1–C7 先于落码）。
- **落码**：新 `menuflow/sp_profile.rs`（`ProfileBoardState`＝`EditBoxState`＋`field_204`＋`directory`/`selected` 端口＋`add_button_enable_write`＋三审计字段；`new_name`/`handle_press_at`/`handle_char`/`handle_edit_key`/`add_from_edit`/`delete_from_selection`/`text_overlay`/`caret_overlay`/`editbox_rect_px`；`ProfileBoardOutcome` 五支；内测 9 枚）；`menuflow/runtime.rs`＝`sp_profile` 字段＋`feed_profile_char`/`feed_profile_key`（屏号与弹窗双门，含 `menuflow/window.rs` 接线要求注记）＋`pump_sp_profile`（筛 `Dispatched{screen:4,case:7|8}` 逐 case 调两体，`PROFILE-*` 审计行）＋`pump_batch` 钩子＋光标泵/`caret_visible_now` 屏 4 臂＋`refresh` 屏 4 叠层填 `editbox_text`/`editbox_caret`＋crate 内新测一枚；`menuflow/mouse.rs`＝屏 4 编辑框获焦臂＋`consume_click` 屏 4 候选域改 `layout_px_rects_with_widgets`（叠层同源）；`menuflow/assemble.rs`/`menuflow.rs`＝装配与挂模块；`glue/cases/single_player.rs`＝档案族证据常量段（两体 VA/弹窗实参/档案链/取串缓冲/行名偏移/编辑框三注册站与两 Setter/`0xf`/空串/`[+0x204]`）＋case 0x07/0x08 两行 summary 按体级精化（去掉旧摘要误标的「POPUP 0x200」措辞）。
- **两处机制发现（本刀必须解决的前置阻塞）**：① 屏 4 不在 `route_case` 域（`case_for_screen` 无 4），实走 `evtrt::dispatch_single_player`，case 7/8 落 `other =>` 的 `Recorded` 臂——消费改以 `dispatch()` 前置 push 的 `ActionEvent::Dispatched{screen:4,case:7|8}` 边沿驱动，**未改分派表**；② `consume_click` 原用无叠层的 `layout_px_rects`，而屏 4 `StandardTitleTextTemplate` 族无显式宽高（R124 定谳）⇒ 三钮 RECT 缺表，首跑实测 `MOUSE-HIT-MISS screen=4 reason=no-registered-control-at-point`，Add 钮永不可命中——改与 `refresh` 的 `cur == 4` 臂同源求解面后 `MOUSE-CLICK-FIRED screen=4 case=0x7 name=AddProfileButton` 即通。
- **落码期自纠三处（如实记）**：① 使能写语义越证——初版把 `(**[+0x284]+0x10c)(0)` 派生为「禁用添加钮」布尔，证据只给实参 `0`（语义未证）⇒ 改 `add_button_enable_write: Option<u32>` 原样承载；② 槽 21 `0x209` 在游标居尾返 `false`（`delete()` changed 语义，与屏 8 同形），测试初版误断言 `true`，改为 `false` 并注依据；③ 早前编辑把 `sp_profile` 字段行与屏 9 字段的 `///` 注释放到同一行（编译不报、rustfmt --check 抓到），已拆回。
- **验证（定向口径；实际输出）**：`cargo check -p war3 --lib` **EXIT=0**（22 warning 全为他窗在途件既有面；本窗两 feed 方法在窗口接线前无调用方，按 `mouse.rs` 同形先例挂 `cfg_attr(not(test), allow(dead_code))`，不新增告警）；lib `menuflow::sp_profile` **9/9**、`menuflow::runtime::tests` **5/5**（含新测，实跑审计链 `SCREEN-SWITCHED from=2 to=4`→`MOUSE-CLICK-FIRED case=0x7`→`CASE-DISPATCHED`→`PROFILE-ADD-ACCEPTED name="Hero" chain=[6f214220,6f209e60,6f229930,6f2de470,6f2f0f60] button_enable=0 mode_notify=(1,1)`）；集成 `menu_sp_pages_e0320` **4/4**、`menu_editbox_caret_e0315` **8/8**；`--features fontraster` 定向 `sp4_profile_board` **1/1**；`rustfmt --edition 2021 --check` 本窗 `sp_profile.rs`/`runtime.rs` 零 diff（`mouse.rs` 仅余三处他窗/既有缩进偏差，未触碰）。全量未跑（多窗口令 2026-12-05）。构建隔离＝主目录 `target/` 被他窗两笔 `cargo test` 持锁（共享冲突 os error 5），按 R124/R125 先例用 `CARGO_TARGET_DIR=target/r127` 只跑本窗定向目标。
- **未决（八条，不造替身）**：编辑框三注册站语义（回车只登记读数不派发）／`[+0x204]` 字段语义／`FUN_6f0aedf0` 新名域体（端口＝本屏编辑框正文）／两处取串本地化键（`popupface` 无屏 4 站点⇒`request_popup(4,..)` 返 `None`，请求不下发）／档案行生成与 `FUN_6f291d50` 真身／确认后实际删除与落盘（E-0026）／屏 4 编辑框初始焦点站／`(+0x10c)(0)` 的 0 语义与命中候选使能落面。
- **登记**：本节＋任务记录（目标/证据/契约/落码/自纠/验证/未决/沿留）＋e0122「消费注记」＋e0166「消费注记三」＋e0273「消费注记三」＋e0315「消费注记七」＋e0334「消费注记四」＋EVIDENCE 五行增补列 token（E-0122/E-0166/E-0273/E-0315/E-0334，BLOBFILE 自 HEAD 构造）＋TRACKS 台账末节索引菜单行（126→127）与 TR-GLUE 前沿行。**他窗在途件未卷入**：`menuflow/runtime.rs` 内屏 8/11＋走查站的 `editbox_face_view` 出字面改动（12-08 用户名中文方框窗）与 `lan.rs`/`window.rs`/`EVIDENCE.md` E-0275 行同窗改动均留在工作树，不入本窗提交（runtime.rs 以 BLOBFILE 自 HEAD 构造仅含本窗增量）。
## 第 129 轮（2026-12-08，EDITBOX-CJK-W 编辑框缺省档中文出字面消费写码窗——用户报障「菜单里面创建游戏进去的输入框（用户名称）输入中文显示的是方框框」；消费 E-0334 事实①/契约 C1·C4＋E-0275 事实②⑦；纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读〔验收＝图集放置键机械断言〕）

- **开工核与断面恢复**：原窗调度暂停打断于提交前；恢复窗复核在途件完整性后收尾。台账盘面（==committed）末节第 128 轮（SP4-PROFILE-W `5d087305`）⇒ 本轮取号 **R129**。余留在途面归属盘定＝本窗四件（`render/atlas/providers.rs` ＋22 `editbox_face_view`／`menuflow/runtime.rs` 六 hunk ＋16·−5〔屏 8/11 直发站＋通用叠层正文/光标/滚动测宽〕／`menuflow/lan.rs` ＋46 e2e 测／`docs/evidence/e0275.md` ＋9 消费注记）＋EVIDENCE E-0275 行 token；`docs/EVIDENCE.md` 工作树为陈旧基副本（余六行 E-0122/E-0166/E-0273/E-0315/E-0326/E-0334 与 HEAD 已提交 token 相抵）＝BLOBFILE 自 HEAD 字节构造仅携 E-0275 行；`render/terrain_cliff_fallback/index_body.rs`＝他窗在途件零触碰零卷入。runtime 混交随 SP4 面 `5d087305` 落库自然解除（其提交后本面 hunk 即纯净）。
- **根因（全在库，零新取证）**：编辑框主文字帧 `+0x254` ctor 终态柄/字号＝0、本地屏 `PlayerNameEditBox`/`GamePortEditBox` 语料无 `EditTextFrame`（E-0334 事实①/契约 C1·C4）⇒ 出字按父链落缺省档；中文语料 `UI\war3skins.txt` `[Default]` 六键全＝`Fonts\dfst-m3u.ttf`（E-0275②⑦，zh-CN）⇒ 缺省档 face＝dfst；既有 `cjk_takeover` 门只判「帧字体名非空且≠主 face」——编辑框无名可判恒 false；产品四处编辑框出字站传主 face（FRIZQT 无汉字）⇒ 汉字取 FT2 `.notdef` 方框。
- **落码**：`AtlasGlyphProvider::editbox_face_view()`（CJK face 在场⇒`FaceView{cjk=true}`＝dfst；缺席＝主 face 降级如实豆腐，不造替身；与 FDF TEXT 帧 `cjk_takeover` 门语义分离不改）＋四处出字站换面（屏 8 正文/屏 11 正文/通用叠层正文·光标/滚动测宽——光标与前缀同面保落点一致）；不改字号链（`EditTextHeight`/缺省 0.012）/栅格/图集打包/版本串等无名代码建帧。
- **验证（恢复窗复跑实数；原窗先红后绿实录在 e0275.md 消费注记）**：新测 `menuflow::lan::tests::e2e_lmjoin_player_name_chinese_glyphs_come_from_cjk_face`（fontraster 门内真档语料：进屏 8 输「玩家」→bit31 带面标记键「玩」「家」有放置、主 face 同字键无放置）ok；`menuflow::` lib 过滤（fontraster）**80/80**（较原记录 70 增量＝R126/sp4 落库测试，全绿）；`font_cjk_atlas_e0275` **3/3**、`menu_editbox_caret_e0315` **9/9**、`menu_text3_e0334` **17/17**、`menu_text_e0334` **13/13**、`evidence_index_format` **5/5**；`cargo check -p war3 --features fontraster --lib` EXIT=0（测试构建即编译验证）。隔离 `CARGO_TARGET_DIR=.local/editbox-cjk-20261208/target`。全量未跑（多窗口令 2026-12-05）。
- **登记**：本节＋TRACKS 台账末节索引菜单行（128→129）＋TR-GLUE 前沿 ⓪ 换轮＋EVIDENCE E-0275 行增补 token「缺省档出字面＝dfst（编辑框中文）」（BLOBFILE 自 HEAD 字节构造单行替换）＋e0275.md 消费注记＋任务记录 `.zcode/plans/menu-editbox-cjk-20261208.md`（补轮号与登记节）；`docs/evidence/e0334.md` 消费注记四系 SP4 面 R128 件已随 `5d087305` 落库，本窗零改。
- **沿留**：编辑框字号链（`EditTextHeight`/缺省档 0.012）不变归字号取证面；HUD 局内聊天框（hudframes）字体面不在本刀；其它无名字代码建帧（版本串等）是否同受 `[Default]` 映射覆盖未逐帧取证（E-0275② FRIZQT 回退链口径）。

## 第 130 轮（2026-12-08，MENU-EV9 菜单线纯取证窗——R129（EDITBOX-CJK-W `9814dcdb`）沿留三项清账：①编辑框字号链（EditTextHeight/FrameFont/缺省 0.012）②HUD 局内聊天框字体面（E-0333 域交叉）③其它无名代码建帧逐帧普查——零桥 Capstone＋uc_emu32 真字节对拍，零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

- **取号与开工核**：开工 `HEAD = 9814dcdb`（末节第 129 轮）⇒ 本轮取号 **R130**；`War3.exe` `487622df…`、`Game.dll` `e04d1716…` 核符（testdata）。任务书示「`docs/evidence/e0334.md` 消费注记（EDITBOX-CJK-W，R129）」——实核 R129 消费注记落 `e0275.md` L240–247＋任务记录，`e0334.md` 消费注记四为 R128（SP4）件，按任务书落档 `e0334.md` 增补（MENU-EV9）节。探针×2：`evidence/parsers/menu-ev9-static-corpus.py` → 摘要 36/36（7609B，sha256 `b6d2a2db…c509e9b5`）；`evidence/parsers/menu-ev9-emu.py` → 摘要 28/28（4579B，sha256 `1fed295e…bf4bd8f3`）；均 --write 双跑同哈希、--check 逐字节一致。任务记录 `.zcode/plans/menu-ev9-20261208.md`。
- **问① 字号链定谳**：全 4 档 MPQ 168 份 FDF `EditTextHeight`＝0、`FontHeight`＝0（子串＋正则双通）；本地/UI 编辑框 9 件全枚举，屏 4/13/EscSave 三件带 `EditTextFrame`（0.015 链路来自 `StandardEditBoxTextTemplate`），屏 8/3/11 三件零字体属性。字号写方三条真字节钉：`FUN_6f0854e0`（EditTextHeight def+0x190|=0x20、+0x1d4=h）／`FUN_6f082000`（FontHeight def+0x190|=1、+0x194=h）／`FUN_6f075cb0`（FrameFont def+0x50|=4、+0x74/+0x8c/+0x94）；apply[10] 位 0x20（FUN_6f0b0500 全 .text 恰 1 站 0x6f093965）先于 EditTextFrame（@0x6f093a1a→FUN_6f095a50）。`FUN_6f09cea0`（SetFontHeight）全 .text 恰 11 站零屏幕槽 55；`FUN_6f0b02e0`（8 帧 SetFontHandle）死体。
- **问① 核心定谳（屏根继承链）**：`StandardFrameTemplate`＋`BattleNetFrameTemplate` 均含 `DecorateFileNames`＋`FrameFont "MasterFont", 0.015, ""`；本地屏根 11 个（LMJoin/MainMenuFrame/OptionsMenu/SinglePlayerMenu/Skirmish/CampaignMenu/CustomCampaignMenu/LMCreate/LMLoad/LoadSavedGameScreen/ViewReplayScreen）＋BattleNet 2 个全 `INHERITS` 挂上。执行台真字节闭环（FUN_6f06ea10→FUN_6f0959a0→真字节父链）：INHERITS 真拷贝 `+0x50` 位 4＋`+0x54`＋`+0x8c`＋`+0x94`＋`+0x74`；`FUN_6f0959a0` 四门组合（Decorate ∧ FrameFont 位 ∧ `[0x6fbb9ca8]!=0`）→ `FUN_6f2b7040` 解析实名→`SetFont`；**屏根 apply 后 `+0x30`＝实名 face、`+0x34`＝0**。Y=600 屏 8 场景真字节父链分支 2 → 高＝`FUN_6f17fb40`＝f32(f32(15/600)×0.6f)=0x3c75c290（0.015f 位型）、柄＝屏根 `+0x30`；Y=768 量化回算 0x3c733334≠0.015f；EditTextHeight 分支 1（真字节 0.018f）压倒父链、柄独立；裸根（CTitle）分支 4 → `DAT_6fbe3b74[0]`、高＝`FUN_6f175f10[0]`×0.6＝0.02×0.6＝0.012f（0x3c449ba6）。**产品承接归后续写码窗：屏 3/8 编辑框字号应从缺省档 12px 升屏根链 15px，屏 11 ChatEditBox 走槽 55 FontHeights\ChatroomChatEditBox=0.015**（屏 4 已在 R128 落 0.015 与本链同值）。
- **问② HUD 聊天框定谳**：`UI\MiscUI.txt`（槽 0xd）有效源 War3Patch 6348B sha256 `d9ed958d…4696f3b`；`[Misc] FontTexture=dfst-m3u.ttf`＋`[ChatFonts]` 5 档（0=dfst/1=dffn_b31/2=frizqt/3=tt5500m_/4=DFHeiMd）＋`[FontHeights]` 15 键钉值（`ChatEditBar=0.013`/`ChatHistory=0.011`/`WorldFrameChatMessage=0.013`/`ChatroomChatEditBox=0.015` 等）。`FUN_6f2a1f40`（偏好 0x4e→ChatFonts→回退 MasterFont）真字节 4 支全对拍。`CChatEditBar` ctor `FUN_6f37f380` 真字节全链：`[+0x1e0]`＝**CChatEditBox(vt 0x6f98fb7c)**（ctor FUN_6f37f790→FUN_6f288fa0→**FUN_6f0ae290** 继承 CEditBox 8 帧）→`SetMaxChars=0x7F(127)`→`FUN_6f2a1f40`→`FUN_6f0b0350(8 帧, buf, 0.013, 0)`→`FUN_6f0ae8a0(8)`→4 帧 FIXEDSIZE；`[+0x1e4]` 标签走 `FUN_6f324ad0("ChatFont")`→dfst@0.013。**结论：CChatEditBox 字链＝`[ChatFonts]` 偏好档（`FUN_6f2a1f40`）≠ `skins [Default]`（R129 编辑框 `editbox_face_view` 的缺省档口径）——两套独立映射**；屏 11 `GameChatroom ChatEditBox`（SLASHCHATBOX）＝`FUN_6f2a1f40`＋`FontHeights\ChatroomChatEditBox=0.015`＋`MaxChars=254`（≠ HUD 0.013/127）；`WorldFrameChatMessage`（CGameUI +0x3ec）与 `CLogDialog ChatHistory` 同走 `FUN_6f2a1f40` 链路不同字号（0.013/0.011）。
- **问③ 无名建帧普查＋两记勘误候选**：**勘误一（E-0275③）**：`DAT_6fbb9ca8` 全镜像恰 36 处引用（E-0275③ 误搜 `fb` 漏检）；**唯一写站 `0x6f090bc0: mov [0x6fbb9ca8], ecx; ret`**、**唯一调用站 `0x6f2a7951 ∈ CGlueMgr ctor FUN_6f2a78c0`**（`0x6f2a78f9 mov ecx, 0x6f2b7040` 前置）⇒ `DAT_6fbb9ca8`＝`FUN_6f2b7040`（skin 解析回调）在 CGlueMgr 构造期即静态安装，**E-0275③「恒 0 死支」「静态无安装方」结论对本机原版二进制不成立**。`FUN_6f2b7040`（len 0x3b，sha256 `37c7625abae12931…`）真字节 3 支对拍（命中→FUN_6f324ad0→Ordinal_503 strncpy；未命中/空键→*buf=0）。**勘误二（E-0096②）**：`FUN_6f175f20` 全镜像恰 **4 站**＝FRIZQT 两站＋**`FUN_6f0280e0` 读 `Misc\FontTexture` 两站（0x6f028361/0x6f028371）**→`FUN_6f153e10("Fonts\%s")`→`FUN_6f175f20(0/1)` **覆写全局缺省槽 0/1 为 dfst@0.012f**（执行台真字节：释放旧 FRIZQT 柄→创建 dfst 柄）；E-0096②「FRIZQT 无条件装载」对本机 zh-CN 语料**不完整**——装载后即被 `[Misc] FontTexture` 覆写为 dfst（**R129 `editbox_face_view`「缺省档=dfst」的机制实证非仅 skins `[Default]` 一路**）。**`FUN_6f0a9560` 43 站 28 宿主 100% 穷尽划分**：类I-显式 Skin（20 宿主 31 站，全部后续 FUN_6f324ad0→FUN_6f09ce60 或 FUN_6f2a1f40→FUN_6f0b0350）；类II-控件内建走父链（5 宿主 9 站：IME/CEditBox 5 帧/CTextButtonFrame/CTextFrame 列表项列/CTextArea）；类III-裸建帧父链（2 宿主 2 站：CTitle "Warcraft III"、CMainMenu `"%d.%d.%d.%d"` 版本串 @+0x24c）；工厂壳 1 站。`FUN_6f0a9000` 恰 3 站（FUN_6f0a9560/CListBoxItem/CTimerTextFrame）。`"FRIZQT__.TTF"` 全镜像仅 2 处引用（FUN_6f175e20＋FUN_6f0ca1d0 惰性 CMessageFrame，后者控制台消息队列专用非主菜单线）。**产品承接**＝类II+III 共 **11 站**（含版本串等）出字也应走 dfst（屏根链 ~0.015 或缺省档 0.012 按屏根有无 StandardFrameTemplate 分流）——R129 沿留句「版本串等走 FRIZQT」勘正为「走 dfst（两路）」。
- **登记**：本节＋任务记录＋`docs/evidence/e0334.md` 增补（MENU-EV9）节（30 行 CRLF 追加）＋EVIDENCE.md E-0334/E-0275 两行增补 token＋TRACKS 台账末节索引菜单行（129→130）与 TR-GLUE/TR-FONT 前沿句（三共享档 BLOBFILE 自最新 HEAD 字节构造、CR 守恒 1=1；台账 LF 直列追加）；`evidence_index_format` 5/5 绿。沿留＝①`[ChatFonts]` 1..4 档 glyph 真实装载与探针②`[FontHeights]` 未列键③`CTimerTextFrame` 类身份④屏 3/8 编辑框字号 12px→15px 与屏 11 0.015/版本串 dfst 产品承接写码窗⑤`[Default]` 四键逐键消费者。全量未跑（多窗口令 2026-12-05）。
## 第 131 轮（2026-12-08，PKG-W 出包窗第八班——用户令「重新打包」：第 125 轮包（源 `489897d1`，他机 dist）之后的入库码重出预览包（本机 dist 上一包＝第 123 轮 `c219e873…`）；零码、零 REA job、零新 E-ID、零 War3.exe）
- **取号与开工核**：盘面（==committed，本机与 origin/main 同步）末节第 130 轮（MENU-EV9）——本节取号 131。基点 HEAD `0b98f2fe`；出包前 `window_stage.py sentinel --fix` clean；主目录在途件照常不入包——第 106 轮以来同法**隔离树出包**（`git archive`＋`CARGO_TARGET_DIR` 复用主目录 `target/`＋`CARGO_NET_OFFLINE`；零 testdata Junction）。两机 dist 沿第 123 轮节勘清（`dist/` 不入库不同步：R125 包在他机盘、本机在盘为 R123 包）。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `f60b967480559b60406565c269b0732f49dc023d7455a7df4037e11f139394d8`（10,584,576 B；manifest `source-commit=0b98f2fe6b1a72153643184fd78a530c72c02922`，features `render, fontraster, win32`，build-profile release）。隔离树 `war3rs.ps1 package-milestone` 双跑：首跑 EXIT=0（release Finished 1m24s，19 warning 零错）`REPRO first-run`→二跑 EXIT=0（0.25s）`REPRO result=match`；manifest 溯源＝归档提交＝出包时点主仓 HEAD 逐字相等（出包窗口内两机均无新提交）；四方哈希一致（隔离树 dist／`target/release`／发布 `dist`）；上包（`c219e873…`＋manifest）备份 `.local/pkg-r131-20261208/base/`。发布无阻塞。
- **相对第 125 轮包的新增面（源 `489897d1`→`0b98f2fe`，crates 触及 57 文件，本窗零码零改）**：**菜单码四窗**＝第 126 轮 MENU-MINIMAP-W（屏 9 `MinimapImage` 归档真图＋`.mmp` 图标叠加——第 123 轮诊断所列 E-0321 未决①消费面）、第 127 轮 MENU-PARTICLES-PREF-W（菜单背景 PRE2 粒子偏好应用时机改接）、第 128 轮 SP4-PROFILE-W（屏 4 档案板交互：`NewProfileEditBox`→AddProfile/DeleteProfile 链）、第 129 轮 EDITBOX-CJK-W `9814dcdb`（编辑框缺省档中文出字——用户报障修复）；第 130 轮 MENU-EV9 纯取证零码；battle 21 笔（feat 13／fix 3／docs 5）＋worldrender／账目若干（明细见提交链）——battle/worldrender 不在 menu_preview 链接面。打包构建即 `render fontraster win32` 特性组合编译验证（package-milestone 为该组合唯一编译入口），零错；全量未跑（多窗口令 2026-12-05，未见解除令文）。
- **目测重点（本包）**：屏 9 小地图区（归档真图＋图标叠加）；屏 4 档案板（左面板背景框〔R124 修复已随第 125 轮包发布〕＋档案列表行/编辑框交互）；创建游戏编辑框**中文出字**（R129 报障面）。
- **登记**：本节、任务记录 `.zcode/plans/pkg-r131-20261208.md`、TRACKS 台账末节索引菜单行（130→131）、README 菜单线下一刀句改指本包；EVIDENCE 零改动。隔离树已清（`git archive 0b98f2fe` 可再生）。

## 第 132 轮（2026-12-08，LAN-CHATROOM-W——用户回执「菜单创建游戏进去这里面的选项还没有做嘛」→ 屏 11 `GameChatroom` 四块补齐：E-0321 增补 TEAMSETUP-EV 取证＋`TeamSetup`/`PlayerSlot` 真控件 5 组交互菜单＋`war3map.wts`/`.w3i` `TRIGSTR_` 展开＋屏 11 小地图归档真图＋屏 8/11 CJK 直发出字；零 REA job、零 War3.exe）
- **取证增补（E-0321 TEAMSETUP-EV，零桥 PE32+Capstone+Unicorn，零新 E-ID）**：`evidence/parsers/probe_e0321b_teamsetup_ui.py` → `evidence/summaries/e0321b-teamsetup-ui.txt`（14/14 PASS，2,136 B，sha256 `b6b26f05d1f23123f11a8e5bb0e11c553d753da48e49f33f283c0393fb9cfad6`，`--check` MATCH）。钉定：① `FUN_6f2994a0` `NameMenu` 5 项键、`FUN_6f28d2e0`↔`FUN_6f28d390` 6 态双射、`FUN_6f29cfe0` 12/12 显隐矩阵；② `FUN_6f2998f0` 标准平铺（`y=-0.0025`、步长 `-0.025`）vs 自定义势力分组（`y=+0.0025`、金色 `0xfffed312` 标题＋黑影 `(+0.001,-0.001)`、`COLON_OBSERVERS`/`TEAM_FORMAT`/`.w3i` 势力名）；③ `FUN_6f29eac0` `TeamColorMenu` 上下翻向门与 `0.08f`/`0.0025f` 几何；④ `FUN_6f76e060→FUN_6f6f0de0→FUN_6f6d7e70→FUN_6f6f0860→FUN_6f6c9280` 原地 `TRIGSTR_` 展开（miss→`DAT_6f950d90` 空串，非前缀保留）。
- **落码四面**：
  1. `crates/war3/src/mapload/wts.rs`＋`glue/mapinfo.rs`＋`menuflow/maplist.rs`：`WtsTable::parse`/`expand_in_place`（单源复用 `world_runtime::quest_board::trigstr_index`）、`parse_map_info_from_w3i_and_wts`、`MapLobbyMeta`/`parse_map_lobby_meta`、`load_lobby_meta_for`、`resolve_minimap_for`——消除地图列表/`MapInfoPane`/`TeamSetup` 中的 `TRIGSTR_` 原始键。
  2. `crates/war3/src/glue/teamsetup.rs`＋`menuflow/lan_net.rs`＋`menuflow/lan/teamsetup_ui.rs`：真 `PlayerSlot.fdf` 10 子帧（`DownloadValue` 补行高 `0.025` 保全水平锚链、隐藏 3 内嵌下拉帧、`ReplaceableTextures\TeamColor\TeamColor{:02}.blp` 队色贴图）、双路排布与自定义势力金色标题、5 组控件弹出菜单（`Name`/`Race`/`Team`/`Color`/`Handicap`）＋悬停＋`FUN_6f282960` 权限门＋房主 `host_sync_slots` / 客机 `client_request_slot_change` 网络同步。
  3. `menuflow/lan.rs`＋`assemble.rs`＋`mouse.rs`＋`runtime.rs`：创房/入房同步 `MapLobbyMeta` 与 `MinimapImageSource`（复用 R126 屏 9 归档真图＋`.mmp` 叠加链）、刷新期合成 `TeamSetup` 真控件、屏 8/11 直发文本切到 `provider.editbox_face_view()`（`dfst-m3u.ttf` CJK 面消除方块 `□`）。
- **验证**：纯提交树（`git archive HEAD`＋本笔 19 件，独立缓存）实跑 `menu_chatroom_teamsetup_e0321` 6/6＋库内定向（`mapload::wts` 1/1、`glue::teamsetup` 10/10、`menuflow::lan::` 20/20）＋同域回归（`menu_lan_e0325` 8/8、`menu_lan_subscreen_e0331` 19/19、`menu_skirmish_deep_e0321` 4/4、`menu_sp_closure_e0329` 6/6、`evidence_index_format` 5/5）合计 79/79 全过＋`cargo check -p war3 --features "render fontraster win32" --bin menu_preview` EXIT 0；全量未跑（多窗口令 2026-12-05）。
- **登记**：本节＋任务记录 `.zcode/plans/menu-chatroom-teamsetup-20261208.md`＋`docs/evidence/e0321.md` 增补＋7 件共享/交叉文件均自 `HEAD` 构造 `BLOBFILE` 提交（不卷入并行窗 `MENU-FONT-W` 与宽屏 `UiScale` 在途草稿，盘面他窗改动零覆写）。
## 第 133 轮（2026-12-08，OPTIONS-LEFT-PANEL-W 选项页左侧面板/背景框同步与重进复位纯消费写码窗——用户回执「菜单的选项进去，左侧的背景框没有显示出来」附截图；消费 E-0016／E-0167②／E-0306 增补二／E-0315；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **取号与开工核**：提交前核最新 `HEAD`（`74b8fa75`）末节已为第 132 轮（`LAN-CHATROOM-W`，`b58a82ab`）——本节顺延取号 **133**；任务记录 `.zcode/plans/menu-options-left-panel-20261208.md`。在独立缓存 `.local/opt-backdrop-fix-20261208/target` 上基于最新 `HEAD` 纯净隔离树合并复验（`LAN-CHATROOM-W` 改动集中于 `mouse.rs` L203/216/403 与 `runtime.rs` L1895..3124，与本刀零交集），全部 10 份已有文件走最新 `HEAD` `PATH=BLOBFILE` 外科落库（不覆写主目录并发并行窗改动）。
- **根因定谳（承接第 105 轮，纯静态实证）**：复核 `Game.dll`（`e04d1716…`）`COptionsMenu` ctor `FUN_6f288df0`（`[+0x16c]=3`）、`slot55` `FUN_6f2902c0`（`0x6f290634/08e7/0af0` 对 `+0x1fc GameplayPanel/+0x234 VideoPanel/+0x26c SoundPanel` 全调 `vt+0xd0` 隐藏、`0x6f290b48` 对 `OKButton (+0x29c)` 调 `vt+0x10c(0)` 禁用）与 `slot3` `0x6f296850`（`case 0x15` 仅显 `OptionsControlLayer (+0x17c)`；`case 0/1/2` 前缀 `0x6f2969a4/c0/dc` `OKButton->vt+0x10c(1)` 启用→`FUN_6f29cb60(0/1/2)`→`FUN_6f28c790(1)` 驱动 TopLeft `Options Morph (59)`→`Options Stand Alternate (60)` 降落左石板 `G[26..31]`），查明三处消费缺陷：① `OptionsWidgetsState::assemble` 与 `MenuRuntime::pump_batch`（`.unwrap_or(0)`）在入场 `selected_tab == None` 时违规抢先展开 `GameplayPanel`，而角层仍停在 `Options Stand (57)`（`G[26..31]` `KGAO=0.0`），致左侧表单控件悬空浮于无底板的 3D 背景上；② `enter_options_controls` 重进屏 3 未调 `tab_seq.unload()` 与面板复位，二次进入残留旧 `selected_tab` 致同 tab 命中 `NoOpSameTab` 锁死左石板；③ 屏 3 未选 tab 时未将 `OKButton` 纳入禁用门。
- **落码（6 件）**：`crates/war3/src/menuflow/options_widgets.rs`（`active_tab: Option<u8>`、新增 `sync_active_tab(arena, Option<u8>)`、`assemble` 初值 `None` 全隐三面板、`editbox_text_overlay` 判 `self.active_tab != Some(tab)`）；`crates/war3/src/menuflow/runtime.rs`（`enter_options_controls` 调 `tab_seq.unload()`＋`sync_from_prefs`＋`sync_active_tab(None)`；`pump_batch` 撤 `.unwrap_or(0)`；`walk_and_load_with_widgets` 加 `options_ok_disabled` 将 `OKButton` 入 `disabled_frames`）；`crates/war3/src/menuflow/mouse.rs`（`registered_candidates` 同步禁用未选 tab 的 `OKButton`）；`crates/war3/src/menuflow.rs`（三处既有测点 `OKButton` 前先点 `SoundButton`＋新增端到端回归 `options_entry_hides_left_panels_disables_ok_and_reentry_resets_tab_seq`）；`crates/war3/tests/font_cellplace_e0150.rs`（显式展开 tab 0 再测对齐）；`crates/war3/tests/menu_options_widgets_e0315.rs`（`t1` 补入场三面板全隐与零 editbox 叠层断言）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：基 `c6cd8dfa` 9 组定向套件 137/137 全绿；换基最新 `HEAD`（`74b8fa75`）合并 `LAN-CHATROOM-W` 后复验 `cargo check -p war3 --lib --bins` 与 `--features "render fontraster win32" --bin menu_preview` 均 EXIT=0、`--lib menuflow::` 79/79、`menu_options_widgets_e0315` 6/6、`game_client_menu_mouse` 9/9、`evidence_index_format` 5/5 EXIT=0。
- **沿留**：点击 tab 后 1.0 s `CEventTimer tag 0x11` 延迟显现与切换 tab 三段墙钟泵（`0xf`→`0x12`→`0x11`）、以及 `OptionsControlLayer` 入场 `case 0x15` 淡入时序仍沿留，归后续定时器动画耦合刀。
- **登记**：本节＋任务记录＋`docs/evidence/e0315.md` 消费注记八＋`docs/EVIDENCE.md` E-0315 索引尾 token＋`docs/TRACKS.md` 台账末节索引（132→133），全走最新 `HEAD` `PATH=BLOBFILE` 提交。

## 第 134 轮（2026-12-08，宽屏分轴快修刀·单窗收尾——用户回执「menu_preview 最大化后很多东西对不上」＋MENU-FONT-W 在途代收）

- **根因与落码**：2D UI 布局此前单轴定标（W/0.8 同时映射横纵）与菜单背景 3D 角层 `ortho(0,0.8,0,0.6,500,-500)` 分轴投影失配（E-0297 增补注记六／E-0313 C1/C4／E-0306 契约 5／E-0224／E-0234）；`fdf/layout.rs` 新 `UiScale{x,y}`（uniform/from_host 单源）＋`SlotQuadEval::solve_xy`；frameui 五站／atlas emit／glue maplist·widgets／menuflow 全站（runtime FPS·版本串·Logo·DialogWar3·编辑框发射族、mouse 全命中路径、options/maplist/sp 滑条·容器、lan 四屏 TeamSetup 行高·弹层翻向·边框 X/Y、text_measurer Rc<Cell<UiScale>>、window.rs minimized 0×0 不钳 1×1＋Outdated 重配）；4:3 位等价＝旧单轴 API 全保留兼容包装。
- **MENU-FONT-W 代收（用户令：全窗已停未完收尾）**：MF-1/2/3 全接线（新 `font/misc_ui.rs`＋`font/screen_root_chain.rs`、atlas/providers 两 face_view、frameui/widgets resolve_editbox_font_height_in_tree、屏 3/8 屏根链字号、屏 11 ChatEditBox misc_ui 链；新套件 `menu_font_chain_e0334` 6/6）；其计划档随件入库。
- **收班事故**：其 pre-R133 旧底稿把 01f6feba（R133）静默回退三处（options_widgets active_tab/sync_active_tab、runtime 入场 init＋unwrap_or(0) 旧形、mouse.rs OKButton 点击门丢失）——三方合并（base 74b8fa75）恢复＋mouse 门按 HEAD 补回；`menu_font_chain_e0334` t2 摘要解析标记 "("→"(0x" 对齐已提交摘要真格式。
- **验证（定向；全量未跑——多窗口令＋用户令当日收尾提交）**：cargo check 三特性 lib+tests+menu_preview 均 EXIT=0；lib 过滤族 329/329＋集成 26 套件约 203 测 0 红。
- **沿留**：宽屏真机像素复测（1920×1080）留用户；dist 重建按需；`docs/evidence/e0334.md` 等详情档消费注记未追加（代收件按盘面入库，注记归后续账目窗补）。
- **登记**：本节＋任务记录 `menu-widescreen-scale-20261208.md`＋`docs/EVIDENCE.md` E-0297/0313/0315/0321/0334 行尾 token＋`docs/TRACKS.md` TR-GLUE 行与台账末节索引（133→134）；代码刀先行 `ff6bdc06`。

## 第 135 轮（2026-12-09，MENU-EV10 菜单线纯取证窗——E-0334 增补 MENU-EV9 沿留①②③三项清账：①[ChatFonts] 字体链 FUN_6f2a1f40 族全分支/键构造/越界回退＋四档语料在档性与可读两件 cmap 全点覆盖②[FontHeights] 四版本 42 键全谱＋读原语三件＋306 站普查对称差③CTimerTextFrame 双 vtable 完整 RTTI 九链＋68 槽恰 2 槽覆写＋工厂/ctor/dtor 闭链——零桥 Capstone＋uc_emu32，零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

- **开工核**：两机分叉对齐——origin/main 快进 16 笔（R132/R133/R134 与六窗收割在案），本机多窗在途旧底稿自 `backup/inflight-20261209` 保全后由远程终版覆盖（保留远程令）；`Game.dll` sha256 `e04d1716…` 核符；台账末节第 134 轮，本班取号 **R135**（本机任务书预认 R131 已被出包窗 PK-W 占用，顺延）。
- **产出**：探针×2 `evidence/parsers/menu-ev10-static-corpus.py` → `evidence/summaries/menu-ev10-static-corpus.txt`（**73/73 PASS**，18,023B，sha256 `537c325e…b476`，--write 双跑同哈希、--check 逐字节一致）＋`evidence/parsers/menu-ev10-emu.py` → `evidence/summaries/menu-ev10-emu.txt`（**23/23 PASS**，5,158B，sha256 `58bad168…6e99`，双跑同哈希）；详档 `docs/evidence/e0334.md`「增补（MENU-EV10）」节（A/B/C/D 四节＋落码契约三条）。
- **验证（定向；全量未跑——纯取证窗零 crates/ 触碰）**：两探针 --check 双跑逐字节一致；`evidence_index_format` 5/5。
- **沿留**：pref 0x4e=0/2/3（dfst-m3u/frizqt/tt5500m）真字体字节面（war3.mpq 块压缩超本机解析器族，待他机 Storm 全量通道）；语料△代码 9 键间接读站；slot3 else 支 `FUN_6f299180` 真体逐句与 `BattleNetValueTextTemplate` 模板展开（均归 TimerDialog 归属窗）。
- **登记**：本节＋任务记录 `menu-ev10-20261208.md`（§7 执行回填）＋两份本机历史任务书收编（`menu-w10-20261208.md`→MENU-FONT-W 代收 R134 `ff6bdc06`；`battle-input-fhdrv-w-20261208.md`→INPUT-W5 R196 `ced392e1`；均头部注记远程收割归属、留底不再执行）＋`docs/evidence/e0334.md` 增补节＋`docs/EVIDENCE.md` E-0334 行尾 token＋`docs/TRACKS.md` 台账末节索引（134→135）；共享档全走 BLOBFILE 自 HEAD=`6b7b5b01` 字节构造。


## 第 136 轮（2026-12-09，选项页动态下拉数据源刀 OPTIONS-POPUPS-W——用户回执「菜单里面的有选项的又很多下来选择的与原版对不上」）

- **根因与落码**：交互机制（展开/悬停/点选/分辨率确认弹窗）为 E-0315 契约既有面，差异＝三个动态填充下拉的数据源是占位假数据（ResolutionMenu 硬码 5 条 4:3 封顶 1600x1200／ChatSupportMenu 单条／ProviderMenu 单条硬码）。补录 **E-0337**（十七批 REA job，Ghidra 桥热后逐批）钉死原版机制后消费落码：新 `menuflow/host_display.rs`（GDI 路径 0 转录＝`EnumDisplayDevicesA(NULL,0)` 只取第一显示设备＋`EnumDisplaySettingsA` 全模枚举＋门 bpp∈{16,32}∧宽≥640＋去重键 (宽,高,bpp,p0 恒 0) 同键保留 |refresh−75| 最小；谓词/择优复用 `devchain::backend` 单源 `gdi_mode_accepted`/`cache_hit_keeps_new`）；`ResolutionMenu` 项名 `%dx%dx%d` 全表尾插＋项字号恒覆写（行数>0x16→位型 0x3c03126f 紧凑档/否则 0x3c343958）；选择 init=`FUN_6f29be20` 四元组（先选 0，id3=adapter 组维≠0 零匹配，撤旧 w/h 近似回退与 hz 误读）；`ProviderMenu` 固定三项 `Dolby Surround`/`Miles Emulated 3D`/`Creative Labs EAX2 (tm)`（偏好 0x17 缺省 2→默认选中 EAX2 项）；确认提交 refresh 改写偏好 id4（旧 id3=adapter 误标勘正；原版 case 0x17 只写表索引，偏好写入时机=未决⑤）；`ChatSupportMenu` 维持单条「默认的」（ChatFont 配置键活读=未决③，MENU-EV10 R135 E-0334 增补交叉印证 `FUN_6f2a1f90/6f2a1fb0` 键面）。
- **勘正**：E-0315 事实④「stride 0x1c +0=refresh」字段名误标——+0=p0 组维（adapter 维、源行恒 0），refresh 在 +0x14（去重择优维）；e0315 消费注记九收口注记，E-0337 事实③钉死。
- **验证（定向；全量未跑——多窗口令）**：新套件 `menu_host_display_e0337` 4/4；同域回归＝menu_options_widgets_e0315 6/6·menu_text_e0334 13/13（t11 ResolutionMenu 覆写字号新期望＋t4 refresh 非匹配维勘正期望）·menu_text_emission_e0315 2/2+8/8·menu_editbox_caret_e0315 8/8·font_cellplace_e0150 7/7·menu_font_chain_e0334 6/6·evidence_index_format 5/5·menu_all_screens_seq_e0306 9/9·game_client_menu_mouse 5/5·lib menuflow:: 79/79；cargo check lib+tests 默认与 win32 门 EXIT=0＋bins render/fontraster EXIT=0；E-0337 探针 31/31 双跑同哈希（6063ee6e…）。
- **沿留**：ChatFont 配置键活读面（E-0337 未决③）；`CMenu+0x1e4=1` 字段语义（未决②）；case 0x17 后偏好写入体/时机（未决⑤）；真机分辨率表对拍（1920×1080 宿主枚举行序与紧凑档观感）归真机验证窗；win32 门内宿主枚举真机冒烟（menu_preview/game_client 出包面）待验收。
- **登记**：E-0337（raw 17 份＋jobs 20 份＋探针摘要双跑＋e0337.md＋EVIDENCE 335 行）＋e0315 消费注记九＋本节＋任务记录 `menu-options-popups-ev-20261209.md`＋TRACKS 台账末节索引（135→136）。

## 第 137 轮（2026-12-09，PKG-W 出包窗第九班——用户令「重新打包」：第 131 轮包（源 `0b98f2fe`，他机 dist）之后的入库码重出预览包（本机 dist 在盘＝第 125 轮 `0ddbecbb…`，源 `489897d1`）；零码、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **取号与开工核**：盘面（==committed）末节第 136 轮（OPTIONS-POPUPS-W，`6862b740`）——本节取号 137。开工 `git fetch`：本机 HEAD `6862b740` 领先 origin/main 1 笔（R136 未推）、零落后；`sentinel --fix` clean。主目录在途件（他窗 quest_board 四码面＋e0334/battle 台账在途编辑）照常不入包——第 106 轮以来同法**隔离树出包**：`git archive 6862b740` 显式钉提交＋独立 `CARGO_TARGET_DIR`（`.local/pkg-r137-20261209/pkg-target` 不共主目录 target，本机 R125 先例·多窗纪律）＋`CARGO_NET_OFFLINE`；零 testdata Junction。
- **并窗推进实发与钉法勘误（本窗新配方件）**：首跑后 manifest `source-commit` 误挂 `5cfc14c2`（HUD-W11 纯文档任务记录收编笔在我首跑窗口内落主仓 HEAD）——初版树内 `.git` 用 gitfile 回指主仓＝动态解析 HEAD，与 R125「显式钉提交防并窗推进」不符；勘误＝树内 `.git` 改指**钉定 gitdir** `.gitpinned`（静态 HEAD=归档提交＋`objects/info/alternates` 借主仓对象库，树内 rev-parse 恒返 `6862b740`），清误挂 staging 后重跑双跑，manifest 按归档提交落。该钉法收编为出包窗配方（替代 gitfile 回指）。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `4b7739ff17df58517f6a4464afbdcaec1a8667c78917b2846f3e891df6903268`（10,704,384 B；manifest `source-commit=6862b740b07d25e00b139cc4d21dc530c7e1ac39`＝归档提交，features `render, fontraster, win32`，build-profile release）。隔离树 `war3rs.ps1 package-milestone` 三跑：首跑 EXIT=0（release Finished 1m35s 冷建，21 warning 零错）出 exe `4b7739ff…`（此跑 manifest 误挂并窗笔＝勘误前）；二跑 0.21s 空转同哈希（manifest 改按钉定提交落，baseline-reset 正常）；三跑 0.18s 空转 `REPRO previous=current result=match`（同源双跑同文件口径）；三方哈希一致（树 dist／`pkg-target/release`／发布主仓 `dist` 全等）；发布事务＝暂存哈希核→上包备份（`0ddbecbb…`＋manifest 已在 `.local/pkg-r137-20261209/base/`，与盘面旧包逐字节核符）→`os.replace` 原子上位→回读逐字节核一致；dist 黑名单零违反（仅 exe+manifest）。
- **相对第 125 轮包的新增面（源 `489897d1`→`6862b740`，44 笔，本窗零码零改）**：**菜单码八刀**＝R126 MENU-MINIMAP-W `3768c1bf`（屏 9 MinimapImage 归档真图＋`.mmp` 图标叠栅接正常入口·E-0321 未决①消费面）、R127 MENU-PARTICLES-PREF-W `bc312b36`（PRE2 粒子偏好应用时机接窗口）、R128 SP4-PROFILE-W `5d087305`（屏 4 档案板交互链）、R129 EDITBOX-CJK-W `9814dcdb`（编辑框缺省档中文出字·用户报障修复）、R132 LAN-CHATROOM-W `b58a82ab`（屏 11 GameChatroom 四块补齐）、R133 OPTIONS-LEFT-PANEL-W `01f6feba`（选项页左侧面板/背景框同步与重进复位·用户报障修复）、宽屏分轴快修刀 `ff6bdc06`（宽屏/最大化 UI 分轴定标＋MENU-EV9 字体链 MF-1/2/3 代收）、R136 OPTIONS-POPUPS-W `6862b740`（选项页三动态下拉数据源对齐原版·本包重点报障修复：分辨率/提供者/聊天支持三下拉）；**菜单取证零码两轮**＝R130 MENU-EV9 `243df282`、R135 MENU-EV10 `da3518a2`；纯文档七笔＝`3f9e7d0a`（R131 出包节）·`6b7b5b01`（R134 账目）·`d4f8c33d`（派工档代收）·`74b8fa75`（SPLAT-W5 收班事故文档修复）·`a21ecf06`（R128 验证补记）·`5b6c6a39`（R125 出包节）·`ffcd68fe`（R123 出包节）；其余 27 笔＝battle/render 消费与取证（INPUT/BLIGHT/TIMER/UANIM/Q8B/SPLAT/SELREFRESH 族）＋SPLAT-W5 rustfmt 排版件 `ffdfcefa`＋merge `0b98f2fe`（两机分叉合并）——battle/render 编译入包但不在 menu_preview 菜单运行面（R131 先例同口径）。
- **验证口径**：打包构建即 `render fontraster win32` 特性组合编译（package-milestone 为该组合唯一编译入口）EXIT=0；全量未跑（多窗口令 2026-12-05）。
- **登记**：本节＋任务记录 `.zcode/plans/pkg-r137-20261209.md`＋TRACKS 台账末节索引菜单行（136→137）＋README 菜单线下一刀句改指本包（保留第 131 轮回执句原文，E-0321 未决①已被 R126 消费故撤出句尾）；EVIDENCE 零改动。隔离树已清（`git archive 6862b740` 可再生）；构建日志 `build1.log`～`build3.log` 留 `.local/pkg-r137-20261209/`。菜单线下一刀＝用户对本包（`4b7739ff…`，源 `6862b740`）的目测回执——重点＝选项页三动态下拉（分辨率表宿主枚举行序与紧凑档观感〔R136 报障修复〕；真机分辨率表对拍仍归真机验证窗）＋选项页左侧面板/背景框（R133 报障修复）＋屏 9 小地图真图／屏 11 聊天室／宽屏分轴观感。

## 第 138 轮（2026-12-09，MENU-W10b 续窗＝MENU-EV9 契约消费收口——同名任务书收编窗（b8d0a557「命中即停」）之后派工侧再派；MF 代收件（R134）四契约对档复核零缺口＋E-0317 消费注记二「字号绑定链未消费」沿留收口（屏 9 行字号接 [FontHeights] 键＋类I face 换接 dfst）＋e0334 消费注记五补账；零 REA job、零新 E-ID、零 War3.exe）

- **取号与开工核**：开窗 HEAD `6862b740`（末节第 136 轮）预认 R137；班中出包窗第九班（`a13bff23`）先落第 137 轮节保号，本窗按「先落保号/后到让号」顺延实取 **138**（提交前重读 HEAD 末节=R137 核定）。任务记录 `.zcode/plans/menu-w10b-20261209.md`（任务书指定名 menu-w10-20261209.md 已被收编窗占用为本窗在库前置审计件，零触碰另立）。同名任务书收编事件＝派工侧陈旧重发第四起（b8d0a557 判四契约字面全在库）；本窗任务书为派工侧更新版（「沿守扩展」＋消费注记直列追加两项收编窗未执行），审计深一层发现真实沿留缺口＝新消费非重复。
- **审计结论**：四契约主干全在库（①MF-1 屏 3/8 屏根链＋`resolve_editbox_font_height_in_tree`；②MF-2 misc_ui 纯核＋HUD 锚点（产品接线归 game_hud 归属窗零触碰）；③MF-3 `route_unnamed_code_frame`＋版本串/FPS 换接＋CTitle 裸根路由；④屏 11 `sync_chat_font`＋ChatroomChatEditBox=0.015＋`editbox_font_path` 三站）——档内契约零新增缺口。
- **落码（E-0317 沿留收口）**：`font/misc_ui.rs` 屏 9 行字号键常量与访问器（MapListBoxItem=0.013 复钉／MapListBoxMaxPlayers／缺键 None 不冒充）；`render/atlas/providers.rs` `master_font_skin_face_view()`（类I 显式 Skin：`FUN_6f324ad0("MasterFont")→[Default] MasterFont`＝dfst，E-0275②）；`menuflow/runtime.rs` 列表行发射站（5/6/9/10/13/14）face 换接 dfst＋屏 9 行字号换 `[FontHeights]` 键（读站 `0x6f29457f`/`0x6f2944a4 ∈ FUN_6f294260`＝E-0317 补事实④）；屏 5/6/10/13/14 字号键沿留旧承载。
- **验证（定向）**：`menu_font_chain_e0334` 扩展 T7/T8（默认门 6/6／fontraster 门 8/8）＋同域 10 套件＋lib 86/86＋fontraster 门内同域 4 套件全绿＋两门 `cargo check --all-targets` EXIT=0＋rustfmt 幂等（CRLF 守卫）；首跑 LNK1104 一次 --no-run 一轮收敛。**全量未跑（多窗口令 2026-12-05）**。
- **沿留（新登记）**：屏 5/6/10/13/14 行字号键宿主（FUN_6f294050 类身份）；屏 8 LAN 游戏列表行键；war3_dialog 弹窗文案自绘站帧链/字号；MapInfoPane 五行自绘站 face 帧链。
- **登记**：本节＋任务记录 `menu-w10b-20261209.md`＋`docs/evidence/e0334.md` 消费注记五＋EVIDENCE E-0334 行尾 token＋TRACKS 台账末节索引（137→138）——四共享档 BLOBFILE 自 HEAD=`b8d0a557` 字节构造（e0334/对局台账工作树陈旧基删除态零触碰零卷入；CR 守恒＋单锚唯一预验）。
## 第 139 轮（2026-12-09，POPUP-ITEMS-W 写码窗——用户回执「分辨率下拉后，参数都没有显示出来啊，被下面其他选项盖住了还是没有显示出来」：展开 `CMenu` 逐项出字修复（R137 包 `4b7739ff…` 目测报障）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **号位史**：开窗盘面末节第 137 轮（本窗出包班 a13bff23 预认 138 被并发窗保号）——MENU-W10b 续窗 R138（`c6e8808a`）保号在先，本窗顺延实取 **139**，出包接续顺延 **140**。卷入登记＝`c6e8808a` 的 `menuflow/runtime.rs` 工作树直提把本窗在途接线 hunk（`popup_item_text_quads_xy` 调用站）一并带上（其 message 未载、其验证窗工作树含本窗模块故自检绿）——该笔 HEAD 因此是编译不闭合中间态（引用站在场、`popup_items.rs` 缺席）；本笔补齐其余五件使 HEAD 编译闭合，无需回退其笔。
- **根因定谳（查库先行＋产物级发射读数；临时探针已删）**：E-0315 事实④契约只到「展开态按 `CMenu::Layout` 算尺寸与逐项矩形并置顶绘制」，产品展开浮层（`OpenPopupOverlay`）只携带几何（背板/边框/悬停 quad——发射读数 5 行 31／30 行 104 quad 在场），**逐项文字从未有发射源**：动态装填项（`PopupMenuState.items`）无帧节点、`runtime_text` 覆写表只有标题族（读数 11 帧）、静态 FDF `MenuItem` 文本不在展开几何位；E-0334 事实④把项文字站闭合（`CListBoxItem` 项帧即文字帧：`JustV=1` MIDDLE／`JustH=0` LEFT、主色 ctor 白、高亮色＝菜单 `+0x204`→项 `+0x1f8`、文字旗标 `|=0x208`、项字号＝菜单 `+0x208`≤0 ⇒ 父链模板 `MasterFont 0.011`）——**证据闭合零新 job**。次根因＝E-0337 事实① 行高 `CMenu+0x1fc` 两分支恒覆写（0.008/0.011「否则同站写」）未消费，产品用模板 `MenuItemHeight 0.014`——30 行合成表展开底沿 615.25>600 越屏底（行高覆写后 435.25 收回屏内）；产品点击路径 `open_menu(w_ui)` 单位正确（探针误传 px 的 177,718px 宽＝探针侧伪读数，排除）。
- **落码契约**：**P-A**＝`OpenPopupOverlay` 增 `texts/item_font_height/highlight_argb` 三字段＋新站 `render/frameui/popup_items.rs::popup_item_text_quads_xy`（逐项 `text_markup_quads_e0224_anchored`：rect=项矩形、`JustH LEFT`／`JustV MIDDLE`、rest 白、悬停项＝高亮解包色、字号按 `ui_scale.y` 栅格化、`MENU_ITEM_TEXT_FONT_FLAGS=0x208`、face_view CJK 接管门同标题）＋`menuflow/runtime.rs` 文字发射尾段接线（编辑框主文字之后＝置顶层，仅 widgets 路径；war3_dialog 路径 `adaptive(None)` open_popup 恒 None 不涉——本件已随 `c6e8808a` 在库，见号位史）；**P-B**＝`ResolutionMenu` 装填体补 `st.item_height` 恒覆写（同 `resolution_menu_item_font_height` 值）；**P-C**＝悬停项文字色＝`highlight_argb`（`+0x1f8` 通道）。
- **验证（定向；全量未跑——多窗口令）**：新套件 `menu_popup_items_e0334` **5/5**（V1 5 行逐 quad 向量逐位〔含 hover=选中 0 高亮色〕／V2 30 行紧凑档不越屏＋逐位／V3 悬停切换 `0xFFFCD211` 解包逐通道／V4 行高恒覆写两分支＋非 Resolution 保持模板 0.014＋叠层字段面／V5 分轴字号走 y 轴）；同域回归＝menu_options_widgets_e0315 6/6·menu_text_emission_e0315 8/8（fontraster 门）＋2/2（default 档）·menu_host_display_e0337 4/4·menu_text3_e0334 17/17·menu_editbox_caret_e0315 9/9·font_cellplace_e0150 7/7·menu_all_screens_seq_e0306 5/5·game_client_menu_mouse 9/9·menu_font_chain_e0334 8/8·lib menuflow:: 82/82（工作树含 W10b 合并面）·evidence_index_format 5/5（登记后实跑回填）；`cargo check -p war3 --all-targets` EXIT=0；rustfmt＝新文件幂等（触及 hunks 零 diff；editbox/text 预存漂移 hunks 不整文件重排——防污染纪律）。
- **沿留**：项文字水平内嵌（`JustH LEFT` 零 offset——E-0334 事实④未载 offset 站、语料 `MenuItem` 定义无 `FontJustificationOffset`，按 0 承载）；展开项行序号投影数组（`+0x25c/+0x264`，E-0337 事实①登记面）未消费（现产品 items 直接同序投影全表）；E-0337 未决⑤（确认后偏好写入时机）沿留。出包接续＝第 140 轮。
- **登记**：本节＋任务记录 `.zcode/plans/menu-popup-items-20261209.md`＋TRACKS 台账末节索引菜单行（138→139）；EVIDENCE 零改动（纯查库消费，E-0315/E-0334/E-0337 档未动）。零 REA job、零 War3.exe。
## 第 140 轮（2026-12-09，PKG-W 出包窗第十班——R137 包（源 `6862b740`）之后的入库码重出预览包：R139 展开下拉逐项出字修复随包发布；零码、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **取号与开工核**：盘面（==committed）末节第 139 轮（本窗前刀 POPUP-ITEMS-W `160f420b`）——本节取号 140。`sentinel --fix` clean；本机领先 origin/main 6 笔未推（R136–R139＋HUD-W11/E-0311-W/MENU-W10 收编），origin 零落后。主目录在途件（battle e0313/EV4 四件＋e0334/e0313/对局台账在途编辑）照常不入包——第 106 轮以来同法**隔离树出包**：`git archive 160f420b` 显式钉提交＋**钉定 gitdir** （`.gitpinned` 静态 HEAD＋alternates，R137 勘误配方）＋独立 `CARGO_TARGET_DIR` （复用本窗 pkg-r137 pkg-target 温缓存，依赖零重编）＋`CARGO_NET_OFFLINE`；零 testdata Junction。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `47530ac7b88cf5c49d5220bfe24f5ab0800b311e84186b85a18ccad24377d1b5`（10,715,136 B；manifest `source-commit=160f420b7ca1b15520daf11b21f36a8d8f01215e`＝归档提交，features `render, fontraster, win32`，build-profile release）。隔离树 `war3rs.ps1 package-milestone` 双跑：首跑 EXIT=0（war3 crate 重编，21 warning 零错）`REPRO first-run`→二跑空转 `REPRO result=match`；manifest 溯源＝树内 rev-parse＝钉定提交逐字相等；三方哈希一致（树 dist／pkg-target release／发布主仓 dist）；上包（`4b7739ff…`＋manifest）备份 `.local/pkg-r140-20261209/base/`；发布事务＝暂存哈希核→备份→`os.replace` 原子上位→回读核一致；dist 黑名单零违反（仅 exe+manifest）。
- **相对第 137 轮包的新增面（源 `6862b740`→`160f420b`，6 笔，本窗零码零改）**：**菜单码两笔**＝R138 MENU-W10b 续窗 `c6e8808a`（MENU-EV9 契约消费收口：屏 9 行字号键接 `[FontHeights]MapListBoxItem`=0.013＋MapList/ListBox 行发射站类 I face 换接 dfst〔宿主显式 `FUN_6f324ad0("MasterFont")`〕＋e0334 消费注记五）＋R139 POPUP-ITEMS-W `160f420b`（展开 `CMenu` 逐项出字修复·本包重点报障修复：分辨率下拉参数不显示＝浮层只携几何零项文字发射＋行高 `+0x1fc` 恒覆写未消费）；纯文档三笔＝`a13bff23`（R137 出包节）·`5cfc14c2`（HUD-W11 任务书收编）·`b8d0a557`（MENU-W10 任务书收编）；battle 一笔＝`e2c3cc0b`（E-0311-W 沿守升级·注释回写零行为，编译入包不在菜单运行面）。
- **验证口径**：打包构建即 `render fontraster win32` 特性组合编译（package-milestone 为该组合唯一编译入口）EXIT=0；全量未跑（多窗口令 2026-12-05）。
- **登记**：本节＋任务记录 `.zcode/plans/pkg-r140-20261209.md`＋TRACKS 台账末节索引菜单行（139→140）＋README 菜单线下一刀句改指本包（保留 R137 回执句原文）；EVIDENCE 零改动。隔离树已清（`git archive 160f420b` 可再生）；构建日志留 `.local/pkg-r140-20261209/`。菜单线下一刀＝用户对本包（`47530ac7……`，源 `160f420b`）的目测回执——重点＝**选项页分辨率下拉展开列表项文字出字**（R139 报障修复：逐项 `%dx%dx%d`＋悬停高亮色＋紧凑档行高）＋屏 9 地图列表行字号/dfst 面（R138）＋R137 包遗留项（选项页左侧面板/背景框·屏 11 聊天室·宽屏分轴）。




## 第 141 轮（2026-12-09，MENU-E0337-EV 菜单线纯取证窗——E-0337 五沿留清账（OPTIONS-POPUPS-W R136 补录自身未决①–⑤逐条定谳）：①引擎态＝渲染 API 选择（启动链 FUN_6f027e20 asm：Gfx OpenGL→0=GDI 路径否则 1=D3D）②CMenu+0x1e4＝dirty/needs-layout 布局标记（ctor/加项/填充体写 1→展开前 cmp→布局体清 0 重排）③ChatFontDisplayName 双源链（CMiscCustom 已装清单优先＋TXT 配置树 fallback；缺省语料＝空菜单；产品单条存根＝偏离登记）④提供者表槽 1–4 零消费（FUN_6f339d10 返回槽 0 名字指针，表 xrefs 唯一）⑤OK 全量偏好写回（slot3→FUN_6f2982c0→FUN_6f29b260 分辨率投影行五连写 id0/1/2/3/4＋0x17/0x4e＋尾 FUN_6f025550(0x50) 广播；确认 case0x17 只写索引＝事实④勘正 +0x264 投影数组）；零 War3.exe、零视觉判读）

- **开工核**：开窗 HEAD `160f420b`（末节第 139 轮）预认 R140，班中出包窗第十班（`91291ea7`）保号第 140 轮在先——本窗按「先落保号/后到让号」顺延实取 **141**（提交前重读 HEAD 末节=140 核定）。`Game.dll` sha256 核符；sentinel clean；在途他窗件（runtime.rs/menu_popup_items 测试/e0317.md/e0334.md/battle 台账/menu-ev11 件）零触碰。
- **产出**：REA 共享桥五批 job（tag `e0337eva/b/c/d/e`，62 调用，raw 5 份 `evidence/raw/out-20261209032613…/032907…/033052…/033159…/033250…`）＋零桥 capstone fieldscan/直读（`probe_e0250e_bodies.py` 复用＋探针内嵌 PE 直读）；探针 `evidence/parsers/probe_e0337ev_leftovers_static.py` → `evidence/summaries/e0337ev-leftovers-static.txt`（**55/55 PASS**，双跑同哈希 `f874c41f…3aab`）；详档 `docs/evidence/e0337.md`「增补（MENU-E0337-EV，R141）」节（①–⑤定谳＋事实④勘正＋E-0334「[ChatFonts]」括号勘正＋E-0272「OK 11 对」范围勘正＋落码契约 E1–E7）。
- **验证（定向；全量未跑——纯取证窗零 crates/ 触碰）**：探针 --write 双跑同哈希；`evidence_index_format` 5/5（登记后实跑）。
- **沿留（三项残余）**：`FUN_6f0475a0` 设备查询族语义（启动链域）＋真机 0/1 走向（归真机验证窗）；CMiscCustom `+4/+8` 清单写者（用户自定义字体注册体）；`FUN_6f701c20` 特例取值体。排除项＝「Custom 0..3」串族（调试性能面板键名表 cell 0x6fb68954 族）。
- **登记**：本节＋任务记录 `menu-e0337-ev-20261209.md`＋e0337.md 增补节＋EVIDENCE E-0337 行尾 token＋TRACKS 台账末节索引（140→141）；共享档 BLOBFILE 自 HEAD=`91291ea7` 字节构造。零 REA 冷桥、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零视觉判读/OCR。
## 第 142 轮（2026-12-09，CONFIRM-DIALOG-TEXT-W 写码窗——用户回执「选择了分辨率，出现的按钮上面没有文字啊」（R140 包 `47530ac7…` 目测报障）：分辨率确认弹窗文字面修复；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **号位史**：开窗盘面末节第 140 轮（本窗预认 141）——并发取证窗 MENU-E0337-EV R141（`33fcd925`）保号在先，本窗顺延实取 **142**，出包接续顺延 **143**。
- **根因定谳（读码＋发射链走查，零 job）**：runtime 确认弹窗渲染块（`cur==3` `confirm.open` 分支）只走图像 quads（`walk_screen_with_widgets_xy`＋`frame.append`），**从不对弹窗树出字**——弹窗五静态文字面（`OptionsConfirmTitleText/OptionsConfirmInfoText/OptionsTimeoutLabel/ConfirmOKButtonText/ConfirmCancelButtonText`，语料 `OptionsMenu.fdf` 691–760 行，本地化键 `OPTIONS_CONFIRM_*/KEY_OK/KEY_CANCEL` 编译期解析）零发射＝按钮底框可见而字不在（用户所见）。发射站本体与无锚按钮字帧父矩形回退（atlas.rs `solve_frame`）均在库（主屏按钮字面既有链）——缺口仅接线。
- **落码**：确认弹窗块镜像 dialog 站形（`atlas://frizqt/dialog-page{k}` 先例）：`cdlg` 走查后 `page_base=cdlg.textures.len()`＋`emit_screen_text_quads_with_state_xy`（五静态面出字）＋字形页后推 `cdlg.textures`（缓存键 `atlas://frizqt/confirm-dialog-page{k}` 独立前缀防与主弹窗页混挂）＋`frame.append` 前完成 append 重映射按路径命缓存。**倒计时 VALUE 帧（`OptionsTimeoutValue` 无静态 Text）原版 SetText 站未取证＝零出字承载**（沿留登记）。随刀勘误＝R139 套件 `menu_popup_items_e0334` 顶层 fontraster 门内名导入（`AtlasGlyphProvider/TEXT_WRAP_SLACK_PX`）移入门内 mod——default 档 all-targets check 红（R139 检查口径漏 default 档，本笔修复）。
- **验证（定向；全量未跑——多窗口令）**：新套件 `menu_confirm_dialog_text_e0315` **2/2**（S1 default 档＝四字串键解析非空且非键名回退＋五静态 Text 属性在场非键名；S2 fontraster 门＝出字帧数≥5＋五面逐帧字形 quad 落位〔按钮字面取父按钮矩形——无锚回退两侧语义对齐〕＋倒计时帧零出字承载）；`cargo check -p war3 --all-targets` EXIT=0（default 档含 R139 套件修复后）；rustfmt＝本刀 hunks 幂等（runtime 预存漂移 hunks 不整文件重排）；回归批读数见任务记录（同域定向）。
- **沿留**：倒计时数字显示面（`OptionsTimeoutValue` 每秒 SetText——原版站未取证，E-0315 事实④只载内嵌计时器拆装与 case 提交/回滚；取证后消费）；按钮字帧矩形＝发射站父回退语义（layout 求解器矩形表无此帧——两侧求解器差异登记，非缺陷）。
- **登记**：本节＋任务记录 `.zcode/plans/menu-confirm-dialog-text-20261209.md`＋TRACKS 台账末节索引菜单行（141→142）；EVIDENCE 零改动（纯查库消费）。零 REA job、零 War3.exe。出包接续＝第 143 轮。
## 第 143 轮（2026-12-09，PKG-W 出包窗第十一班——R140 包（源 `160f420b`）之后的入库码重出预览包：R142 确认弹窗文字面修复随包发布；零码、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **取号与开工核**：盘面（==committed）末节第 142 轮（本窗前刀 CONFIRM-DIALOG-TEXT-W `22bfcd47`）——本节取号 143。`sentinel --fix` clean；本机领先 origin/main 9 笔未推、origin 零落后。主目录在途件照常不入包——隔离树出包：`git archive 22bfcd47` 显式钉提交＋**钉定 gitdir**（R137 勘误配方）＋独立 `CARGO_TARGET_DIR`（复用本窗 pkg-r137 pkg-target 温缓存）＋`CARGO_NET_OFFLINE`；零 testdata Junction。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `8b98714a5ed823d749e503d6caeb840ad0b088b71143f7867137350687f029c6`（10,718,208 B；manifest `source-commit=22bfcd47e14961bc0e04018c0bab8ce8fac83050`＝归档提交，features `render, fontraster, win32`，build-profile release）。隔离树 `war3rs.ps1 package-milestone` 双跑：首跑 EXIT=0（war3 crate 重编，21 warning 零错）`REPRO first-run`→二跑空转 `REPRO result=match`；manifest 溯源＝树内 rev-parse＝钉定提交逐字相等；三方哈希一致；上包（`47530ac7…`＋manifest）备份 `.local/pkg-r143-20261209/base/`；发布事务＝暂存哈希核→备份→`os.replace` 原子上位→回读核一致；dist 黑名单零违反（仅 exe+manifest）。
- **相对第 140 轮包的新增面（源 `160f420b`→`22bfcd47`，5 笔，本窗零码零改）**：**菜单码一笔**＝R142 CONFIRM-DIALOG-TEXT-W `22bfcd47`（确认弹窗文字面修复·本包重点报障修复：选分辨率后弹窗按钮无文字＝确认弹窗块零文字发射，五静态面接线）；**纯文档/取证四笔**＝R141 MENU-E0337-EV `33fcd925`（E-0337 五沿留清账＋契约 E1–E7）·`f33ca6aa`（MENU-EV11 让位退场记录）·`21776837`（E-0317-W 消费注记回填）·`91291ea7`（R140 出包节）。
- **验证口径**：打包构建即 `render fontraster win32` 特性组合编译（package-milestone 为该组合唯一编译入口）EXIT=0；全量未跑（多窗口令 2026-12-05）。
- **登记**：本节＋任务记录 `.zcode/plans/pkg-r143-20261209.md`＋TRACKS 台账末节索引菜单行（142→143）＋README 菜单线下一刀句改指本包（保留 R140 回执句原文）；EVIDENCE 零改动。隔离树已清（`git archive 22bfcd47` 可再生）；构建日志留 `.local/pkg-r143-20261209/`。菜单线下一刀＝用户对本包（`8b98714a…`，源 `22bfcd47`）的目测回执——重点＝**选分辨率后确认弹窗按钮/标题/说明文字出字**（R142 报障修复；倒计时数字面沿留未取证）＋分辨率下拉展开列表项文字（R139 修复）＋R140 包遗留项（屏 9 行字号/dfst〔R138〕·左侧面板/背景框·屏 11 聊天室·宽屏分轴）。


## 第 144 轮（2026-12-09，MENU-E0337-W 纯消费写码窗——E-0337 增补 R141 契约 E1–E7 七件全量消费：E2 确认 case0x17 只提交索引（撤「确认即写偏好 id0/1/2/4」偏离）＋OK 流 FUN_6f29b260 语义五连写 id0–id4＋尾广播 FUN_6f025550(0x50)；E6 ChatSupportMenu 键面活读换接＝缺省语料空表（撤「默认的」存根）；E1/E3/E4/E5/E7 核验零改＋沿留登记；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **取号与开工核**：开窗 HEAD `22bfcd47`（末节第 142 轮）预认 143，班中 PKG-W 出包窗第十一班保号第 143 轮在先——本窗按「先落保号/后到让号」顺延实取 **144**（提交前重读 HEAD 末节=143 核定）。任务书括注「当前 HEAD 在 R191+ 区段」与实盘不符＝以实读台账末节为准（任务记录注明）。`War3.exe`/`Game.dll` sha256 核符；git fetch 被拒（用户侧）以本地 HEAD 推进；在途他窗件（battle 台账/e0313/e0317/e0334/menu-ev11 件/world_entry 三件）零触碰。
- **落码（E2＝行为改）**：`options_widgets.rs` 增 `resolution_ok_row()`（投影行五元组 id0=w/id1=h/id2=bpp/id3=p0(adapter＝GDI 源行恒 0)/id4=refresh）＋`runtime.rs` `sync_resolution_ok_row_values()`（ok_values 控件态镜像——重进读回/Cancel 回读/确认/回滚四站随行，零偏好写零日志边沿）；撤 `runtime.rs` Confirmed 臂「确认即写偏好」四连写（原版 `FUN_6f2960d0` 只写 `[+0x1ec]` 索引）；`evtrt/options.rs::options_ok` 增分辨率投影行五连写（`write_and_apply_pref` 形状）＋尾广播新 `ActionEvent::PrefSaveBroadcast`＝pump_batch `save_prefs_all`（`Selector::All`＝写侧哨兵 0x50 全量保存，E-0032/E-0036 形）；广播序＝写站后、音频/退场前（R141 §⑤）。
- **落码（E6＝行为改，消费窗裁决＝换接活读）**：撤 ChatSupportMenu 单条「默认的」存根（偏离收口）；纯核 `chat_support_menu_items`（计数键 `[ChatFonts] ChatFontCount`→逐 i 查 `ChatFontDisplayName<i>`，查得尾插查无跳过＝`FUN_6f299430/6f2a1f90/6f2a1fb0` 形）＋装配侧 `refill_chat_support_menu`（misc_ui 生效链读数自屏 11 段前移至屏 3 装配前，装填后偏好 0x4e 选择重同步＝E-0289⑤ 装载只作列表选择）；缺省语料（计数 5 在档、逐键全无）＝空表＝原版缺省静态面；空表承载＝`open_menu` no-op＋零选中零标题。
- **核验零改（E1/E3/E4/E5/E7）＋沿留**：E1 恒等投影等价 `+0x264`（装填序=全表同序、确认=项索引）；E3 选中回滚面既有承载＋「按已提交行重切显示模式」＝产品窗口化预览无设备重切面（`FUN_6f0e3290` 等价）沿留归真机验证窗；E4 单路 GDI＝引擎态 0 等价分支、D3D 分支登记不消费；E5 装填即重排＝dirty→Layout 等价；E7 固定三项只消费名字槽既有承载、能力位弹窗面（槽11 case2 `FUN_6f339df0(3,选中)` Miles/EAX）＝产品无 CSoundManager 承载沿留。
- **验证（定向；全量未跑——多窗口令 2026-12-05）**：新套件 `menu_options_ok_write_e0337` **4/4**（S1 确认零偏好写＋恒等投影/S2 五连写 id0–id4＋广播序断言＋无行零五连写广播恒发/S3 活读纯核四形＋空表死面＋带键装填选择重同步/S4 行五元组＋空表缺席）；沿守扩展＝menu_host_display_e0337 4/4（T3 D6 块换接 E6）·menu_options_widgets_e0315 6/6（T4 ChatSupportMenu 空表分支）·menu_text_emission_e0315 8/8（两用例标题覆写 11→10·空表零标题）＋同域 menu_text3_e0334 17/17·menu_text_e0334 13/13·menu_editbox_caret_e0315 8/8·menu_popup_items_e0334 1/1＋5/5·menu_particles_e0326 11/11（options_ok 形零回归）·menu_all_screens_seq_e0306 5/5·menu_confirm_dialog_text_e0315 2/2·font_cellplace_e0150 7/7·menu_font_chain_e0334 8/8·game_client_menu_mouse 9/9（OK 写集沿守＋Cancel 零落盘零回归）·lib menuflow:: 79/79·glue::evtrt:: 28/28；`cargo check -p war3 --all-targets` EXIT=0；rustfmt 触及九件全幂等（零 diff）。
- **沿留**：E3 设备重切面归真机验证窗；E7 能力位弹窗面；E6 CMiscCustom 已装清单写者（R141 残余②）；R141 残余①③（设备查询族/特例取值体）不在本刀面。
- **登记**：本节＋任务记录 `menu-e0337-w-20261209.md`＋e0337.md 消费注记二＋EVIDENCE E-0337 行开发 token＋TRACKS 台账末节索引菜单行（143→144）——三共享档纯增量（e0337/EVIDENCE/TRACKS 工作树=HEAD 干净基直编；台账 BLOBFILE 自 HEAD=`f98a1340` LF 字节构造＋工作树 CRLF 同步）；evidence_index_format 5/5（改后实跑）。零 REA job、零 War3.exe。
## 第 145 轮（2026-12-09，MENU-E0337-EV2 菜单线纯取证窗——E-0337 自身沿留第二批清账（以档内沿留清单为准）：R141 残余② CMiscCustom +4/+8 清单写者收口＝世界启动挂载链（FUN_6f68b6d0 CCustomData 总装→FUN_6f02a5a0 配置引导→022420 域填充→0222d0 域对象构造→6f6d7d60 挂载，实开文件=war3mapMisc.txt(+4)/war3campaignMisc.txt(+8) 零桥 vtable 钉死，「用户自定义字体注册体」假设翻案）＋残余③ FUN_6f701c20 特例取值收口＝多值键全值逗号串接＋消费注记二 E7 能力位弹窗面 slot11 state2 全形定谳（拆除 FUN_6f33d380(1)→重建 FUN_6f339df0(ECX=5000,EDX=0,3,选中)→能力位测三键 SOUND_BASESERVICES_FAILED/SOUND_3D_PROVIDER_FAILED/SOUND_BASESERVICES_FELLBACK→mode1 dialogbox-error 弹窗 kind0 零 callback→合流偏好写 0x17；承载边界＝能力位写站全在 CSoundManager 重建/拆除体内＝产品无承载，落码契约 E8 可选面）＋E3 设备重切面静态闭合评估（设备 vtable 基 0x6f95d960 vt+0x14=FUN_6f0e7670 槽址核定＋零剩余静态空洞）维持他机登记不取；零 War3.exe、零视觉判读）

- **取号与开工核**：开窗 HEAD `b36d780e`（末节第 144 轮）——本节取号 **145**（提交前重读 HEAD 末节=144 核定）。`War3.exe`/`Game.dll` sha256 核符；sentinel clean；在途他窗件（battle 台账/e0313/e0334/world_entry 三件/menu-ev11 件）零触碰。
- **产出**：REA 共享桥三批 job（tag `e0337ev2a/b/c`，29 调用，raw 3 份 `evidence/raw/out-20261209042657…/042709…/042956…`）＋零桥 capstone/PE 直读＋R141 raw（`e0337evb`）复核；探针 `evidence/parsers/probe_e0337ev2_residues_static.py` → `evidence/summaries/e0337ev2-residues-static.txt`（**47/47 PASS**，双跑同哈希 `726c47b5…1293`）；详档 `docs/evidence/e0337.md`「增补（MENU-E0337-EV2，R145）」节（②①③三定谳＋E8 可选落码契约＋E-0289「弹窗 0x200」记法勘正＝取串缓冲容量）。
- **验证（定向；全量未跑——纯取证窗零 crates/ 触碰）**：探针 --write 双跑同哈希；`evidence_index_format` 5/5（登记后实跑）。
- **沿留（清账后）**：R141 残余①（FUN_6f0475a0 设备查询族查询 0/1/2/7/8 语义＝启动链归属域＋真机菜单期 0/1 走向归真机验证窗）维持沿留（菜单窗不越域）；E3＝静态面闭合评估完成，运行期面维持他机登记；E7＝证据面收口＋承载边界定谳（E8 可选面归消费窗裁决）；本窗零新未决。
- **登记**：本节＋任务记录 `menu-e0337-ev2-20261209.md`＋e0337.md 增补节＋EVIDENCE E-0337 行尾 token＋TRACKS 台账末节索引菜单行（144→145）；EVIDENCE/TRACKS CRLF 守恒（394/394、262/262）、e0337 LF 直尾追加；台账 blob 自 HEAD=`b36d780e` LF 字节构造。零 REA 冷桥、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零视觉判读/OCR。

## 第 146 轮（2026-12-09，MENU-EV11 菜单线纯取证窗——E-0334 增补 MENU-EV10 沿留四项清账：①war3.mpq DCL 通道破＋pref 0x4e=0/2/3 三档真字体字节面②站普查勘正＋语料△代码 9 键定谳③CTimerTextFrame tick 链真体逐句④BattleNetValueTextTemplate 模板块展开——零桥 Capstone＋uc_emu32，零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

- **开工核**：开工 `HEAD = b8d0a557`（R135 MENU-EV10 在案）；收班前本机/origin/main 快进六笔（R138 MENU-W10b `c6e8808a`、R139 POPUP-ITEMS-W `160f420b`、R140 PK-W 出包第十班 `91291ea7`、E-0317-W 注记回填 `21776837` 等）；`Game.dll` sha256 `e04d1716…` 核符。**号位史**：开工台账末节第 137 轮预认 R138，班中 MENU-W10b 保号 R138、POPUP-ITEMS-W R139、出包窗 R140、MENU-E0337-EV R141、CONFIRM-DIALOG-TEXT-W R142、出包十一班 R143、MENU-E0337-W R144、MENU-E0337-EV2 R145 陆续保号——本窗按先落保号纪律全部让号、**顺延实取 R146**（提交前重读最新 HEAD 核定）。
- **产出**：探针×2 `evidence/parsers/menu-ev11-static-corpus.py` → `evidence/summaries/menu-ev11-static-corpus.txt`（**48/48 PASS**，11,122B，sha256 `fe80182c0a6a09fe52bbfab70db85e497152460a24c70efad18117515f5e812d`，--write 双跑同哈希、--check 逐字节一致）＋`evidence/parsers/menu-ev11-emu.py` → `evidence/summaries/menu-ev11-emu.txt`（**10/10 PASS**，3,043B，sha256 `70f0c61a52ad0b4c3d30f3d15bce2c220f6b301036794276f9b07e5caeb6c4e8`，双跑同哈希）；详档 `docs/evidence/e0334.md`「增补（MENU-EV11）」节（A–F 六节＋落码契约五条）。
- **四问定谳**：
  - **问① DCL 通道破**：war3.mpq 六字体件扇区方法恰 {0x00 存储, **0x08 PKWARE DCL**}（EV10「块压缩超解析器族」方法层落地＝mpqmod 仅实现 0x02 zlib）；crates/war3/src/mpq/explode.rs（E-0025 单源）同算法 Python 转录；双件标定 MATCH＝解出 dffn_b31/DFHeiMd sha256 与 War3Patch 直读件逐字节一致（解压正确性机械证明）；六件全解＋dfst-m3u（简中面：upem=1000/ng=30844/3632 段/ASCII 95/95/CJK 6763 含简体 0x7B80=4761/假名 170/韩 0）、FRIZQT__（纯拉丁：ng=252/41 段/CJK 0）、tt5500m_（繁中无简：upem=2048/ng=7563/1333 段/CJK 6682 无简字/假名 177）cmap 全点覆盖；五档语言面向闭环（0=简中/1=繁中 13068/2=拉丁/3=繁中无简/4=韩文）。
  - **问② 站普查勘正＋三键定谳**：EV10 site−0x30 扫描窗起点落指令内部错位解码（成因钉＝0x6f293a7b 落 `mov dword ptr [esp],0x3c03126f` 8B 内）；修正法＝序言对齐＋寄存器覆盖跟踪重扫 306 站——6 键 8 站直读站勘正（BattleNetTeamChatTextArea@0x6f2bc255/CampaignItemHeader@0x6f293aab/ChatroomTextArea@0x6f2bcec2/PortraitStats@0x6f3bbad7+bbc14/WorldFrameChatMessage@0x6f34b292/WorldFrameUnitMessage@0x6f34b183）；修正后 [FontHeights] 节 92 站/∩39 键/代码△语料=∅（EV10「Misc」行勘正＝死体壳站动态键）；**语料△代码恰 3 键＝真无消费**（BattleNetTournamentTimer/QuestDescription/UnitTipUnitName：全镜像零串字节＋字串壳 16 站零 FH＋FUN_6f022250 查表族 14 壳穷尽零站＋动态拼接链 FUN_6f324d80←6f323d90("%s%d")←6f323e00←6f323e20 全死体＋底读 FUN_6f0220f0 唯一调用方=字串壳——双通道一致）。
  - **问③ tick 链真体**：FUN_6f299180 全 0x8D 字节（入口无条件累加 +0x248 += 1.0f@0x6f950d8c——emu 勘正一：累加先于活性判断；活性支钳制 comiss/jb＋FUN_6f7c0420(ecx=**lea**[this+0x250] 内嵌子对象——emu 勘正二）→双支 FUN_6f29d660（活性 push=剩余量/非活性 push=累加后值）恒返 1；FUN_6f29d660 全 0x9A＝秒→时分秒分解（3600.0f@0x6f97b4b0/60.0f@0x6f97b4a8＋int 乘 0xe10·15m<<2＋补偿表 0x6f9517c0=+0.0/[+8]=2^32＋FUN_6f7712e0 trunc〔E-0100 引用＋执行台真字节 6 点对拍〕）→FUN_6f29d510 全 0x146（模式门 +0x244==1→本地化支 HOUR/HOURS/MINUTE/MINUTES 单复数经 FUN_6f090b00＋'%d %s %d %s'/'%d %s' 秒不显示/否则 '%02d:%02d:%02d'）→FUN_6f1205d4（IAT 0x6f94e5c4→Storm!578，E-0331 引用）→SetText FUN_6f0aa130 尾站；缓存 +0x26c/270/274；emu 10/10 PASS（四支矩阵＋分解矩阵 6/6＋slot3 全链一体化）。
  - **问④ 模板展开**：BattleNetTemplates.fdf 三档在档性（War3x 无/Local+Patch 有且逐行一致）；War3Patch L238–249 逐行钉（TEXT＋MasterFont,**0.013**,FIXEDSIZE＋白字＋黑影 (0.002,−0.002)）；使用者五面——TIMERTEXT 继承字面字号 0.013（非 [FontHeights] 键；基 ctor 缺省 0.015f 被 FDF 覆写）。
- **验证（定向；全量未跑——纯取证窗零 crates/ 触碰）**：两探针 --check 双跑逐字节一致；`evidence_index_format` 5/5。
- **沿留（新登记）**：①HOUR/MINUTE 本地化串运行期取值（FUN_6f090b00 名→语言档资源表）未逐档取证；②FUN_6f29d660 补偿表负支＝CRT 惯例推定（timer 域 arg≥0 不触发，未做负域 emu）；③CTimerTextFrame +0x244 模式键写方与 +0x240 活性旗 setter 未逐站（TimerDialog 归属窗布局面入口，tick 链本体已闭合）。
- **登记**：本节＋任务记录 `menu-ev11-20261208.md`（§7 执行回填）＋`docs/evidence/e0334.md` 增补（MENU-EV11）节＋`docs/EVIDENCE.md` E-0334 行尾 token＋`docs/TRACKS.md` 台账末节索引菜单行（140→141）；共享档全走 BLOBFILE 自最新 HEAD 字节构造（CR 守恒 0/0/394/262＝HEAD；e0334.md 工作树陈旧基删除态零触碰零卷入，R138 W10b 先例沿守）。

## 第 147 轮（2026-12-09，MENU-CHAT-FONTS-W 菜单线纯消费写码窗——屏 11 聊天输入框接入五档真字体：E-0334 增补 MENU-EV10 契约①／MENU-EV11 契约①全量落码＝`ChatFontFace` 五档 face 身份＋图集键五族面标记（字体身份入缓存键）＋`chat_extra` 三档扩展 cache＋五档路由＋可用性降级链＋产品 MPQ 链装载三档扩展 face＋屏 11 出字两 provider 源挂全五档；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

- **开工核**：开工 `HEAD = b511928e`（R146 MENU-EV11 在案）；收班前 battle 窗连落 R205 HEROMISC-W `8b99f23c`（其提交信息明记本窗在途件「menu-chat-fonts 系 5 码面＋计划」零触碰零卷入——两窗文件面零交集）；`War3.exe` sha256 `487622df…`／`Game.dll` sha256 `e04d1716…` Get-FileHash 核符。**号位**：开工台账末节第 146 轮预认 R147，提交前重读最新 HEAD 台账末节核定（班中他窗只动对局台账 R205，菜单台账 146→147 号位成立）。
- **消费与落码（纯消费，证据空洞零现场取证）**：`font/misc_ui.rs` 增 `ChatFontFace` 五档 face 身份（档位映射 `from_resolved_font_path` basename 大小写不敏感＝MENU-EV10 契约①五档映射；未知名/越界回退同落 `Dfst`＝miss→解析原始名 MasterFont→skins `[Default]`→dfst（E-0275②）同终点语义）；`render/atlas/providers.rs` 增图集键五族面标记（**既有双面键值不变**＝2026-11-28 追刀⑤键形兼容：主 face=0、dfst=bit31；新三档 DffnB31=`0x4000_0000`/Tt5500m=`0xC000_0000`/DfHeiMd=`0x2000_0000`——size 域收窄 ≤0x1FFF，实际字号 ≤0x40，五族零碰撞）＋`chat_extra` 三档扩展 cache 槽＋`with_chat_cache` 声明＋`FaceView.cjk:bool`→`face:ChatFontFace`（既有构造站全走 Main/Dfst 双值映射行为不变）＋`face_view_for_font_path` 五档路由＋可用性降级链；`menuflow/assemble.rs` `assemble_font` 经产品 MPQ 链（0x08 PKWARE DCL 扇区通道＝E-0025 explode 单源，EV11 §A.3 双件标定 MATCH 已证可读）装载三档扩展 face（EV11 §A.4 长度门；失败=`CHAT-FACE-MISS` 结构化行沿 CJK-FACE-MISS 先例）；`menuflow/runtime.rs` `FontRuntime.chat_extra`＋`with_all_chat_faces` helper＋屏 11 出字两 provider 源挂全五档（refresh() 屏 8/11 直发站＋`walk_and_load_with_widgets` 控件叠层站）；`menuflow/lan.rs` 屏 11 `ChatEditBox` 偏好 0x4e 携出面零改（`sync_chat_font` 既有链复用）。
- **套件**：`menu_font_chain_e0334` 扩展 T9（默认门：五档路径→face 映射＋语料 `[ChatFonts]` 五键逐档＋未知名/空串回退落 Dfst）与 T10（默认门：生效 MPQ 五档 len+sha256 钉〔EV11 §A.4——dfst/frizqt/tt5500m 取 war3.mpq、dffn_b31/DFHeiMd 取 War3Patch.mpq 生效源〕＋format-4 cmap 区分码点 gid 机械解析〔EV11 §A.5：A 0x41 五档 37/66/36/37/68、中 0x4E2D 715/1050/无/632/无、简 0x7B80 4761/notdef(0)/无段/无段/无段、韩 0xAC00 仅 DFHeiMd＝(0xAC00+0x6C70)&0xFFFF＝0x1870〕＋dffn/DFHeiMd 双份标定 MATCH 复钉〔EV11 §A.3〕）＝默认门 11/11；T11（fontraster 门：五档发射键族身份『本档发射只新增自有键族』＋同码点五 face 独立度量/栅格（五 cache 各含 A/中 两独立条目）＋切档重入不重打包不重栅格＋未知名路由 dfst 键族命中）＝11/11；`menuflow::lan` e2e 增 `e2e_screen11_chat_font_tiers_1_3_4_and_reentry`（活 MenuRuntime：pref 1/3/4 切档 '中'/'中'/'가' 各落自有键族＋三档扩展 face 装载断言＋切回档 0 重入图集不增）＝24/24。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`cargo test -p war3 --features "render fontraster win32" --test menu_font_chain_e0334 --test font_cjk_atlas_e0275`＝**11/11＋3/3 EXIT=0**；`--lib menuflow::lan`＝**24/24 EXIT=0**；同域十套件全绿 EXIT=0（menu_text_e0334 13/13·menu_text3_e0334 17/17·menu_editbox_caret_e0315 9/9·game_client_menu 13/13·font_emit_e0224 21/21·font_cellplace_e0150 7/7·fontraster_e0217 4/4·menu_lan_e0325 8/8·menu_lan_subscreen_e0331 19/19·menu_all_screens_seq_e0306 5/5）；`cargo check -p war3 --features "render fontraster win32" --bin menu_preview --bin game_client` EXIT=0（23 警告全为既有基线，触及件零新警告）；触及七件 rustfmt 双跑幂等（CRLF 检出形恢复 CRLF）；`evidence_index_format` 5/5（改后 EVIDENCE 实跑）。
- **沿留（新登记）**：①扩展档缺档可用性降级链（缺→dfst→主 face）为推定承载——引擎对字体文件装载失败的运行期真值未取证；②屏 11 `ChatTextArea` 聊天区 face 面未在消费范围（仍走既有承载）；③生产装配面长度门（哈希/cmap 核验归测试件 EV11 §A.4/§A.5 钉，产品不新增 sha256 依赖）。
- **登记**：本节＋任务记录 `.zcode/plans/menu-chat-fonts-20261209.md`＋`docs/evidence/e0334.md` 消费注记六＋`docs/EVIDENCE.md` E-0334 行开发 token＋`docs/TRACKS.md` 台账末节索引菜单行（146→147）；他窗在途件（battle-parity-ledger.md M／lmjoin_summary.rs／teamsetup_ui.rs／editbox.rs／text.rs）零触碰零卷入。

## 第 148 轮（2026-12-09，MENU-E0287D-EV 菜单线纯取证窗——屏 22 `CLoadingPlayerSlot` 玩家槽带消费细面：四站对表＋粗键=行玩家 id＋数组带/逐槽填装/就绪广播/拆卸链＋显隐极性裁决＋`Loading.fdf` 双档；探针 122/122 双跑同哈希；零新 REA 冷桥（沿用本班 raw）、零新 E-ID（增补落 E-0287）、零 `crates/` 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **窗况**：本任务原窗（15:44 余额中断）已跑完 REA job（`job-e0287d-screen22-band`，8 调用）与探针 v1、写出摘要，但摘要为 `PASS=114 FAIL=8`、证据未登记、任务记录未建；本窗接手收尾：逐项按实测字节复核 8 处 FAIL，全部为自检预期写错（`movzx` 操作码 0fb7→0fb6、②两处相对偏移 k−2/k−4→k−1/k−3、③伪码 `uint`→`int`、⑥ CHighlightFrame ctor 写站 0x12/0x18→0x14/0x1a、⑦ 子树具名 5→6 与 Loading 13→root+13），改探针 v2 后 **122/122 PASS**；事实面与结论零改动。
- **产出**：`evidence/parsers/probe_e0287d_screen22_band.py` v2 → `evidence/summaries/e0287d-screen22-band.txt`（sha256 `7e68ff60f9daae504fe56d2a5a9cdc272f0caef3fae6f1840126cbc0ac3d0fef`，双跑逐字节同哈希）；job/raw 三件入 `evidence/jobs`、`evidence/raw`；详档 `docs/evidence/e0287.md` 增补（E-0287D，事实⑤–⑪＋时序表＋合同＋未决）。
- **定谳**（详见档）：①四站表＝ReadyHighlight(+0x174,HIGHLIGHT)/Level(+0x168,TEXT)/Name(+0x16c,TEXT)/Race(+0x170,TEXT)，查名恒 `FUN_6f09ef40`、零注册；失败 miss=0 原样写回 ret 0，成功尾虚调 `[+0x174]` vt+0xd0；②粗键＝行玩家 id（`movzx eax,byte[ebx+0x30]`→`FUN_6f0909c0(0,0,id)`→`FUN_6f090750 [ebp+0x10]`→slot55 arg1→四站 `mov edx,esi`），每行独立名空间；③数组带 `FUN_6f2eb0a0` 清 +0x1bc/+0x1c0/+0x1c4→释放旧块→目标 `[+0x1c0]+0xc`→三趟填装→容器高重设；④逐槽填装行 +0x178=玩家 id、push_back 量子 +0x1c8、锚 `FUN_6f0bd8a0` 与 0.001875 间距；⑤更新体 +0x1e4 门/就绪流 +0x1d4/+0x1d8/游标 +0x1cc 匹配行 +0x178 后置显；⑥vtable 六类对表，CHighlightFrame 槽52/53＝CFrame 基对，**槽52=置隐藏位、槽53=清隐藏位＋call 槽25**⇒屏 22 构建成功＝**隐藏** ReadyHighlight，E-0287③「（显示）」勘误候选，E-0177 极性复钉；⑦`Loading.fdf` 双档顶层根恰 2（Loading＋LoadingPlayerSlot 独立根）、4114B 同长异 1 字节、声明面同构、四查名不含 Backdrop；⑧拆卸链 free +0x1d8('E_')/+0x1c4(PAVC)＋计时器注销＋基析构。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：探针 `PASS=122 FAIL=0 EXIT=0` 双跑同哈希；`cargo test -p war3 --test evidence_index_format --test slot55_loading_e0165`＝**5 passed; 0 failed（evidence_index_format）＋11 passed; 0 failed（slot55_loading_e0165）**（改后实跑）。
- **沿留（新登记）**：①`FUN_6f2ddef0` 格式化行名体；②`+0x270==1`/`FUN_6f039860` 观察者数语义；③就绪流生产方与 `FUN_6f7c02e0` 注册站；④`FUN_6f2e8970` 名解析链；⑤`+0x25c` bit6 与 `FUN_6f2e88c0`/`FUN_6f3266a0`；⑥载入进度与真机会话时序（运行期面）。
- **登记**：本节＋任务记录 `.zcode/plans/menu-loading-player-slot-ev-20261209.md`＋`docs/evidence/e0287.md` 增补节＋`docs/EVIDENCE.md` E-0287 行尾 token＋`docs/TRACKS.md` 台账末节索引菜单行（147→148）＋可写刀 E-0287 行注记；四共享档全走 BLOBFILE 自提交时 HEAD 字节构造（EVIDENCE/TRACKS CRLF 守恒、e0287/台账 CRLF 直尾追加），他窗在途件（`battle-parity-ledger.md` M、`lmjoin_summary.rs`/`teamsetup_ui.rs`/`editbox.rs`/`text.rs` 纯 rustfmt 面）零触碰零卷入。
## 第 149 轮（2026-12-09，MENU-E0287D-W 菜单线纯消费写码窗——屏 22 `CLoadingPlayerSlot` 玩家槽带落码：四站绑定（ReadyHighlight/Level/Name/Race，字段 +0x174/+0x168/+0x16c/+0x170）＋两级名字表粗键=行玩家 id＋行带（三趟/容量量子/锚 h−0.001875/四站缺一即行中止/建时隐藏＋`+0x268==1` 置显）＋就绪字节流逐字节消费＋屏 1 `LoadingScreenRt` 宿主与 `LoadingMeleePlayerContainer` 装载臂；同偏移 `+0x1d4/+0x1d8` 裁决不合并；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **取号与开工核**：开窗 HEAD `7ce894a4`（末节第 148 轮 MENU-E0287D-EV，派工基点即此）——本节取号 **149**（提交前重读 HEAD 末节=148 核定）。`War3.exe` sha256 `487622df…e5e0f2`／`Game.dll` sha256 `e04d1716…0d0c3a` 均核符；`sentinel --fix` clean；在途他窗件（worldrender-pre2-host-w：`render/particle2.rs`＋`particle2_host.rs`＋`model3d/particles.rs`＋`world_scene.rs`＋`bin/game_client/*`＋render 系测试）零触碰。
- **落码（本窗五文件，屏 22 绑定＋屏 1 宿主）**：①`fdf/cframe.rs` 名字表升两级——`name_nodes` 改 `Vec<(u32, String, FrameId)>`，新增 `find_child_scoped`／`register_child_name_scoped`，旧 `find_child`／`register_child_name` 委托 `COARSE_KEY_SLOT55`（既有面行为不变；依据＝事实⑥ 查名第二寄存器＝行玩家 id，E-0163① 两级表）；②`fdf/slot55/bind.rs` 拆 `bind_row_scoped(…, coarse)`，`bind_row` 委托粗键 0（查名命中/miss 事件、引用计数挂接、`BindEvent` 语义零改）；③`fdf/slot55/loading_band.rs`（新，约 610 行）＝`PLAYER_SLOT_TABLE`（index 22／class `CLoadingPlayerSlot`／slot55 `0x6f2bda00`／站序 ReadyHighlight→Level→Name→Race／四项 `event=None` 零注册）＋`LoadingBand`（容器 `+0x1b8`、计数 `+0x1c0`、指针数组 `+0x1c4`、容量 `+0x1bc`、量子 `+0x1c8`、游标 `+0x1cc`、就绪长 `+0x1d4`、字节流 `+0x1d8`）＋`BandPass{Ordinary,Blocked,Observer}` 三趟＋`PlayerRecord` 显式输入＋`append_row(_with_def)`／`push_ready`／`consume_ready`／`clear`／`release`；④`glue/loadingpump.rs` `LoadingScreenRt.band`＋`attach_band`（屏 1 宿主承接行带，字段注释带同偏移注记）；⑤`menuflow/runtime.rs`（仅装载臂）`enter_loading_screen` 按 `find_child("LoadingMeleePlayerContainer")` 挂行带（缺帧 `LOADING-BAND-NO-CONTAINER reason=framedef-missing`）＋三显式入口 `loading_band_push_player`／`loading_band_ready`／`loading_band_release`＋`LOADING-BAND-*` 结构化事件行（生产方接线留未来窗，本窗不造）。
- **机械转录口径**：建行（`frame_new` 父=容器、名 `LoadingPlayerSlot`、vtable `0x6f983570`）→子帧逐名按行粗键登记→容量门（`count+1 > cap` 时按量子向上取整，量子 0 置 `quantum_pending`）→四站 `bind_row_scoped`→任一站 miss＝`RowAborted`（miss 写回不回滚、失败支不入 `+0x1c4` 数组、行帧留帧树；`vt+0xd8` 槽义未证不猜）→成功尾虚调 `[+0x174]` `vt+0xd0` **隐藏**（事实⑨ 裁决，勘误 E-0287③「显示」读法）→`+0x268==1` 再 `FUN_6f2e8b10(1)` 置显→锚 `y=self.y`、`y−=h−0.001875`、`height_acc+=h−0.001875`。就绪消费：门 `+0x1e4≠0` ⇒ `ReadyGateClosed` 游标不动；否则逐字节取未读段，命中 `row+0x178` 者 `vt+0xd4` 置显，收尾 `cursor=len`（不重复广播）。清空＝只丢引用与游标/流（行帧不销毁）；释放＝两 tag（`E_` 流／`.PAVCLoadingPlayerSlot@@` 指针壳）后报废，再用＝结构化拒绝。
- **同偏移冲突裁决（本窗不合并）**：`+0x1d4`/`+0x1d8` 在 E-0271③（帧泵槽 3 case0 `FUN_6f2da460` 的 u32 标识队列、2 的幂扩容）与 E-0287D 事实⑤⑨（逐字节读的就绪 id 流）两处描述并存——本窗按体级字节读承载（`ready: Vec<u8>`），**不改 `LoadingQueue`、不动其相位/元素宽度**；生产方证据未到前不合并，登记未决。
- **真档结构勘正（本窗实测）**：生效档 `Loading.fdf` 的 `LoadingPlayerSlot` 子树是**嵌套形**——root 两直接子帧（`ReadyHighlight`＋`Backdrop`），三 `TEXT`（Level/Name/Race）挂 `Backdrop` 下（6 声明/root＋5 具名，声明序不变）。故缺省投影 `binding_station_def()` 改为同构嵌套（原平铺四站形式已撤），并把嵌套形钉进新测 `projection_matches_effective_fdf_shape`（逐层深度/类型/名对照真档编译树）；四站查名仍按行粗键平作用域命中，嵌套不影响绑定。
- **套件（新测 17 项，`crates/war3/tests/slot55_loading_band_e0287d.rs`）**：表身份/四站表/摘要对表/生效档声明对表/投影同构/真档容器在场/全在场隐藏高亮/四项分别缺失中止/建时就绪隐藏后显/两行同名按粗键隔离（含 Backdrop 归属）/锚与累计高/容量量子/就绪流分帧含未知与重复 id/关门保留游标/清空不销毁帧/释放后重建无脏引用/真档真树四站命中＋就绪只亮命中行。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`slot55_loading_band_e0287d` **17 passed; 0 failed**；`slot55_loading_e0165` **11 passed; 0 failed**；`screenmgr_loading_e0008` **6 passed; 0 failed**；`loading_vertical_e0212_e0121` **3 passed; 0 failed**；`evidence_index_format` **5 passed; 0 failed**；`cargo check -p war3 --lib` **EXIT=0**（28 warnings 全为既有基线）；`rustfmt --check` 七文件 **FMT-CLEAN**。**旁注（他人窗口在途阻断的绕行）**：他窗 `worldrender-pre2-host-w` 在途改 `bin/game_client`（`apply_particles_pref` 挪入 `g.particles` 尚未两边同时改完）使 `bin "game_client"` 编译失败，`cargo test --test` 连带无法产出 libtest；故本窗五套件改用 `cargo rustc -p war3 --test <名>` 单目标构建＋直跑 `target/debug/build/war3/<hash>/out/<名>-<hash>.exe`（等价测试二进制、零触碰他窗文件）。待该窗收口后 `cargo test --test` 可原样复跑。
- **沿留（消费窗新登记，8 项见 `docs/evidence/e0287.md` 消费注记）**：就绪流生产方（含与 E-0271③ 标识队列是否同源）／门 `+0x1e4` 生产方归一／`+0x25c` bit6 门族体级／行高度量体（`vt+0x1c`）／`FUN_6f0bd7c0` 容器高度重设本体／进度值与计时器 `FUN_6f7c02e0`／`FUN_6f2ddef0` 旗=1 格式化行名。
- **登记**：本节＋任务记录 `.zcode/plans/menu-loading-player-slots-w-20261209.md`＋`docs/evidence/e0287.md` 消费注记（落码面/机械转录/同偏移裁决/未决七条/验证）＋`docs/EVIDENCE.md` E-0287 行（状态→实现待验、开发 token、增补 token）＋`docs/TRACKS.md` 台账末节索引菜单行（148→149）＋可写刀 E-0287 行注记。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。

## 第 150 轮（2026-12-09，CHATROOM-TEXTAREA-EV 菜单线纯取证窗——屏 11 `CGameChatroom` `ChatTextArea` 聊天历史字体与行布局契约：`slot55` 两处字体站逐指令＋face 同源/字号分键＋`SetFont` 与 `SetFontHeight` 两体分流＋`CTextArea` ctor 终态＋apply[24] 位表/MaxLines 落点＋追加换行连接＋行框几何与行解析 ring＋FDF/MiscUI 双档语料；探针 98/98 双跑同哈希；零 REA job、零新 E-ID〔增补落 E-0325〕、零 `crates/` 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

- **取号与开工核**：派工基点 `7ce894a4`（第 148 轮），开工 HEAD `7080e0ab`（他窗 R37/R38 世界线已落，菜单台账末节仍 149）——本节取号 **150**。`War3.exe` sha256 `487622df…e5e0f2`／`Game.dll` sha256 `e04d1716…0d0c3a` 均核符；开工 `git status` 干净，他窗在途件零触碰。
- **产出**：`evidence/parsers/probe_e0325e_chatroom_textarea.py`（98 项断言，静态字节＋语料解析）→`evidence/summaries/e0325e-chatroom-textarea.txt`（10,231 B，sha256 `8e597359465eecf904e981bf293f4d055f37fcf97abe143c980bc6cdcaad46a1`，`--check` 逐字节同）；详档 `docs/evidence/e0325.md` 增补三（事实①–⑧＋契约 C1–C5＋四向量对表＋未决 1–6）。
- **定谳（详见档）**：①屏 11 `slot55` 站窗 `[0x6f2bce00,0x6f2bcf00)` 内 `FUN_6f2a1f40` 唯一站（`0x6f2bce36`）、`FUN_6f02a2f0` 两站（`0x6f2bce48` 键 `ChatroomChatEditBox`／`0x6f2bcec2` 键 `ChatroomTextArea`）——**两框同源 face 缓冲 `[ebp-0x1a8]`、字号分键**；②施加体分流：编辑框 `FUN_6f0b0350`（`0x6f2bce70`）、文本区 `FUN_6f09ce60`（`0x6f2bceea`），后者释放旧柄 `0x6f04f1a0`→建柄 `FUN_6f099ac0(name,h,flags)`→写 `+0x30`→尾 `[vt+0x7c]`=`0x6f09b8b0` 广播，**本体零 `+0x34` 写**（字号由字体对象承载，布局侧经 `FUN_6f0999d0/6f0999b0` 取高）；③`CTextArea` ctor `FUN_6f0b56e0`：`+0x210/+0x214/+0x218`＝0.015f/0/0.01f，`+0x1e4..+0x208` 十槽清零，`+0x21c`=1，内嵌 `CScrollFrame` 落 `+0x20c`（高 0.03f、旗 0x200、事件 `0x40100064`、构造隐藏）；④apply[24] `FUN_6f094840` 位 2/4/1/8 → `+0x210`/`+0x214`/`+0x218`/`FUN_6f0b64d0`（写 `+0x1f8`=MaxLines），定义侧 `FUN_6f08d350` 位 2/4 **同 token `0x1cd`**（勘误候选）；⑤追加 `FUN_6f0b5a40`＝`旧 + "\n" + 新`（realloc `旧+新+2`／空走 strdup）＋尾 `+0x228=1`/`+0x22c=1`，`FUN_6f0b6500`＝清空后同体追加；⑥行框几何＝文本宽 `W−2·Inset`、可用高 `H−滚动子高−2·Inset−0.0165`、步长 `LineHeight+LineGap`、行 i 锚 `TOPLEFT(+Inset, −(Inset+i·步长))`、文字色 `0xff000000`／旗 `|[+0x10]|2`／偏移 `(0.001,−0.001)`；⑦行解析 `FUN_6f0b6520`＝断行 `FUN_6f17fc20`＋逐段剥色 `FUN_6f0ceea0/6f120634`＋测宽 `FUN_6f0cef10`＋行串 ring（`+0x1e4..+0x1f0`、写位 `+0x1f4`、上限 `+0x1f8`＝MaxLines 回绕覆写）＋尾释放 `+0x230`；⑧语料＝`GameChatroom.fdf` 仅 `War3xLocal.mpq`（3520 B `7e804da8…`），`MiscUI.txt` 两档同值（`War3Patch` `d9ed958d…` 生效／`War3xLocal` `24124c19…`），`ChatroomTextArea=0.011`、`ChatroomChatEditBox=0.015`。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：探针 `PASS=98 FAIL=0 SKIP=0`＋`CHECK OK`；`cargo test -p war3 --features fontraster --test evidence_index_format --test menu_font_chain_e0334 --test menu_chatroom_teamsetup_e0321`＝**5 passed／0 failed（evidence_index_format，0.01s）＋6 passed／0 failed（menu_chatroom_teamsetup_e0321，3.01s）＋11 passed／0 failed（menu_font_chain_e0334，3.59s）＝22/22 EXIT=0**；`cargo check -p war3` EXIT=0（28 警告全为既有基线）。
- **沿留（新登记，6 条见详档）**：①行预算除数槽 `[ebp-8]`＝`e2−e0` 与行框尺寸字段 `+0x5c`/`+0x58` 宽高归属静态不自洽（字面 40 行／语义 4 行两读）——**交执行台**跑 ctor＋apply＋`FUN_6f0b5c90` 直读 `[+0x200]` 与行框矩形；②`FUN_6f0a9390` 第 3/4 参 `0.001f`/`−0.001f` 语义；③`FUN_6f0bd7c0`/`FUN_6f0bd960` 落盘后 `FUN_6f0bd630` 重算链；④接收追加（W3GS `0x0F`）入参构造站；⑤`ChatScrollBar` 滚动态字段「谁读来画」层；⑥`+0x21c` 在 `FUN_6f0b6180` 滚到底支的谓词。
- **登记**：本节＋任务记录 `.zcode/plans/menu-chatroom-history-ev-20261209.md`＋`docs/evidence/e0325.md` 增补三＋`docs/EVIDENCE.md` E-0325 行尾 token＋`docs/TRACKS.md` 台账末节索引菜单行（149→150）；共享档 EVIDENCE/TRACKS 走 BLOBFILE 自提交时 HEAD 字节构造（CRLF 守恒），详档与台账工作树直提（工作树 diff 仅含本窗增量）。

## 第 151 轮（2026-12-09，MENU-CHAT-HIST-W 菜单线纯消费写码窗——屏 11 `CGameChatroom` `ChatTextArea` 聊天历史 `CTextArea` 契约 C1–C5 全量落码：face 同源／字号分键／`SetFont` 只写 +0x30＋三槽缺省与 apply[24] 位表／MaxLines 128＋追加单一缓存串＋行解析 ring＋行框几何纯核＋断行行串单源（源切片面＋宽断续行携色）；旧屏级直发估值站撤销；可见行数与行↔行框映射两处证据洞显式标 UNPROVEN 不选边；零 REA job、零新 E-ID〔消费落 E-0325〕、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

- **取号与开工核**：派工基点 `50d1b728`（第 150 轮，开工 HEAD 同值）——本节取号 **151**（认领在案；班中他窗落 `619841c3`〔对局线纯文档〕与 `1b9a9202`〔MENU-E8-W 取 152，其提交信息明记「并行窗 MENU-CHAT-HIST-W 认 151」〕——本节按号位插于第 150 与第 152 轮之间，提交前重读 HEAD 台账核定）。`War3.exe` sha256 `487622df…5e0f2`／`Game.dll` sha256 `e04d1716…0c3a` 均核符；`sentinel --fix` clean。他窗在途件（对局线 `script_runtime/tick_exec/*` 与 `tests/melee_e0278.rs`／`battle_blight_goldmine_*`、`docs/EVIDENCE.md` 活跃改动、`docs/evidence/{e0253,e0264,e0300}.md`、`glue/{evtrt/timers,maplist,teamsetup}.rs`、`menuflow/lan/{lmjoin_summary,teamsetup_ui}.rs`、HUD／聊天布局／贴花高度／加载槽带四路取证件与五份任务记录）零触碰零卷入。

- **查库先行与判定**：`crates/` 全文 `FUN_6f0b56e0`／`FUN_6f094840`／`FUN_6f0b64d0`／`FUN_6f0b5c90`／`FUN_6f0b6520`／`FUN_6f0b6180` 零引用；屏 11 聊天历史仅 `menuflow/runtime.rs` 屏级直发站（`line_step = px_h×1.3`、x 内缩 4px、字号硬编码 `0.011`、无折行、无 ring）＋`LanChatroomState::chat_lines: Vec<String>`（逐行对象，与 C5 相抵）⇒ 契约未被消费，开写。

- **落码（本窗码面十二件）**：①`glue/textarea.rs`（新，无 feature 门）＝`CTextArea` 运行期对象 `TextAreaState`（ctor 终态／apply[24] 体序／`FUN_6f0b64d0`／追加 `FUN_6f0b5a40`／清空＋追加 `FUN_6f0b6500`／行解析 `FUN_6f0b6520` ring／`set_font`＝`font::chain::set_font_plan` 单源／父链分支 2 回算高）＋`TextAreaDef`＋轨迹类型；②`glue/textarea/anchors.rs`（新）＝VA 锚／运行期与定义侧字段偏移／apply[24] 位表 `APPLY24_FIELDS`／ctor 与几何常量／行框常量；③`glue/textarea/geometry.rs`（新）＝`geometry`／`row_budget`／`row_anchor_offset`／`row_flags_c` 纯核（f32 同序）；④`glue/mod.rs` 声明；⑤`font/misc_ui.rs` 增 `SCREEN11_TEXTAREA_HEIGHT_KEY`／`chatroom_textarea_height()`；⑥`font/markup.rs`：`markup_walk` 行产物补源切片面（`MarkupRow.source`＋宽断续行携色，断行决策零改动）＋`markup_row_sources`；⑦`menuflow/lan.rs`：`chat_lines` 退役→`chat_area: TextAreaState`＋`chat_face_handles`（`(face, 请求字号)` 键形句柄表）＋`sync_chat_font` 两框同源／分键＋`apply_fdf_text_area`＋回显与接收追加同走 `append`＋入屏 `reset_rows`；⑧`menuflow/lan/chat_area.rs`（新）＝`emit_chat_area_rows`（待解析则按文本宽断行入 ring，再按行几何发射末 N 行；字体未解＝`ChatAreaEmitRefusal::FontUnresolved` 显式拒绝）；⑨`menuflow/assemble.rs` 装配期 FDF apply；⑩`menuflow/runtime.rs` 屏 11 旧直发估值站撤销、改调 ⑧；⑪`tests/menu_chat_hist_e0325.rs`（新）；⑫同域旧断言两件（`tests/menu_lan_e0325.rs` t5、`menuflow::lan` 单测两处）。

- **逐条对账（C-HIST-1..5）**：**C-HIST-1**（C1）一次 `FUN_6f2a1f40` 解析同供两框、文本区字号分键 `[FontHeights] ChatroomTextArea`（0.011）／编辑框 `ChatroomChatEditBox`（0.015）；**C-HIST-2**（C2）释旧柄→建新柄→写 `+0x30`→`[vt+0x7c]` 广播、`+0x34` 零写站、行框出字高走父链分支 2（0.011@Y=600→11px→位型 `0x3c343958`）；**C-HIST-3**（C3）ctor `0.015/0/0.01`、MaxLines 0、`+0x21c=1`→真档 apply 后 `0.01/0.0015/0.0/128`、位表体序（滚动条名→2→4→1→8，各位门置 `+0x220=1`＋`+0x224=1`）；**C-HIST-4**（C4）文本宽 `(r−l)−2·Inset`／可用高 `(b−t)−vt18−2·Inset−0.0165`／步长 `行距+行高`（位型 `0x3eec7ae1`／`0x3d441893`／`0x3c3c6a7f`）、行锚 `{+Inset, −(Inset+i·步长)}`、影色 `0xff000000`＋影偏 `(+0.001, −0.001)`＋旗 `|=[+0x10]|2`；**C-HIST-5**（C5）追加＝`旧+"\n"+新`（缓冲 `len(旧)+len(新)+2`／空走 `strdup`）＋尾 `+0x228/+0x22c`、ring 回绕门（`MaxLines` 非 0∧`+0x1e8≥+0x1f8`→写位复位、旧串释放、写位自增）、尾释放 `+0x230`＋`+0x220=1`。

- **查库交叉命中（引用既有 E-ID，不重证）**：①**增补三未决 2 对账收口**——`FUN_6f0a9390(帧, ARGB, &对)`＝影色站（E-0275④：→`rt+0x200`），第 3/4 参＝阴影拷贝位移对（E-0275⑥），行帧主色＝ctor 缺省白（E-0334 事实⑥）⇒ C4「行框文字色 `0xff000000`」读作影色；②E-0169／E-0331 C2′ 已钉 `FUN_6f0bd7c0`＝SetHeight、`FUN_6f0bd960`＝SetWidth（行框第二尺寸实参取值仍属未决 1）；③SetFont 体序／父链分支 2／像素高量化（E-0236②、E-0334 事实⑤、MENU-EV9 E2）与断点偏好（E-0224 事实④）单源复用；④宽断续行携色＝E-0168② `|c` 末色探针（唯一 caller `0x6f0b66cd`∈`FUN_6f0b6520`）的行串成串承载，TEXTBLOCK 每行基色重启不变。

- **证据洞（不选边，产品显式 UNPROVEN）**：①**未决 1 维持**（行预算除数槽字面 40 行／语义 4 行；行框第二尺寸实参）——模型只出 `row_budget` 纯核（两读各钉一向量），**产品可见行数沿换接前几何容量估值**（`floor(框高÷行距步长)`，语料 8 行）；②**未决 6 维持**（`FUN_6f0b6180` 滚到底支谓词与 ring 槽→行框映射）——产品沿「末 N 行、自上而下」承载，模型 `+0x22c` 只置不清；③未决 3／4／5 维持；④**新登记七条**：缺键路径（`FUN_6f099ac0(name,0,0)` 柄像素高未证→显式未解不出字）、行串成串体字节级细节与 `0x200` 上限截断语义（只标记不截断）、窗口尺寸变化是否重断行（不重解析）、`FUN_6f0b5b10` 体（清空／重建行两读，按调用位语义清 ring 与缓存）、`+0x228` 清除站（按调用位复位）、断行 CJK 路径不在 `markup_walk` 转录面、客机入屏（`enter_joined`）是否清历史未取证。

- **勘误候选（登记不裁，归归属窗）**：①增补三事实⑦「测宽 `FUN_6f0cef10`」与 E-0168②／E-0188③「`|c` 末色探针」读法相抵；②`fdf/fields/masks.rs` TextArea 面 attr 标签 LineHeight／Inset 名位对调（位门与定义槽两表一致，套件以位/槽 join 钉死、不对标签）。

- **套件**：新 `menu_chat_hist_e0325`（T0 摘要 LF 归一 sha256 钉＋自检计数／T1 C-HIST-3＋V1〔真档 ctor→apply 终态、`apply_def` 体序、几何位型、真档矩形、同源 face、11px、分支 2 位型〕／T2 C-HIST-1·2＋V2〔三档 face 同源、释旧建新写柄广播、`+0x34` 不写、缺键未解与显式拒绝、建柄失败上行缺省档〕／T3 C-HIST-5＋V3／T4 ring＋V4〔MaxLines 3／128／0、色码不计宽、硬换行、词首站回退、续行携色、行串重走查单行〕／T5 C-HIST-4〔几何位型、锚、行预算两读 40／4、行框常量、位门站、token 对合〕／T6 行框发射〔末 8 行、11.5px 行距、影先主后、(+1,+1) 影偏、金色段逐顶点色〕／T7 真语料端到端／T8 fontraster 真字体断行）。

- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`cargo test -p war3 --features fontraster --test menu_chat_hist_e0325`＝**9 passed; 0 failed**（3.07s）EXIT=0；默认档同套件＝**8 passed; 0 failed**；同域回归 fontraster 档 24 套件 `--no-fail-fast`＝**225 过／1 红**（唯一红 `font_pixels_e0235::menu_tree_text_scale_bands` 主菜单树字形均高 8.9<9.0＝**HEAD 存量**：OPTIONS-ALIGN-W 2026-12-04 任务记录未决③定因〔zh-CN 语料＋该测试 provider 无 CJK 接管〕、LMCREATE-W 2026-12-06 在纯 HEAD 树复现同读数；绿＝`evidence_index_format` 5／`font_atlas_e0224` 11／`font_cellplace_e0150` 7／`font_cjk_atlas_e0275` 3／`font_emit_e0224` 21／`font_kern_e0234` 10／`font_markup_e0111` 13／`font_shadow_e0234` 4／`fontraster_e0217` 4／`game_client_menu` 13／`menu_all_screens_seq_e0306` 5／`menu_chatroom_teamsetup_e0321` 6／`menu_editbox_caret_e0315` 9／`menu_font_chain_e0334` 11／`menu_lan_e0325` 8／`menu_lan_subscreen_e0331` 19／`menu_lmcreate_widgets_e0325` 7／`menu_popup_items_e0334` 5／`menu_s9rows_consume_e0169` 7／`menu_text3_e0334` 17／`menu_text_e0334` 13／`menu_text_emission_e0315` 8／`slot55_loading_band_e0287d` 17）；默认档 14 套件＝**133 过／0 红** EXIT=0；lib 过滤 `menuflow::lan:: glue::textarea menuflow::lan::chat_area`（fontraster）＝**25 passed; 0 failed**；`cargo check -p war3 --all-targets`＝**EXIT=0**（24.90s）；`--features fontraster --all-targets`＝**EXIT=0**（27.73s），触及件零新警告；触及件 rustfmt 单文件 `--edition 2021` 二跑 0 差异（CRLF 检出形逐件恢复）。班中主目录两度被他窗在途破编译所挡（对局线 `tick_exec/native/blight_goldmine.rs`↔`records.rs` 字段未同步、`native/units.rs:668` 语法错，EXIT=101）——不代修，待其收口后重跑即绿。**原版一致性未验收。**

- **沿留（消费窗新登记）**：见详档消费注记三证据洞④七条；另＝行预算与行映射两处 UNPROVEN 承载待 CHAT-LAYOUT-EV2 执行台读数落库后换接（`row_budget` 纯核已在位）。

- **登记**：本节＋任务记录 `.zcode/plans/menu-chat-hist-20261209.md`＋`docs/evidence/e0325.md` 认领块与消费注记三＋`docs/EVIDENCE.md` E-0325 行开发/增补 token＋`docs/TRACKS.md` 台账末节索引菜单行（151）。零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR；共享档四件全从提交时 HEAD 字节构造增量 blob 走 window_stage PATH=BLOBFILE 通道（核父）。

## 第 152 轮（2026-12-09，MENU-E8-W 菜单线消费裁决窗——E-0337 E8 可选面裁决（R145 增补 MENU-E0337-EV2 交付的可选面）：E8-a／E8-b 均不落、维持 E7 沿留；查库五核＝触发三输入（能力位字 DAT_6fbe5d74／FELLBACK 旗 DAT_6fbe5944／有效索引）产品零承载（audio 无 CSoundManager、AudioBackend trait 三原语、Null/Recording 后端）＋等价事件无证据依据＋显示形 show_war3_dialog 已承载但无可达路径＋原版两取串站非「三行」（FETCH_SITES 屏 3 既有行即该站、行数锁=1）＋可达合流臂既有承载；附带 EV2 承载边界句两字并书勘正＋新未决 U-E8-①（DAT_6fbe5944 置位站未钉）；纯文档零行为码、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

- **取号与开工核**：开窗 HEAD `50d1b728`（菜单台账末节第 150 轮；并行窗 MENU-CHAT-HIST-W 在途认 R151）——本节取号 **152**（提交前重读 HEAD 末节核定）。`War3.exe`／`Game.dll` sha256 核符；`git fetch` 后 `origin/main` 同 HEAD；任务书引用提交 `8a0166e4`（MENU-E0337-EV2，R145）在 main 可见；命中即停核查＝E8 无他窗裁决/消费（e0337.md 仅 R145 契约两行、台账无 MENU-E8 节）。在途他窗件（`docs/evidence/e0325.md`／`e0300.md`、`crates/` 下 `font/misc_ui.rs`／`glue/mod.rs`／`glue/textarea*`／`font/markup.rs`、三份未跟踪任务记录）零触碰。
- **产出（纯文档）**：`docs/evidence/e0337.md` 消费注记三（裁决＋核①–⑤＋勘正＋U-E8-①＋沿留与再入场条件）＋`docs/EVIDENCE.md` E-0337 行开发/增补 token＋`docs/TRACKS.md` 台账末节索引菜单行（150→152）＋本节＋任务记录 `menu-e8-adjudication-20261209.md`。零 `crates/` 改动。
- **裁决要点（详见档）**：①原版 state2 三输入产品零承载——`AudioBackend` 仅 `play/stop/set_volume`、生产后端 `AudioBackendBox::{Null,Recording}` 皆非输出后端、全仓无 `DAT_6fbe5d74/DAT_6fbe5944/CSoundManager` 行为承载；②「音频后端能力评估失败」等价事件无证据依据（现有失败信号 `Rejected`／`AudioPoolError` 属装载/播放面，映射到提供者弹窗＝经验设计，且 Null 后端下恒发、Recording 后端下恒不发＝取决于测试后端选择的产品构件行为）；③显示形 `GlueMgr::show_war3_dialog`→`DialogWar3Face::show` 已承载（mode1 生产消费者 `show_lan_error`），但弹窗面＝触发＋取串＋显示，缺触发无可达路径；④E8-a「增三行」形不可直落——原版取串站两处（0x6f298113 键 1|2、0x6f29815a 键 3），忠实形＝FETCH_SITES 屏 3 既有 (case None) 行补三备选键＋`DialogChain`（表无 state 维、`outcome_at` 首命中、屏 3 行数锁=1）；⑤可达合流臂（偏好写 0x17＋列表选中）产品 `apply_popup_pick`→`runtime.rs` PrefEdited 即时写既有承载。
- **勘正（在库 raw 对拍）**：EV2「承载边界定谳」句两字并书——能力位字＝`DAT_6fbe5d74`（`FUN_6f339d80` 返回；写站三处全在重建体 `FUN_6f339df0`：`=0`/`|=1`/`|=2`，E-0283 增补事实⑨ 按址钉）；FELLBACK 旗＝`DAT_6fbe5944` bit0（`FUN_6f339510` 返回 `DAT_6fbe5944 & 1`；清零站＝重建体＋拆除体 `FUN_6f33d380`，拆除体对能力位字零写）。修订读法「能力位写站全在重建体内；拆除体只清 FELLBACK 旗」；结论面（产品无承载）不变。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：EV2 探针 `evidence/parsers/probe_e0337ev2_residues_static.py` 复跑双跑 **47/47**，`probe-only sha256 726c47b5…1293`＝在库摘要逐位同（纯静态件，零 REA job）；`cargo test --workspace --test evidence_index_format`＝**5 passed／0 failed**（EXIT=0）——隔离树（`git archive HEAD 50d1b728`＋本窗 EVIDENCE.md 增量、独立 target；首跑 4/5＝隔离树缺 `docs/evidence/` 详情档致「链接_格式与详情档在档」红，补齐 `docs/` 后 5/5）与主目录第三跑同读数（主目录首两跑被他窗在途破编译所挡：`font/markup.rs` E0061/E0063、`ChatFaceHandles`／`chat_lines` E0425/E0433/E0609，EXIT=101，不代修）；`cargo check --workspace --all-targets`＝**EXIT=0**（隔离树 1m10s；主目录 23.79s）。
- **沿留**：E7／E8 弹窗面（state2 位缺两臂＋FELLBACK 臂）维持沿留，再入场三条件见档（U-E8-① 闭＋能力位等价承载真机侧来源〔TR-HARNESS〕＋屏 3 取串站按「既有行补三备选键＋显示链」形与触发同刀落）；新未决 **U-E8-①**（`DAT_6fbe5944` bit0 置位站未钉，归音频域取证窗）；R141 残余①与 E3 运行期面维持原登记；旁系 E-0114 case0x18 同因沿留归 E-0114 域。
- **登记**：本节＋任务记录 `.zcode/plans/menu-e8-adjudication-20261209.md`＋`docs/evidence/e0337.md` 消费注记三＋`docs/EVIDENCE.md` E-0337 行开发/增补 token＋`docs/TRACKS.md` 台账末节索引菜单行（150→152）；共享档四件全从提交时 HEAD 字节构造增量 blob（EVIDENCE／TRACKS CRLF 守恒、e0337.md／台账 LF 零 CR）走 window_stage PATH=BLOBFILE（核父）。零 REA job、零新 E-ID、零 `crates/` 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。

## 第 153 轮（2026-12-09，CHAT-LAYOUT-EV2 菜单线纯取证窗——屏 11 `CGameChatroom` `ChatTextArea` 行布局沿留定谳（E-0325 增补四）：清账增补三沿留 1–4＝①行预算除数槽＝内高、行框宽＝断行宽＝0.428875（屏 11 运行期，模板滚动条宽 0.0165）②`FUN_6f0a9390` 位移对＝阴影拷贝位移 ③setter 惰性入环→拉取／环泵重算链 ④case 9 接收行格式与规整体＋W3GS `0x0F` 上游链；顺带闭未决 6 与滚动条子定义绑定趟、清空体、MaxLines 落地；探针 259/259 三跑同哈希；契约 C-HIST2-1..7；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

- **取号与开工核**：开窗 HEAD `50d1b728`（菜单台账末节第 150 轮）；派工取号 **153**——班中 `2d851152`（MENU-CHAT-HIST-W 取 151）、`1b9a9202`（MENU-E8-W 取 152）、`b2c393d7`（MENU-E0287-EV2 取 154）与 `9935e632`（MENU-E0287B-W 取 155）先落，本节按号位插于第 152 与第 154 轮之间；提交前重读 HEAD 台账核定 153 未被认领（先落保号，无需让号）。`War3.exe`／`Game.dll` sha256 核符；`git fetch` 代理路 TLS 断，按记忆改直连 `ls-remote` 核。他窗在途件（对局线 `glue/{evtrt/timers,maplist,teamsetup}.rs`、`menuflow/lan/{lmjoin_summary,teamsetup_ui}.rs`、屏 22 槽带消费窗 `fdf/slot55*`／`menuflow.rs`／`menuflow/runtime.rs`／`glue/loadingpump.rs`、`docs/evidence/{e0278,e0336}.md`、对局台账与 HUD／E0287 取证件）零触碰零卷入。

- **产出（纯证据与文档，零 `crates/` 改动）**：`evidence/parsers/probe_e0325f_chat_layout_ev2.py`（主探针）＋`evidence/parsers/e0325f_chat_layout_rig.py`（执行台装配）＋`evidence/parsers/e0325f_chat_layout_sections.py`（执行台节）＋`evidence/summaries/e0325f-chat-layout-ev2.txt`（259 项断言，42,863 B，sha256 `85e3936a…c985`，`--write`／`--check` 三跑逐字节同）；`docs/evidence/e0325.md` 增补四（勘误表＋事实①–⑦＋契约 C-HIST2-1..7＋验收对表 V-H2-1..8＋沿留＋勘误候选）；`docs/EVIDENCE.md` E-0325 行开发/增补 token；`docs/TRACKS.md` 台账末节索引菜单行（153）；本节＋任务记录 `.zcode/plans/menu-chat-layout-ev2-20261209.md`。

- **定谳要点（详见档）**：①`FUN_6f0b5c90` 读到的矩形四分量序＝`{c0 末行边, c1 左, c2 首行边, c3 右}`；`[ebp-8]＝(e2−e0)−2×内缩`＝内高、行预算＝`floor(内高÷步长)`；`[ebp-0x40]＝(e3−e1)−滚动条宽−2×内缩−0.0165`＝行框宽；首个 `FUN_6f0bd7c0` 是滚动条高。屏 11 执行台读数＝8 行、行框宽 0.428875、行框矩形行 i `{−0.463125−0.0115i, 0.014375, −0.453125−0.0115i, 0.44325}`、滚动条 `{−0.5475, 0.45975, −0.453125, 0.47625}`；②`FUN_6f0a9390(帧, 影色, &位移对)`＝影色站＋阴影拷贝位移，`trunc(±0.001×视口∓0.5)`→800×600 处 (+1,−1)（右 1 px、下 1 px）；③宽高 setter 只写因子并入失效环，矩形在消费点拉取或环泵 `FUN_6f0bd6b0` 才重算，帧更新体按 `+0x224/+0x228/+0x220` 驱动行构建→行解析→滚到底/填行；④case 9＝`snprintf(0x14f, "|CFFFED312%s:|R %s", 名 or "?", 规整消息)`→`FUN_6f0b5a40`，规整剥 `|c…/|r/|n` 截 254 字节，上游 W3GS `0x0F` 链逐站；⑤（顺带）`+0x21c`＝自动跟随开关、`+0x22c`＝追加所置视区保持标，滚到底/填行四支＋环下标映射全钉；⑥（顺带）`TextAreaScrollBar` 只落名，`+0x19c` 由 apply[24] 首站绑定趟按「同名＋型 13」绑定子定义，运行期滚动条宽＝模板 Width 0.0165；⑦（顺带）清空体 `FUN_6f0b5b10`＝纯清空、MaxLines 落地即清历史、断行宽＝行框宽同式。

- **查库交叉命中（引用既有 E-ID，不重证）**：E-0169／E-0331 C2′、E-0140／E-0143／E-0222／E-0297（布局求值与失效环）；E-0275④⑥／E-0224 消费注记／E-0220③／E-0217／E-0334 C（阴影通道）；E-0125／E-0158／E-0064／E-0111／E-0266／E-0321／E-0325 增补一（case 表与色码文法、查名、W3GS 封包）；E-0069／E-0054／E-0065／E-0016／E-0052／E-0168／E-0209／E-0315／E-0173（属性表、INHERITS 委派与拷贝集、帧型注册表、apply 表、`SCROLLBAR` apply[13]、SetName）。

- **勘误（本窗执行台定谳，对增补三与消费注记三）**：R150「字面 40 行／语义 4 行」「文本宽 0.461875／可用高 0.047875」「ctor 滚动条高 0.03f」「矩形 `{left,top,right,bottom}`」「`+0x19c`＝滚动条名／`runtime+0x20c`」「行解析高算式」六处读法勘正（40 行／0.047875＝矩形宽高分量对调后的读数）；C4 行几何改述为 `n=floor((H−2·Inset)/(LH+LG))`、`w=W−sbw−2·Inset−0.0165`。**勘误候选（登记不裁）**：E-0334 C「`+0x214/+0x218` 偏移链」的 `+0x218` 半边在 `FUN_6f0a9390` 无写方；E-0140 槽 5 句「ε 内变化才」与字节相抵（`|Δ|≥2^-22` 才清 `+0x54`）。

- **沿留（带界）**：屏 11 聊天事件 `{+8=9,+0x15=pid,+0x18=消息}` 的订阅读方未定位（在档带界：追加器 20 直调站、带内 `+0x15` 字节写站恰 2 且皆非该事件生产方）；断行引擎 `FUN_6f17fc20` 本体与行串成串体未上执行台（消费注记三勘误候选①不裁）；FDF 文本解析入口／INHERITS 分发入口／帧名注册／`slot55` 建帧序未上执行台；增补三未决 5（滚动条绘制面）维持；三标全镜像写方普查与窗口尺寸变化重断行未证；屏上像素一致性未验收（零 War3.exe）。

- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：探针 `--write` 后 `--check` 三跑＝**PASS=259 FAIL=0 SKIP=0／CHECK OK**（EXIT 0，sha256 `85e3936a…c985` 三跑同）；变异自证六项（I／I-static 节）皆红后原样复原；`cargo test -p war3 --test evidence_index_format`＝**5 passed; 0 failed**（0.01s）EXIT=0（主目录、本窗四件共享档增量落盘面后实跑）。

- **登记**：本节＋任务记录＋`docs/evidence/e0325.md` 增补四＋`docs/EVIDENCE.md` E-0325 行开发/增补 token＋`docs/TRACKS.md` 台账末节索引菜单行（153）；共享档四件全从提交时 HEAD 字节构造增量 blob（EVIDENCE／TRACKS CRLF 守恒、e0325.md／台账 LF 零 CR）走 window_stage PATH=BLOBFILE（核父）。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。

## 第 154 轮（2026-12-09，MENU-E0287-EV2 菜单线纯取证窗——E-0287 消费注记九项沿留清账：就绪流生产方双写站同源（事件观察者路 `0x4009007b`→槽3 case0 `FUN_6f2da460`＋槽11 轮询路回调 `FUN_6f30eb80`，同一 `+0x1d0` 字节向量{容量/计数/指针/量子}去重幂等；泵记录哈希 `FUN_6f30c1f0` 节点+0x36=槽号；槽3 三臂触发源补全＝PlayerReady 事件／GameStart 事件 `0x4009007e`（注册带 case 1）／预算定时器到期 tag2→CKeyEvent{+8=tag,+0x10=delay}）＋`+0x1e4` 三写站＝地图自带装载屏在场旗（「装载中」读法勘误候选；E-0165 L40 语义为准）＋行带新门＝game_type_flags bit9（0x200）存档局位＝读档局不建带不注册＋行高＝布局次表 slot7（`FUN_6f0bcdf0` scale×factor／CTextFrame 自适应=E-0315③；FDF Height 0.032 ⇒ 推进 h−0.001875）＋`FUN_6f0bd7c0`=高因子 setter 直写 +0x5c＋失效入环＋CEventTimer 族六体（ctor/析构/拆布防/起定时/重布防/到期 thunk）＋标题行发射体 `FUN_6f2ddef0` 逐句（FontHeights[LoadingTeamHeader]=0.013、MasterFont 色基、内缩 ±0.001、锚容器 y、无 0.001875 扣减；`display_name` 承载勘正=已格式化标题）＋三趟分档＝普通/裁判/观察者（旗＝对局人数≠活跃队伍数∨观察者>1；「封锁趟」勘正＝裁判趟 `[player+0x2a8]`；裁判/观察者趟不查等级＝param4 栈残 0；等级=记录行0成员分表 +0x32）＋种族键跳表（&~0x40 屏蔽；0x41→HUMAN）＋队色下标（+0x264 覆盖/%队色数）＋名字链（懒名 PLAYER+" %d"、AI 基名支 `FUN_6f154050`、0.168/0.181875 分档；`FUN_6f090b00` 真签名=键@ecx+缓冲@edx+容量@栈，全库括号值=容量勘误）；勘误候选七则（E-0287D⑦⑧/E-0271③+E-0238/E-0166⑤升定谳/E-0210⑤/E-0231 班廿一 frame0x18=CNetEventPlayerReady）＋落码契约 C-E0287B-1..7；探针 186/186 双跑同哈希 `6fd8fb06…68e341`；零 REA job、零新 E-ID〔增补落 E-0287〕、零 `crates/` 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

## 第 155 轮（2026-12-09，MENU-E0287B-W 菜单线纯消费写码窗——屏 22 玩家槽带 C-E0287B 契约消费（E-0287 增补二 R154 落码）：C-E0287B-1..7 七件全量落码＝C1 分档旗三趟（旗=state1 人数≠活跃队伍数∨观察者>1；普通按活跃队伍分组＋每队首行前 TEAM_FORMAT 标题〔模板装载在旗判定前·单次装载〕；裁判/观察者趟各一次性标题 COLON_REFEREES/COLON_OBSERVERS；裁判观察者行不查等级）＋C2 行高推进（slot7 scale×factor／CTextFrame 自适应=E-0315③；推进 h−0.001875／标题无扣减；容器高 FUN_6f0bd7c0 直写+0x5c）＋C3 就绪流接线（泵记录哈希转换 QB2-01..07 落码 ready_route〔miss=0xff/无会话=0xff/未初始化行恒等〕；观察者路 push_ready_identifier＋轮询路 poll_ready_route 每帧门；同源定谳落地＝LoadingQueue u32 模型撤销/元素=1 字节槽号去重幂等/R149 push_ready 去重勘正）＋C4 门与带门（+0x1e4 三写站注记改述=地图自带装载屏在场旗；带门 game_type_flags bit9==0 才建带+注册观察者；menuflow enter_loading_screen 带门接线）＋C5 触发源三臂（case0=PlayerReady 0x4009007b/case1=GameStart 0x4009007e 先注销+媒体预滚+arm_wait 接线取数/case2=tag2 到期重布防+CKeyEvent→完成体；§1 静态锚常量族入档）＋C6 名字链（懒名 PLAYER+" %d"(槽+1) 懒名链先行/AI 支=E-0319 path_basename 单源/可用宽 0.181875·0.168 位钉/截断=E-0331 Q11 fit_text_ellipsis 单源）＋C7 种族队色等级（race 字节表+跳表 19 组向量/队色下标 QB4 六向量/等级=记录行 0 成员分表 +0x32 恒等转换 miss=0/Level 臂重锚 dx 0.005·0.025 位钉）；随证勘正四件（push_ready 去重/LoadingQueue 撤销/Blocked→Referee/+0x1e4 注记改述）；新套件 slot55_loading_band_e0287b 23/23＋同域回归 34/34＋lib 1059/0；全量未跑〔多窗口令〕；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

- **取号与开工核**：开窗 HEAD `b2c393d7`（菜单台账末节第 154 轮）认领 **155**；班中 `3750d922`（世界渲染勘误窗）与 `c4882237`（对局线 HUD-EV10-W 取 R211）先落零冲突；他窗在途件（CHAT-LAYOUT-EV2 第 153 轮节〔台账/EVIDENCE/TRACKS 在途增量〕、`glue/{evtrt/timers,maplist,teamsetup}.rs`、`menuflow/lan/**`、`docs/evidence/{e0278,e0325,e0336}.md`、对局台账）零触碰零卷入；提交前重读台账核定 155 未被认领（153 在途节插于 152/154 之间，不涉本号）。War3.exe/Game.dll sha256 核符（未启动未 attach）。
- **产出**：`fdf/slot55.rs`（三新模块注册）＋`ready_route.rs`（QB2 转换）＋`loading_row_content.rs`（名字链/种族键表/队色/等级源/Level 臂）＋`loading_band_fill.rs`（旗式/三趟/标题发射体承载/行高推进/容器高 setter/keys·fmt 捕获流）＋`loading_band.rs`（去重+观察者路+构造预留 0xc+Referee 更名+BandEvent 三变体+模块头未决 6/7/8 闭合改述）＋`glue/loadingpump.rs`（同源统一/+0x1e4 三写站/带门/case1 预滚与 arm_wait 接线/case2 CKeyEvent/§1 静态锚常量族/LOAD_REQUEST_MAP 占位迁挂）＋`menuflow/runtime.rs`＋`menuflow.rs`（带门接线/观察者路与轮询路入口/占位迁挂/in-file 测试随证改写）＋新套件 `slot55_loading_band_e0287b`（§0–§7 全族 23 测，摘要 sha256 `6fd8fb06…68e341` 钉）＋e0287d 套件勘正＋e0287.md 消费注记二＋EVIDENCE E-0287 行＋TRACKS 菜单行（155）+TR-GLUE 可写刀句＋本节＋任务记录 `.zcode/plans/menu-e0287b-w-20261209.md`。
- **勘正（随证四件）**：①R149 `push_ready` 直 extend→去重幂等（EV2 事实⑬；e0287d「重复 id 两次广播」断言随证翻面＝单次广播）②`LoadingQueue` u32 标识队列模型撤销（事实⑬ 同源定谳=就绪字节流同一对象；`LOAD_TASK_MAP` 入队占位不入 +0x1d0，迁挂 `LOAD_REQUEST_MAP` 占位标记）③`BandPass::Blocked`→`Referee`（「封锁趟」勘正=裁判趟 `[player+0x2a8]`）④`+0x1e4` 产品注记改「地图自带装载屏在场旗」（勘误候选 3 的产品承载；登记归归属窗复核）。
- **未决（消费窗新登记，详见档消费注记二）**：①转换 miss（0xff）append 侧特判未逐支（按「槽号去重后 append」字面同路承载）②flag=0 且存在裁判/观察者的趟行为无向量（按趟分类独立于旗承载）③队色 override≠−1 ∧ 槽≥0x10 组合无向量（按契约语序先判槽）④就绪向量 0x100 内联量子不建模（Rust Vec 承载）⑤menuflow fill 编排入口待 GlobalStrings l10n 单源接线⑥EV2 沿留②③④⑤⑥维持。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`cargo check -p war3 --all-targets` EXIT=0（触及面零新告警，余量逐条核对全为既有基线）＋新套件 **23/23**＋同域回归 **34/34**（`slot55_loading_band_e0287d` 17〔勘正后〕/`slot55_loading_e0165` 11/`slot55_ext_e0243` 6）＋lib **1059/0**（loadingpump 七测新/改）＋触及十件 rustfmt --check 九件过（`menuflow.rs` FAIL=HEAD 存量偏差 495/1317/2397 非本窗编辑区不代修；runtime.rs CRLF 纯度复核通过）。
- **登记**：本节＋e0287.md 消费注记二＋EVIDENCE E-0287 行开发列＋TRACKS 菜单行（155）+TR-GLUE 可写刀句＋任务记录；共享档四件自提交时 HEAD 字节构造（EVIDENCE/TRACKS 纯 CRLF、e0287.md/台账 LF）走 window_stage PATH=BLOBFILE（核父）。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。

## 第 156 轮（2026-12-09，MENU-E0165-EV 菜单线纯取证窗——E-0287 消费注记二沿留③④静态项清账：①`FUN_6f76e060` 全函数转录与语义定谳（623B/175 条五参；调用方普查 17 站/16 宿主；自定义装载屏路径串来源链＝地图 w3i 对象 +0x448 装载屏选择域）②`FUN_6f154050` 基名值面复核定谳（E-0319 增补 Q8B-EV5 ⑥/C36 逐条成立＋值面向量＋消费站普查 23 站/21 宿主）；零 REA job〔桥冷实读：驱动未运行、队列 8 件不动不预热〕、零新 E-ID、零 `crates/` 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

- **判读材料**：零桥探针 `evidence/parsers/probe_e0165ev_pathkind_static.py`（capstone 全函数转录＋全 .text E8/E9 字节扫普查＋uc_emu32 真字节原址执行/入参执行）→ 摘要 `evidence/summaries/e0165ev-pathkind-static.txt`（**197/197 PASS**，`--write`/`--check` 双跑逐字节一致，sha256 `508a84b8…8786890`）；Game.dll `e04d1716…0d0c3a` 核符。查库先行＝E-0317 增补头段站（0x6f76e0f3..0x6f76e2a4）不重证；raw 库扫描＝`FUN_6f76e060` 零直接投递（全函数体在库无既有转录＝空洞坐实，本窗补齐）。
- **事实①（沿留③主体，随 E-0165 增补 MENU-E0165-EV）**：签名五参 `(ecx=路径〔NULL→FUN_6f770f50()+0x38 会话缺省〕, edx=w3i 出参〔非空→FUN_6f7617c0 拷贝构造 record+0x18〕, out1/out2/out3 各可空)`；空路径/非地图返 0（零出参写）；缓存 0x6fbee058 查 FUN_6f76a590／插 FUN_6f7699d0；`FUN_6f76ed90` 是否地图门；临时装载体 `FUN_6f120628(0x10, "…WorldLoad.cpp"@0x6fa5a738, 0x1ad, 0)`＋ctor FUN_6f6c02e0→wts FUN_6f6d7e70→TRIGSTR 展开 FUN_6f6f0860（E-0321 Q4 链）→FUN_6f6c31f0→Storm!#403 'delete'；记录三域 +0x3898/+0x38a8（源＝w3i 对象内偏移 0x3880/0x3890 两域拷构造 FUN_6f6fc6d0/FUN_6f76baa0＋dword 尾）与 +0x38b8（FUN_6f76df00(ecx=路径)，kind 内环＝E-0317 沿留维持）；w3i 拷贝构造体 FUN_6f7617c0（461B/111 条）尾段 +0x448 域专用深拷贝（FUN_6f771a66 两站）；**w3i 运行时对象 0x3880B 双证**（slot55 帧 [ebp-0x4268, ebp-0x9E8) 与 record+0x18..+0x3898 等宽）。E-0317 增补头段全对合＋两精化（edx＝w3i 出参读法；+0x38b8 调用形补钉）。
- **事实②（普查）**：17 站/16 宿主——5 站对上在档面＝装载核 FUN_6f1c60a0〔实形 `(ecx=edi, edx=&[-0x399c] w3i 出参, out1=&[-0x39a8], 0, 0)`；E-0212 伪码 `(0,0,&local)` 三参渲染＝ecx/edx 折叠勘误候选〕／小地图准备体 FUN_6f294f60〔E-0169 五参读法字节证实〕／E-0321 Q2 行排布体 FUN_6f2998f0／LoadMapInfo 0x6f2b3930／slot55 0x6f2bd636；新面 12 宿主 census 登记（逐站参数窗入摘要 §2）；同形族 `(ecx=0|路径, &w3i 局部〔FUN_6f1bb730 先清零〕, 0, 0, 0)` 共 9 站；零 E9 尾跳别名、零 imm32 表存储（四节扫）。
- **事实③（装载屏路径串来源链定谳）**：slot55 门链（0x6f2bd603..0x6f2bd671）＝路径 FUN_6f0516f0←[CGameState+0x30]+0x24→FUN_6f1bb730 清零 w3i 局部→`FUN_6f76e060(ecx=路径, edx=&w3i, 0, 0, 0)`→+0x1e4 两写站（0x6f2bd63b/0x6f2bd664）→门式＝返非 0 时 `([ebp-0x3e20]≥0 ∨ byte[ebp-0x3e1c]≠0)?1:0`——两读数＝**w3i 对象 +0x448（装载屏编号 int）/+0x44C（自定义路径串首字节）**；路径支（0x6f2bd790..0x6f2bd80a）＝编号≥0→`FUN_6f701e00(ecx=0, edx=编号, &out)` 编号档名／<0→Storm!#501 拷贝路径串→LoadingBackground vt+0xe8(路径,−1,0)→FUN_6f0a3300→FUN_6f186820(0)。门式五组合＋js 极性两向＝真字节原址 emu 对拍全对。
- **勘误候选三件（登记归归属窗复核；旧证原文不动）**：①E-0287 增补二事实⑫「`FUN_6f76e060(host,0,0,&路径缓冲)`」调用形不成立（缓冲＝edx 出参填入的 w3i+0x448 域，非实参；字节读数本身正确）；②E-0165 L40「(0,0,0)」＝Ghidra 三栈参渲染＋local_3e24/local_3e20 记法差 +4 记法位；③E-0165 B2 自定义路序「非负拷贝/负走编号」极性写反（js＝负走拷贝）。附 E-0212 装载核伪码三参渲染勘误候选。
- **沿留④定谳（E-0319 收口复核节）**：增补 Q8B-EV5 ⑥/C36 基名语义逐条成立（72B/36 条 `ret 4`；ecx=源路径/edx=dest/栈 cap；dest[0]=0 先写；#572 两向较右 +1；尾分隔符＝空串；**#501＝stdcall 3 栈参补钉**——被调方清 12B 与调用点压栈/四 pop 恒等平衡）；值面 7 向量＋1 截断向量（截断域＝桩边界）uc 全对；普查 23 站/21 宿主＝4 站对上在档面（E-0319 路径检查器／E-0317 MapNameValue 两站〔前缀串 `'Maps\Download\'`@0x6f985774 值面登记〕／E-0287 事实⑲ AI 名支 arg 序字节证实）＋FUN_6f76df00 自身取基名（0x6f76df55）等新面；产品 `save_path::path_basename` 对合维持。E-0287 沿留④改述为定谳承载注记；「E-0319 C31」引用形勘误候选＝实为增补 Q8B-EV5 ⑥/C36（C31=SaveComplete 聚合门）。
- **账目**：e0165.md 增补（MENU-E0165-EV，事实①②③＋勘误候选三件）＋e0319.md 收口复核节＋e0287.md 沿留③④收口改述注记＋EVIDENCE 三行 token（E-0165/E-0287/E-0319 增补列）＋TRACKS 菜单行（66–156）＋TR-GLUE 可写刀句更新＋本节＋探针/摘要两件＋任务记录 `.zcode/plans/menu-e0165-ev-20261209.md`。
- **号位与开工核**：开窗 HEAD `9935e632`（台账末节 R155）认领 **156**；班中 `645e8813`（CHAT-LAYOUT-EV2 取 R153 追插于 R152/R154 之间）先落零冲突（台账末节重读仍 R155、R156 空位）；他窗在途件（`crates/**`、`docs/evidence/{e0278,e0313,e0336}.md` 盘面、battle 台账、`evidence/parsers/e0279c_*`/`e0325f_*` 系）零触碰零卷入；提交前重读台账末节核定。
- **验证**：探针 197/197＋`--check` 三跑逐字节一致；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR、零 `crates/` 触碰；全量未跑（多窗口令 2026-12-05）；`evidence_index_format` 定向套件读数见任务记录。
## 第 157 轮（2026-12-09，CHAT-HIST2-W 菜单线纯消费写码窗——屏 11 `ChatTextArea` 行布局精化（E-0325 增补四契约 C-HIST2-1..7 七件全量落码，消费注记四）：C-HIST2-1 行几何＝`row_layout` 定谳形（内高=(c2−c0)−2·Inset 除数/行宽=((c3−c1)−sbw)−2·Inset−0.0165/行数=floor(内高÷步长)＝8；新增 `row_rect`/`scroll_rect` 纯核；旧对调读数 `geometry()` 退役）＋C-HIST2-2 滚动条宽来源＝`ScrollBarState`（ctor 0/1.0/1.0/hidden/宽 0.03 正名 `SCROLLBAR_WIDTH_CTOR`）＋`TextAreaDef.scrollbar_subframe` 绑定趟三重匹配（名＋同名子定义＋型 SCROLLBAR）→施加宽覆写（屏 11 真语料模板 Width 0.0165；负例不绑保 0.03；零写死常量）＋C-HIST2-3 断行输入宽＝行框宽同式（`parse_lines` 宽入参化，模型算出传入、markup 单源零触碰）＋C-HIST2-4 行框阴影＝`shadow_pixel_displacement_screen`（`FUN_6f0d0380/0310` 无上下文支 x 视口宽/y 视口高→屏面 (dx,−dy)）＋影 alpha=min＋V-H2-4 八视口向量＋C-HIST2-5 惰性重算与帧更新序＝新 `layout::LazyRect`（宽高 setter 写因子+环标记不清+0x54/尺度 ε=2^-22/消费点拉取提交）＋模型 `frame_update`＝+0x224→行构建（矩形缺席早退）→+0x228→行解析→+0x220→滚到底/填行＋C-HIST2-6 接收行格式与规整＝`sanitize_chat_message`（五类分派旗 0x600〔`||` 转义亦剥＝F-static 跳表字节钉；「其余转义原样」＝未识别序列〕循环至无截 254）+`format_chat_line` snprintf 0x14f 帽截 334+`append_remote_chat` pid 查名查无 "?"＋case5 同规整体＋空消息构行行为精化＋C-HIST2-7 滚到底/视区保持/环映射＝`scroll_fill` 四支（溢出起步/直接填行/位钳后隐藏/调整支＝在底跟随最新清+0x22c∨标在位=min(位+Δ上限,新上限)）+`first_logical_row`+`ring_index`（写位+逻辑行≥数减一次）+`set_scroll_position` 钳制+`reset_rows` 纯清空定谳；呈现换接＝`emit_chat_area_rows` 重写（UI 矩形 y 翻转反推→`frame_update`→`row_rect` 单源屏幕换算；`legacy_visible_rows` 估值面退役）；语义澄清一件（契约「其余转义」vs 跳表「转义→剥」按字节钉裁定）＋机械差异三件登记（字节截断 vs 字符边界/环成员布尔/+0x22c 检视面）；套件 menu_chat_hist_e0325 扩 T0–T11（双摘要钉+V-H2-1..8）；验证（定向；全量未跑〔多窗口令〕）＝新套件默认 11/11＋fontraster 12/12＋同域回归八套件（8/6/6+7/19/13/17/8/7）＋lib 过滤 36/0＋check --all-targets EXIT=0＋触及十件 rustfmt 过＋CRLF 件纯度 bareLF=0；号位＝开窗 HEAD 645e8813（末节 R155）认领 157〔R156 由 E0165-EV 在途认领〕，班中他窗连落至 2ba847be（R156 落库 a280b7b6）零冲突，提交前重读台账末节核定；账目＝e0325.md 消费注记四＋认领块＋EVIDENCE E-0325 行 token＋TRACKS 菜单行（157）＋本节＋任务记录 .zcode/plans/menu-chat-hist2-w-20261209.md；他窗在途件（glue/{evtrt,maplist,teamsetup} 系、menuflow/lan/{lmjoin_summary,teamsetup_ui} 系、e0278/e0336 盘面、battle 台账）零触碰零卷入；零 REA job、零新 E-ID、零 font/markup 与 render/frameui 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR）

## 第 158 轮（2026-12-10，CHATWRAP-EV 菜单线纯取证窗——屏 11 聊天域证据洞六件清账（E-0325 增补五；消费注记四文尾洞①–⑥可静态范围；机夜休眠断会话后恢复续跑）：洞①屏事件 9 订阅读方＝泵记录协议/事件臂机制/case-9 注册全镜像带界闭合（两 ctor 体定谳：FUN_6f30c950 原位填五域返 1〔全镜像零引用＝死体候选沿留〕/FUN_6f30fbb0 池借 [ctx+0x2290] 返节点，直调恰 1＝FUN_6f30b940 五参直通；泵链入队 [ctx+0xf38]；**勘误一＝增补四事实④上游链末步**：FUN_6f851150＝+0x664 派发器接口调用而默认派发器 vt+0x10（0x6f84f9b0）＝Storm!#403 free＝**记录释放非观察者通知**；事件臂＝索引类字节−1×49 臂（守卫 {0x17,0x1f,0x21,0x2f}）、臂桩 CNetEvent 栈构 ctor {+8=事件 id}＋wire 游标提取器（FUN_6f04d4f0 dword 读器装 +0x14/+0x18）＋FUN_6f30ada0 分发；RTTI 三臂实证＝arm[7] CNetEventGameListDelete(0x4009006b)/arm[25] CNetEventGameClose(0x4009007d)/arm[32] SetTurnsLatency(0x40090082)、arm[31]=聊天命令文本臂（发送侧 GlueChat/GameChat 族）；屏侧机制＝屏 11 vtable 0x6f982f7c slot4 写 [事件+0xc]→节点 vt+0x14、slot5→FUN_6f056340 桶式注册表走查、注册原语 FUN_6f30eda0；**case-9 注册全镜像恰 2 站**＝0x6f2c0368（FUN_6f2c0310 订阅开关：{0x40090069→7,6a→8,6b→9}＝LMJoin 列表三事件族）/0x6f3a0d8b（FUN_6f3a0d10 type==0 臂 GameClose→9）；聊天屏事件 {+8=9,+0x15=pid,+0x18=消息} 生产方带界沿留＝负结论四通道（mov [reg+8],9 全镜像恰 1＝CEventChangeTeam 非；+0x15 字节写全镜像＝两泵 ctor+65 站 init 族+4 像素站；case-9 注册两站均非聊天；+0x18 无 ctor 写方））；洞②断行与行串成串体闭合（FUN_6f17fc20＝UI 域包装第三同族（78a220 入/78a2d0 出）→FUN_6f0cf0f0 纯转发→FUN_6f0d6e10 断点引擎；行环全转录＝FUN_6f0999d0 三出参槽（下行起点/行宽域/消费字节）→行缓冲成串：首段 Storm!#501 strncpy cap 0x200／续行支 FUN_6f0ceea0 先写 |C%2.2x%2.2x%2.2x%2.2x 色前缀（fmt 0x6f95d510）＋Storm!#503 strncat cap 0x200＝**单行 0x200 字节硬帽**；FUN_6f0cef10 返回末色存 [-0x218]→环尾载入 edi＝下轮携色旗；**勘误候选①裁定＝E-0168② 读法成立**（末色探针非测宽，测宽在 db5c0）＝增补三事实⑦「逐段剥色/测宽」两读法勘正；ring 落槽 cap＝非环 strdup 0x186/覆写原位 501(旧长+1) 或 strdup 0x199；写位回绕复核；CJK＝DAT_6fbbd35c 在 d8e40/d6e10/fc20 体内零引用、仅 db5c0 恰 4 站＝**CJK 硬切无专码**（无空格→词首站恒缺→现站硬切自然退化））；洞③⑤滚动条闭合（ctor 尾双注册站＝FUN_6f0ab340(0x40100064,this,1)＋FUN_6f0bf290(0,this,1)——**勘误二＝增补三事实③括注**：bf290 绑 0x4009006b 非 0x40100064；通知绘制面＝FUN_6f0ab060 写全局事件对象 0x6fb66388{+8=0x40100064,+0x10=值}→尾跳 vt+0x10→**CTextArea 全局事件槽 FUN_6f0b6000＝0x40100064→[+0x220]=1**（重填行）；slot66 拇指重排 FUN_6f0ab550 全转录（vt[69] 位算→清锚→SetPoint 左/底轴门）；apply[13] 结构＝6f0863a0 委派→apply[11]→[def+0x1c8] 名串子件臂；模板语料全文摘录＝StandardScrollBarTemplate 四具名槽子件协议（Backdrop/Inc 0.015/Dec 0.015/Thumb 0.01 Knob，贴图四件在档）；洞④三标写方全镜像普查（0x220 计 74 站跨类域；CTextArea 带内站=既有六站族）＋resize 环境写 FUN_6f660 直调恰 2 均不在带内＝**尺寸变化不触发重断行定谳维持**；洞⑥slot55 建帧序静态闭合（FUN_6f0909c0("TeamSetup") 根帧→FUN_6f09ef40 按名链＝FUN_6f09f000 命名实例缓存（桶 0x6fbb9ea4/ac）→FUN_6f0a01d0 实例化入口；ChatTextArea/ChatEditBox/TeamSetupContainer/GameNameLabel 名串实证；执行台全实例化链裁单沿留＝apply 面真字节增补四 I 节既档）；探针 probe_e0325g_chatwrap_ev.py **97/97 PASS** 双跑同哈希（sha256 bd94f5b6…0d783，20,345 B，--check OK）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates 触碰、全量未跑〔多窗口令 2026-12-05〕）

- **判读材料**：零桥探针 `evidence/parsers/probe_e0325g_chatwrap_ev.py`（capstone 子序列逐句钉＋全镜像字节扫描 E8/imm32/disp32/disp8＋MPQ 语料直读）→ 摘要 `evidence/summaries/e0325g-chatwrap-ev.txt`（**97/97 PASS**，`--write`/`--check` 双跑逐字节同，sha256 `bd94f5b6d39199801389d7cd9f47ff3f26bcf30c176ba23370104c416ef0d783`）；Game.dll `e04d1716…0d0c3a` 核符。查库复引（不重证）：E-0334 事实⑦/E-0224④/E-0331 Q11/E-0168②/E-0188③/e0287 增补四/E-0219/E-0210 班廿一/E-0104①/E-0158/E-0064/E-0125/E-0315③/E-0333/E-0069/E-0054/E-0053/E-0065/E-0027/E-0050/E-0016/E-0052/E-0225/E-0325 增补三·四全档。
- **勘误三件（详情档增补五节）**：①增补四事实④上游链末步「观察者通知」＝实为记录释放；②增补三事实③括注 0x40100064→FUN_6f0bf290＝实为双站双原语两事件（bf290 绑 0x4009006b）；③增补三事实⑦「逐段剥色/测宽 FUN_6f0cef10」＝实为行缓冲拼段（首段 501 strncpy／续段 |C 前缀＋503 strncat，cap 0x200）＋末色探针裁定。沿留（带界）＝聊天屏事件生产方剩余通道（泵生产者类字节/调度 kind-0x18 泵侧入队）、FUN_6f0a01d0 全实例化链执行台、FUN_6f0b6430 次级臂、FUN_6f30c950 死体候选运行期裁决。
- **账目与验证**：e0325.md 增补五＋认领块（LF 纯增量）＋EVIDENCE E-0325 行增补 token（CRLF 增量）＋TRACKS 菜单行（66–158，CRLF 增量）＋本节（LF 增量）＋任务记录 `.zcode/plans/menu-chatwrap-ev-20261209.md`；共享档四件提交走 window_stage PATH=BLOBFILE（自提交时 HEAD 字节构造＝仅本窗增量，台账盘面他窗 R159 在途段零卷入）；`evidence_index_format` 登记后实跑（读数见任务记录）；他窗在途件（e0122/e0279/e0315/e0326 盘面、audio/battle 台账、menu-pkg-w12/menu-sp4rows-ev 任务记录、e0279d/e0122b 探针族）零触碰零卷入。
## 第 159 轮（2026-12-10，SP4ROWS-EV 菜单线纯取证窗——屏 4 档案板三未决面清账（面①档案行生成链／面②确认后落盘链／面③窗口键入接线；E-0122 增补事实⑧–⑬＋e0315.md 收口注记五；R158=在途 CHATWRAP-EV 认领本窗顺延取 159））：面①＝**档案集合单例勘误级精化**（FUN_6f214220=惰性取全局 0x6fbe44bc〔Ordinal_401(0x3c,"new")〕无视实参＝**勘误候选①**〔E-0273⑤「按名取 PROFILE 域」不成立〕；布局 {+0 容量,+4 计数,+8 数组,+0xc 粒度,+0x10 当前索引,+0x14 子对象}；FUN_6f209810=当前档/FUN_6f222d00(i)=数组[i]/FUN_6f209830=重分配尾插/FUN_6f222d20=按名查行〔FUN_6f215540=恒等 thunk mov eax,ecx;ret＋FUN_6f120682=Storm!509 _strnicmp 序号 thunk 0x6f94e6b4=0x800001fd〕/FUN_6f222d80=按名索引 −1 miss；**FUN_6f229930=按名选当前档＝勘误候选②**〔flag≠0∧miss→FUN_6f209e60 建；索引→[+0x10]+音频 0x49；miss→空串 0x6f950d90〕）＋**数据源根 FUN_6f226820**（FUN_6f153f60 存档目录→"%sSave\"→FUN_6f156990 扫描原语模式 "*"＋回调 FUN_6f20b170〔目录位门+跳 ./..+`%s%s\Campaigns%s`+".w3p" 存在门〕→FUN_6f21f0e0 载槽→追加→取串 id 0x49 选缺省＝**档案=Save\ 下含 Campaigns.w3p 的目录**）＋**槽装载 FUN_6f21f0e0**（0x488 槽对象{+0x64 全路径,+0x168 目录,+0x26c 节域,+0x47c 存档数组,+0x484 PROFILE}→FUN_6f18b1d0(路径,1)=Storm!281 支装载〔E-0026 双分支消费实例〕→缺节自愈（FUN_6f214a20+FUN_6f2199e0+FUN_6f211aa0）→**PlayerName 键=档名**→ShowScreen(末档)/TutorialCleared(1)/Difficulty(3) 校验全过否则槽丢弃）＋**屏 4 槽55 绑定新面**（CSinglePlayerMenu vtable=0x6f983df4 slot55=FUN_6f2bf6c0；FUN_6f2c38c0=E-0101 注册对屏 4 包装；**[+0x280]=运行期工厂帧 FUN_6f0909c0(ecx=0x6f97c194="List" token,edx=ProfileListContainer)**——war3.mpq 基版 FDF 实读无 LISTBOX 帧=运行期对象；[+0x27c]=NewProfileEditBox/[+0x284..28c]=Add/Delete/SelectProfileButton(id 7/8/9)/[+0x294]=LoadSaved(id1)/[+0x298]=ViewReplay(id2)/[+0x2b8]=Cancel(id6)/[+0x2b4]=ProfileNameText）＋**行生成 FUN_6f2de470 体级全解**（slot94=FUN_6f29ab20 全清〔拆链+计数清+滚动条 FUN_6f0ab3b0 复位 E-0325 ctor 形对合〕→FUN_6f2e8d20(屏,"") 清 ProfileNameText→loop：slot89=FUN_6f28c0a0 薄转发 (item,0,index)→[vt+0x160] 添项（−1 尾追 E-0160① 同族）→`i==0∨Storm!509(entry,当前)==0`→slot83=FUN_6f29ced0 SelectIndex（走 +0x1ec 游走锚→+0x1f4/+0x1f8）＋ProfileNameText=entry）＋FUN_6f291d50 真身（[+0x1f4] 节点→[+8] item TRefCnt 借还=档名串指针）＋FUN_6f2f0f60 刷新（FUN_6f20d830=[槽+4] 进度门→vt+0x10c 批站＝**勘误候选③ vt+0x10c=slot67 焦点位传播器**〔E-0169⑤；旧读法「隐藏」不成立，R128 add_button_enable_write 端口语义随勘误〕）；面②＝**触发站恰 2**（E8 普查：Add 体 0x6f2c70e7＋FUN_6f229930 建支）→FUN_6f209e60→FUN_6f20db00 空位搜索（Save\Profile%d 1..99999 存在性 FUN_6f156550 目录位门）→建目录 FUN_6f20a6b0→新 PROFILE→名→obj+0/路径→obj+100→FUN_6f2199e0 缺省键填充（E-0227④ 替换族站：PlayerName/ShowScreen/TutorialCleared/Difficulty）→**FUN_6f211aa0 尺寸门**（FUN_6f156870 现尺寸 vs FUN_6f18b460 干跑 serialize 新尺寸；新<旧→取串 PROFILE_NEEDDISKSPACE@0x6f9701bc 弹窗不写；≥→FUN_6f18b4e0=jmp FUN_6f189c80=serialize→FUN_6f18c230(path,buf)→释放）＋**serialize 顶层 FUN_6f189740＝E-0227 未决②闭合**（buf≥len+0x1000 扩容+粒度 0x1000+memset→沿 [PROFILE+0x14]（哈希子对象 LRU 环头）节链 node+4 next 逐节 FUN_6f18c4e0（E-227g 节头 [%s]\n+键行+多值引号逗号已档）＝LRU 序（头插新节先出））＋**写 sink FUN_6f18c230＝E-0227 未决②落盘原语闭合**（MSVCR120 fopen(path,"wt"@0x6f9583e4)+fwrite(data,1,len)+fclose+sete 全写位；"wt" 文本模式 \n→\r\n 转换＝MSVCRT 文档语义，真机字节归运行期窗）＋第二宿主 FUN_6f229530（obj+0xcc 域+FUN_6f214990 路径）登记；面③＝**泵分派 case 臂形状**（e244a raw 复读+零桥：case4=单键 FUN_6f05a270〔EDX=键码→节点 0x1c→FUN_6f05ae90〕/**case2=字符流 FUN_6f05a2a0〔count=[+4]、u16 数组=[+8] movzx word 逐字投递〕/case1=键+掩码快照**；kind 值域=记录 EDX 域＝E-0174 未决②沿留）＋投递链=在档 E-0244①③+E-0164①（sink 链→十五键环→CLIO 槽3=FUN_6f09b490→0x40060064 主臂→键码查找 FUN_6f099b30→槽21／0x40060067→槽20／0x40060068→槽24；查找链 9e00→9d7c→9d98→9d88→9d94）＋**屏 4 焦点语料定谳**（NewProfileEditBox 无初始焦点属性〔TabFocusNext 注释行〕⇒初始焦点非 FDF 通道；点击通道=槽14 覆写 0x6f0afa70→FUN_6f0b0260(1)＝R128 同形已落；初始焦点写站沿留）；可落码契约＝**C-SP4ROW-1..3（e0122.md）＋C-SP4-KB（e0315.md）**；FUN_6f0aedf0 体闭合（[ecx+0x1e4] 编辑框文本 getter＝R128 沿留销案）；验证＝零桥探针 probe_e0122b_sp4rows_ev.py 115/115 双跑同哈希（sha256 bdeb9c86…115f246，52,186B）＋零 REA job（桥冷队列 11 未预热未投）＋零 War3.exe 启动/attach＋零运行期探针＋零视觉判读＋零 crates 触碰＋全量未跑（多窗口令 2026-12-05）；账目＝e0122.md 增补（51 行 LF 纯增量）＋e0315.md 收口注记五（8 行 CRLF 增量）＋EVIDENCE E-0122/E-0315 行增补 token＋TRACKS 菜单行（66–159）＋本节＋任务记录 .zcode/plans/menu-sp4rows-ev-20261210.md；他窗在途件（glue/{evtrt,maplist,teamsetup}.rs、menuflow/lan 系、fx_env/image_splat.rs、battle_fx_env_e0313{b,e}.rs、e0264/e0278/e0279/e0313/e0325/e0326/e0336.md、其余三台账、五在途任务记录、e0279d 探针对）零触碰零卷入；沿留（带界）＝FUN_6f156990/存档目录解析链 0x6f154230/FUN_6f20a6b0/FUN_6f205bd0/FUN_6f22f680/FUN_6f22ee10/FUN_6f229530 宿主域未逐句＋"List" 帧 vtable 绑定＝工厂运行期输出（三站体级=CCampaignListBox 派生表 0x6f978f38 slot83/89/94 同体读数）＋屏 4 初始焦点写站＋E-0174 未决②＋真机落盘字节）
## 第 160 轮（2026-12-10，PKG-W 出包窗第十二班——自开窗 HEAD `4bd69c59` 重出 menu_preview 预览包并发布主仓 dist：R144 选项页 OK 五连写/R147 屏 11 五档真字体/R149+R155 屏 22 玩家槽带与就绪流/R151+R157 屏 11 聊天历史两刀随包发布；产物级驱动读数复验（发布件 exe，离屏，零 War3.exe）；零码、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **取号与开工核**：开窗盘面末节第 157 轮（CHAT-HIST2-W `063c7af4`），R158（CHATWRAP-EV）/R159（SP4ROWS-EV）当时在途已认领，本窗顺延取 **160**；班中他窗三笔先落（`78d028e8` R158 落库/`8f09dccb` R159 落库/`3953d21b` SP4ROWS-EV blob 陈旧基回项修复，git diff --name-only 实读零触本窗文件面），本窗提交前重读台账末节核定＝159 落库后本节取 160 **无跳号**。开窗 `git fetch` 后 HEAD=`origin/main`=`4bd69c59`；`sentinel --fix` clean；基准二进制哈希核符（War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`）。主目录在途件（他窗 HPBAR-W 码面 render/mod.rs+healthbar.rs、audio/worldrender 台账、e0264/e0279/e0313 详情档、六支取证窗任务记录）照常不入包——第 106 轮以来同法**隔离树出包**：`git archive 4bd69c59` 显式钉提交＋**钉定 gitdir**（`.gitpinned` 静态 HEAD＋objects alternates，R137 勘误配方；树内 rev-parse 恒返 `4bd69c59`）＋独立 `CARGO_TARGET_DIR`（复用 `.local/pkg-r137-20261209/pkg-target` 温缓存，R140/R143 先例）＋`CARGO_NET_OFFLINE`；零 testdata Junction（R131 先例）。**包源维持开窗 HEAD `4bd69c59`**：班中三笔均为纯取证/纯文档（`git diff 4bd69c59 3953d21b -- crates/` 空＝crates 字节级全等），包面零差异。
- **包**：`dist/menu-preview/menu_preview.exe` sha256 `5a841be2df671c6a191f2d56ff2a05e43e36630336212fb0654af31042e315ec`（10,759,168 B；manifest `source-commit=4bd69c5962be97700ea98a647031c6125270df5e`＝归档提交逐字相等，features `render, fontraster, win32`，build-profile release）。隔离树 `war3rs.ps1 package-milestone` 双跑：首跑 EXIT=0（56.80s 温构建——war3 crate 重编、依赖零重编，25 warning 零错）`REPRO first-run`→二跑 0.25s（0 Compiling cargo 空转）`REPRO previous=current result=match`——**同文件比对口径照实写**（release 链接无 /Brepro，非重编复现）。manifest 溯源＝树内 rev-parse＝钉定提交逐字相等；三方哈希一致（树 dist／pkg-target release／发布主仓 dist 全等）；上包（`8b98714a…`＋manifest，源 `22bfcd47`）备份 `.local/pkg-r160-20261210/base/`；发布事务＝暂存哈希核→备份→`os.replace` 原子上位→回读核一致；dist 黑名单零违反（仅 exe+manifest）。
- **相对第十一班包的新增面（源 `22bfcd47`→`4bd69c59`，44 笔，本窗零码零改）**：**菜单码六刀**＝R144 MENU-E0337-W `b36d780e`（选项页 OK 全量写回五连写 id0–id4＋尾广播＋确认 case0x17 只提交索引＋ChatSupportMenu 键面活读空表）·R147 MENU-CHAT-FONTS-W `b72b05d7`（屏 11 聊天输入框五档真字体：ChatFontFace 五档身份＋图集键五族面标记＋降级链＋MPQ 链装载）·R149 MENU-E0287D-W `03f383e2`（屏 22 CLoadingPlayerSlot 四站绑定＋就绪字节流＋屏 1 宿主装载臂）·R151 MENU-CHAT-HIST-W `2d851152`（屏 11 聊天历史 CTextArea 契约 C1–C5：apply[24] 位表/MaxLines 128/ring/行框几何）·R155 MENU-E0287B-W `9935e632`（屏 22 玩家槽带 C-E0287B-1..7：分档三趟/就绪流接线/名字链/种族队色等级）·R157 CHAT-HIST2-W `063c7af4`（屏 11 行布局精化 C-HIST2-1..7：row_layout 定谳形/滚动条宽绑定趟/LazyRect/frame_update 序/sanitize+format/scroll_fill 四支）；**菜单纯取证/纯文档八轮**＝R145/R146/R148/R150/R152/R153/R154/R156；其余 30 笔＝battle/worldrender/audio/platform 各线（编译入包但不在 menu_preview 菜单运行面，R131/R137 先例同口径）。
- **产物级驱动读数（发布件 exe 复跑；离屏 y=-30000 全程在屏 0 次；exit=0；确定性像素普查＋产品日志行，零视觉判读）**：①主菜单 boot（屏 2）＝五钮墨迹＋LOGO 带正常；②屏 8 玩家名打字＝"Thrall" 出字墨迹（y=101..112 行 n=91）；③屏 9 小地图（R126 面）＝minimap 区 ink=14855/128 行＝归档真图在画；④屏 11 TeamSetup（R132 面）＝`LAN-TEAMSETUP-PLAYERSLOTS rows=10` 十行槽带墨迹＋`LAN-HOST-LISTENING tcp_port=6112`；⑤屏 22 装载槽带（R149/R155 面）＝产物日志三行 `LOADING-BAND host container=LoadingMeleePlayerContainer frame=14 gate=flags=0x0`（带门过）＋`LOADING-INIT budget=3.0`＋`LOADING-REQUEST-PLACEHOLDER ident=1 (不入 +0x1d0 就绪流)`（R155 同源定谳落地）＋装载屏在画（全帧 ink 30787，与屏 11 全帧差异 176,653 px＝真实切屏）；玩家行发射＝单机模拟无 join＝空带（如实）；⑥屏 3 OK 禁用门（E-0167）＝未点 tab 时 `MOUSE-CLICK-NONE frame=OKButton reason=control-disabled`＝原版门转录产物级复现；⑦选项页 OK 写回（R144 面）＝Gameplay tab fired(case0x0)→OK fired(case0x3)→`SCREEN-SWITCHED from=3 to=2 path=delayed-options-0x180`＋重进 REINIT values 分辨率三键 `0x0=800,0x1=600,0x2=16`→`0x0=3072,0x1=1920,0x2=32`＝OK 全量写回五连写语义产物级命中（写回值=显示模式表首档，headless 模式表无 800×600 档所致，环境相关非缺陷）；⑧屏 4 档案板（R128 链）＝四区域读数 delete_pad=(85.7,87.4,107.5,ink0.622)/add_pad=(106.2,108.6,147.7,ink0.625)/select_pad=(71.7,75.9,92.2,ink0.619)/editbox=(87.8,87.8,98.4,ink0.610)＝石台面维持。
- **产物级发现两件（沿留写码窗，本窗零码）**：①屏 11 `ChatEditBox` 聚焦不可达＝输入框带五点 y 扫描（315/328/342/356/370）＋产品实收点击核符（`MOUSE-CLICK-IN press=(191,336)`）而无一聚焦（无文字墨迹/光标；R151/R157 聊天历史行布局读数随之产物级不可达）——机理待查（候选=FDF 生效档锚/命中矩形域），R147/R151/R157 crate 套件验证在案；②屏 3 分辨率下拉展开不可达＝下拉行四点 x 扫描（157..330 深蓝块中心/两端＋431..545 亮框中心）无一展开（同点开/闭互diff 全为动画底噪 3–5 万 px；t2 点 (489,236) 走完全链 `MOUSE-HIT-MISS`、t1/t3/t4 被 options_widgets 消费但 `pm.open` 未置位）——R142 确认弹窗出字读数随之产物级不可达，机理待查（候选=items 装填门/popup 帧矩形域），R136/R139/R142 crate 套件验证在案。
- **验证口径**：打包构建即 `render fontraster win32` 特性组合编译（package-milestone 为该组合唯一编译入口）EXIT=0；全量未跑（多窗口令 2026-12-05）。
- **登记**：本节＋任务记录 `.zcode/plans/menu-pkg-w12-20261210.md`＋TRACKS 台账末节索引菜单行（159→160）＋README 菜单线下一刀句改指本包（保留 R143 回执句原文）；EVIDENCE 零改动。隔离树已清（`git archive 4bd69c59` 可再生）；构建日志 `build1.log`/`build2.log`、驱动脚本与读数留 `.local/pkg-r160-20261210/`。菜单线下一刀＝用户对本包（`5a841be2…`，源 `4bd69c59`）的目测回执——重点＝屏 11 聊天输入框出字与历史行布局（R147/R151/R157）＋屏 22 装载玩家槽带（R149/R155，真机/会话面）＋选项页 OK 写回与分辨率下拉（R144/R136/R139/R142）＋屏 4 档案板（R128 链）＋屏 9 小地图（R126）；产物级两发现（输入框聚焦/下拉展开）待写码窗定谳。

## 第 161 轮（2026-12-10，SP4KB-W 屏 4 编辑框窗口键入接线刀——消费 E-0315 收口注记五 C-SP4-KB；零 REA job、零新 E-ID、零 War3.exe、零 attach、零视觉判读）

- **取号与开工核**：开窗 HEAD `10a20ba0`（台账末节实读第 160 轮＝PKG-W 已落）；本窗认领 **161**。基准身份核对＝testdata War3.exe `487622df…`／Game.dll `e04d1716…` 与 EVIDENCE 基准行逐字一致。
- **落码**（只 `crates/war3/src/menuflow/window.rs`；`runtime.rs`/`sp_profile.rs`/档案 I/O 零触碰——屏 4 列表与落盘归另窗）：按下路由抽 `route_editbox_press(&mut MenuRuntime, now, mods, code, text)`＋IME 抽 `route_ime_commit`（既有 Some(3) 选项／Some(8|11) LAN·聊天／列表屏 Backspace 三臂逐字搬移＝行为等价抽取，headless 测试驱动同一函数体）；新增 `Some(4)` 两臂＝KeyboardInput Pressed（`edit_engine_key_of(code)` 过滤 ESC 0x200→`feed_profile_key` 消费即止不落导航尾→`!ctrl&&!alt` 字符域逐字 `filter !is_control`→`feed_profile_char`）＋`Ime::Commit`（逐字符喂 `feed_profile_char`，沿既有 IME 臂形无 Ctrl/Alt 门）。键码域=E-0174 D7 门表在档单源 `edit_engine_key_of`（零新映射）；字符域=u16 码位逐字（E-0122b F5 case2 形）；多字符文本逐字全喂（consume-stop 落单字投递，E-0244①）。
- **验收**（T1–T7 全走 window 事件臂委托的同一函数体＝Some(4) 分派真覆盖；期望值自任务记录验收表）：T1 点击聚焦后字符逐字入框／T2 槽 21 编辑键（退格/左右/Home/End/Delete 含 cursor==len 零消费门）／T3 Enter 0x201 登记读数不派发（sp_profile 未决①口径）屏号不变／T4 IME 提交逐字（控制字符滤）／T5 未聚焦与框外点击失焦两态零消费零写入／T6 `show_war3_dialog` 模态弹窗门／T7 聚焦态 ESC 路由不吞（0x200 过滤）→`vk_of(0x1B)`→`key_face`→`feed_face` 导航尾屏 4→2。入场/聚焦走真实点击（assemble boot2→SinglePlayerButton 布局中心→NewProfileEditBox 真测叠层布局中心）。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）：`menuflow::window` 5 passed/0 failed（新两测＋既有三测）＋同域 `menuflow::` lib 83/83＋`sp4_profile_board` 1/1＋`menu_editbox_caret_e0315` 8/8＋`cargo check -p war3 --features "render fontraster" --bin menu_preview` EXIT=0（warning 全落他窗在途文件，window.rs 零警）＋触及增量 rustfmt 干净（window.rs import 区两处 HEAD 既有陈旧基不动）。
- **账目**：e0315.md 消费注记十＋EVIDENCE E-0315 行开发/增补 token＋TRACKS 菜单行（66–161）＋本节＋任务记录 `.zcode/plans/menu-sp4kb-window-20261210.md`；`window_stage` 提交只含本窗文件（他窗在途 sp_profile.rs/glue/mod.rs/profile_store.rs/particles 系/e0279 系零触碰零卷入）。
- **沿留**：屏 4 初始焦点写站（收口注记五原样）；Enter 登记事件 0xa/0x6/0xb 语义（sp_profile 未决①）；键码门表 F 键/PgUp/PgDn 域 0x20c.. 未入 `edit_engine_key_of`（E-0174 门表归属窗）；模态弹窗 ESC 关闭链（E-0246/E-0272 域）。


## R162（2026-12-10，SP4ROWS-W 屏 4 档案板真实列表与新增落盘消费写码窗；纯消费零新 job 零新 E-ID）

- **号位**：开窗 HEAD `10a20ba0`（台账末节实读 R160=PKG-W；R161=在途 SP4KB-W 认领，本窗顺延认领 R162 先落保号）；班中 HEAD 漂移 `acf2ca1d`（PRE2DT-W 第 55 轮）＋`2680ca63`（SP4KB-W R161 落库）两笔先落，git diff 实读零触本窗文件面（对方提交信息明示 runtime.rs/sp_profile.rs/glue/{mod,cases/single_player}.rs/profile_store.rs/新套件=本窗面零触碰）＝提交前重读台账末节核定 R161 落库后本节取 162 无跳号。
- **刀面**：消费 E-0122 增补（SP4ROWS-EV）事实⑧–⑬＋契约 C-SP4ROW-1/2/3（交叉核对 E-0227⑤·E-0329①·摘要 e0122b 115/115＋raw Add 体级复读）——
  1. 新建 `crates/war3/src/glue/profile_store.rs`：档案集合单例族＝扫描装载（`FUN_6f226820`→`FUN_6f20b170`→`FUN_6f21f0e0`：`read_dir` 读数序承载不排序〔C-SP4ROW-1〕、目录位门、跳 ./..、`{dir}\Campaigns.w3p` 存在门、PlayerName 键=档名、校验界 ShowScreen∈[0,count−1]/TutorialCleared∈[0,1]/Difficulty∈[0,3] 经 `profile::atoi` 承载）；按名查选（`FUN_6f222d20`/`6f222d80` Storm!509 ASCII 大小写不敏感＋`FUN_6f229930(名,0)` 勘误②选当前）；盘面新建落盘（`FUN_6f209e60`→`FUN_6f20db00`：空位 1..=99999→建目录〔返值不检＝转录形〕→缺省键 `FUN_6f2199e0` 形〔campaign.rs `new_for_profile` 单源＝0/0/1＋DefaultOpen 掩码〕→`FUN_6f211aa0` 空间门〔est≥avail→PROFILE_NEEDDISKSPACE 不写、槽仍建仍追加＝转录形〕→`FUN_6f18c230` 写序〔产品 `std::fs::write` LF 字节，"wt" 文本模式 CRLF 归运行期窗〕；写败仍返槽仍追加＝`mov eax,edi` 转录形）；
  2. `menuflow/sp_profile.rs`：`rebuild_rows`（`FUN_6f2de470` 清列表→清标题→追加行→`i==0∨Storm!509(entry,当前)==0` 选择＝C-SP4ROW-2 形）＋`selected_row_name`（`FUN_6f291d50` 事实⑫）＋Add 建档支全序（create_and_append→`FUN_6f229930(name,0)`→rebuild_rows→`vt+0x10c(0)`→批站实参=行数>0 setg 形〔事实⑬勘误③ 原样承载〕→`FUN_6f2ec6b0(1,1)`）＋状态面 store/rows/profile_name_text/install_root/last_batch_focus_arg/last_add_disk（directory 内存端口退役）；
  3. `menuflow/runtime.rs`：进屏边沿 `ScreenSwitched{to:4}`（屏 2→4 走 case0x1a 直切不经 switch_with_audio）＝惰性扫描一次（`FUN_6f214220` 惰性取形）＋行生成；case7 边沿组装落盘上下文（install_root＝档案板显式承载字段〔`FUN_6f153f60` 推导链沿留；测试覆写临时目录——testdata 只读〕＋campaign_rt 目录＋available_bytes=None〔GetDiskFreeSpaceExA=Win32_Storage 依赖清单外，结构化行〕）；
  4. `glue/cases/single_player.rs`：PROFILE_ROW_REBUILD/PROFILE_REFRESH_BATCH/PROFILE_BATCH_FOCUS_FIELDS 8 站表/PROFILE_NAME_TEXT_FIELD 等常量＋PROFILE_ADD_CHAIN 注释勘误②订正（「清域」→按名选当前档；常量值不变）＋glue/mod.rs 一行挂接。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：新套件 `menu_sp4_rows_e0122b` **10/10**（T0 摘要 sha256 钉 bdeb9c86…／T1 扫描门+枚举序〔read_dir 独立复算〕／T2 校验界六向量＋节门／T3 C-SP4ROW-2 契约向量 {A,B,C} 当前 B／T4 落盘缺省键＋%I64d 掩码钉值 −4035225266123964415·576460752303423488／T5 首空位 Profile3→Profile1／T6 重复名 509 大小写／T7 空间不足无写入·目录已建·槽仍追加／T8 重读／T9 空扫描＋选当前域）；`menuflow::sp_profile` 11/11（含 C-SP4ROW-2 向量＋建档支 journal/选当前/行生成/批站实参）；runtime `sp4_profile_board` 1/1（真实点击链→临时目录落盘）；同域 `profile_e0227` 8/8·`menu_sp_closure_e0329` 6/8→6/6·`glue_cases_e0144` 23/23·`menuflow::runtime` 5/5·`menuflow::window` 5/5（他窗 R161 键入路由消费我改 runtime 面）；`cargo check -p war3 --lib` EXIT=0；触及六件 rustfmt --edition 2021 --check 绿（单文件面；glue/mod.rs 为 mod 根递归污染 maplist/timers/teamsetup 三件已 checkout 还原〔HEAD 形零改动确认〕——rustfmt mod 根坑再证）。
- **勘误候选两件（消费窗注记，详情档 e0122.md 消费注记二）**：①C-SP4ROW-3 契约行「ShowScreen=末档/TutorialCleared=1/Difficulty=3」与摘要 F2 `FUN_6f2199e0` 汇编（push 0/0/1）不符＝事实⑨校验上界（count−1/1/3）误抄入缺省键段——产品按汇编落 0/0/1（campaign.rs 单源同形已档）；②`PROFILE_ADD_CHAIN`「FUN_6f229930(name,0) 清域」注释沿 E-0273⑤ 旧读法＝勘误② 订正「按名选当前档」（值不变）。
- **未决 U1–U10**（登记移交不写猜测）：FUN_6f153f60 存档目录推导链／取串 id 0x49 存储域（跨进程缺省选档）／FUN_6f214a20 缺节自愈与 FUN_6f18aff0·FUN_6f20af50 等值门／save 前置钩 FUN_6f22f680·FUN_6f22ee10·FUN_6f229530·建目录体 FUN_6f20a6b0·扫描原语体 FUN_6f156990／"wt" 真机 CRLF 字节／生产磁盘余量查询原语〔Win32_Storage feature 域〕／确认后删除（case 8 回投支）／进屏侧行生成触发站（引擎 slot55/ctor 域）与 case 0xc 触发注册／列表·标题屏上渲染（运行期 List 帧工厂输出）／批站 8 站逐站业务名。
- **账目**：e0122.md 认领块＋消费注记二（LF 追加）＋EVIDENCE.md E-0122 行开发 token＋TRACKS.md 菜单行 66–161→66–162＋R162 段前置＋台账本节＋任务记录 `.zcode/plans/menu-sp4rows-w-20261210.md`；EVIDENCE/TRACKS 纯 CRLF 守恒 CR=394/261＋锚 count==1 断言；他窗在途件（audio 系 e0129/e0279/e0297/audio 台账、其余任务记录）零触碰零卷入；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。

## 第 163 轮（2026-12-10）MENU-CHATWRAP-W：屏 11 聊天行串成串体消费刀（E-0325 增补五事实⑫⑭消费；契约 C-HIST3-1..3 全量落码）

- **号位与基点**：开窗 HEAD `8d854bde`（台账末节实读第 162 轮＝SP4ROWS-W 已落）认领第 163 轮；`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 核符；纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **消费对账（C-HIST3-1..3；预期全取自在库证据）**：C-HIST3-1 行串成串体＝新 `glue/textarea/rows.rs` `stage_row_strings`（首段支 Storm!#501 cap=min(消费+1,0x200)／续行支 `|C`＋四字节 %2.2x〔fmt 0x6f95d510、解析层 alpha 恒 0xff〔E-0168②〕〕＋Storm!#503 cap=min(10+消费+1,0x200)——**0x200 暂存帽截断语义落码**（增补三「只标记不截断」翻面）＋`markup_last_color`＝`FUN_6f0cef10` 复刻（作用截断后行缓冲）＋环落槽 Storm!#507 全量〔摘要「cap 0x186/0x199」勘误候选＝调试分配行号，登记归归属窗〕）；段承载＝`RowSegment` 行界延伸带（段 0＝缓存原始字节〔E-0334⑦ F9 consumed 口径〕、续段＝`trim_zone_to_row_bytes` 最后行断 token 截断＋尾随空白裁——行尾色 token 归本段探针忠实、下行行首色码 lead 前缀补显金名保留）；前缀源＝lead 优先、探针链兜底（显式断行携色统一）。C-HIST3-2 CJK 硬切无专码＝零新增分支（验收 43/43/14＋重走查单行）。C-HIST3-3 resize 不重断行复核维持＝三标全清换矩形行串逐字节不变＋新矩形断行宽生效（212.375 px→22 字）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`menu_chat_hist_e0325` 默认 12/12＋fontraster 13/13；`menu_lan_e0325` 8/8；`font_markup_e0111` 12/12；lib 过滤 `textarea`(8)/`menuflow::lan::`(23)/`lansession`(7)/`chat_area`(2) 全绿；`cargo check -p war3 --lib --features render,fontraster` EXIT=0；触及七件 rustfmt 幂等＋行尾守恒；`evidence_index_format` 5/5（登记后实跑）。原版一致性未验收（零 War3.exe）。
- **未决移交**：行界字节归属（consumed 含吞除空白/断行 token/行尾色 token 与否）未逐句；`FUN_6f0cef10` 双槽管线寄存器级；`|n` 不随尾裁字节面；截断边缘 lead 保留差异；增补五沿留（屏事件生产方／`FUN_6f0b6430`／静态死体）维持。
- **账目**：e0325.md 消费注记五（LF 追加）＋EVIDENCE.md E-0325 行开发/登记 token＋TRACKS.md 菜单行 66–162→66–163＋台账本节（LF 追加）＋任务记录 `.zcode/plans/menu-chatwrap-w-20261210.md`；EVIDENCE/TRACKS 纯 CRLF 行内替换 CR=394/261 守恒断言；他窗在途件零触碰零卷入；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## R164（2026-12-10，CAMPLOAD13-W 屏 7 case 0x13 非返回场景装载分派消费写码窗；纯消费零新 job 零新 E-ID）

- **号位与基点**：开窗 HEAD `d9ca871b`（台账末节实读 R162=SP4ROWS-W＋第 163 轮=MENU-CHATWRAP-W 已落）认领 R164；基准身份核对＝testdata War3.exe `487622df…`／Game.dll `e04d1716…` 逐字一致；班中 HEAD 漂移（CHATWRAP-W 2f4380e6/242ccc2d、W3ELEG 1a7df2b0/899388f6、LAYS be6b8d09/f8d06ff7、DEVCOL-WB 一批 f75d5b00 等）git diff 实读零触本窗文件面（evtrt 系被 W3ELEG 提交信息明示为在途窗零触碰）。
- **消费对账**（E-0191 事实①②×E-0322 事实①②×E-0149④×E-0306×E-0286 增补四×E-0328/E-0329；raw 复读 out-20261112060708-job-omv0 batch_decompile FUN_6f2ce650 6768B 全文＋out-20261112060638-job-5ur8 callers/strings；查库命中即引零重复取证）：契约 C-CAMP013-1 全量落码＝①`glue/evtrt.rs`：`CampaignScenarioPending`（+0x3d8 驻留 mode＋门读数显式输入快照）＋`CampaignScenarioBranch` 三支枚举＋`resolve_branches` 纯函数（raw 门序直译：OpenCinematic 门〔present∧¬bit60〕命中即终局／Mission0 门〔bit59〕失败落穿背景／−3∧¬w3f 解析=空支）＋`ActionEvent::CampaignScenarioLoad`＋`EventRuntime.campaign_scenario_pending`（域驻留语义不消费——E-0191 raw 无 +0x3d8 写站；与 campaign_back_armed 定时器处置语义有意不对称）＋入场跟进常量（FUN_6f2e2690＋0.001s=0x3a83126f）；②`dispatch.rs`：非返回臂替换回落路由（pending 缺席保持回落承载）＝逐支 `CampaignScenarioLoad`＋分派侧已证效果（Mission0 离场旗 `|=0xffff`〔LEAVE_FLAG_CASES 全清档〕＋失败路尾 E-0147 再布防 tag0x13@0.001s〔FUN_6f2e2690 形〕＋背景支尾 arm tag0x14 媒体缺席停摆臂〔U5〕＋−3 解析失败门=空支 Recorded）；③`menuflow/campaign.rs`：`scenario_pending` 快照构建（catalog/progress 门读数＋节读路径）＋`apply_scenario_branches` 消费（水位线幂等——OpenCinematic 难度回写→bit60 置→cinematic 待接请求；Mission0 bit59 清→难度回写→mission 待接请求〔空串路/load_ok=false 不建请求〕；背景支官方 idx 直用/idx<0=ShowScreen 域/custom 保持 w3f 背景）＋消费后快照重建＋`campaign_entry_followup_arm`（E-0149④ else 形布防）＋pump 接线（ScreenSwitched{to:7} 边沿＋apply 入 pump_sp_closure_screens）＋自定义入场 −3 mode 写站（E-0329 FUN_6f2e5d40 域）；④`register.rs` 一行字段初值。
- **验收（定向；全量未跑〔多窗口令 2026-12-05〕）**：campaign.rs 测试模块 6/6（既有 2＋新增 4：门序真值表〔V4 两门优先/V7 落穿/V8 空支/−2 ShowScreen 域〕／语料全链 V2→V3→V5→V6→V7 从实际 `dispatch_case(7,0x13)` 入口断言资源请求与状态变化〔含 leave_flag=0xffff、TimerMediaAbsent(7,0x14)、NightElf OpenCinematic=IntroX 节值钉、Undead3D_Exp 背景回落〕／V10 入场跟进 arm@0.001s→真实 pump_case_timers 到期→实际入口→bit60 置＋请求在场／V1 无待决域回落路由 CaseRouted 形状保持）；`menuflow::` lib 89/89（含 campaign_back 两跳 1/1）；`glue::evtrt` 28/28；`menu_campaign_scroll_e0322` 5/5；`glue_cases_e0144` 23/23；`menu_sp_closure_e0329` 6/6；`menu_sp_pages_e0320` 4/4；`cargo check -p war3 --lib` EXIT=0（触及文件零新警）；触及四件 rustfmt（campaign.rs 落盘、evtrt/register/dispatch check 绿；evtrt.rs mod 根递归 diff 仅 timers.rs:136 既有基线样式非本窗面不触——mod 根坑三证）。
- **未决 U1–U6**（登记移交不写猜测）：U1 DAT_6fb69018 首入屏 7 值域（BSS 缺省/写站全表）未证——正常入场 arm 产品流暂不触发（pending None→回落既有路由）；U2 FUN_6f2ee7a0(-3) 调用点（自定义入场 0x13 布防站）未证（E-0322 未决②邻域）；U3 对局内返屏 0x6f2f00d0(-1)（E-0328）＝对局域写站本窗不接；U4 FUN_6f2afa40 装载结局＝地图后端缺席显式输入 mission_load_ok（缺省 true）；U5 (7,0x14) 角层媒体时长登记缺席（FUN_6f7c0480 停摆臂承载）；U6 雾/环境音应用沿留（E-0191 未决=face J 相机面）＋装载三连/地图装载媒体·地图后端沿留。
- **账目**：EVIDENCE.md E-0191 行开发 token＋TRACKS.md 菜单行 66–163→66–164＋e0191.md 消费注记＋台账本节＋任务记录 `.zcode/plans/menu-campload13-w-20261210.md`；共享三档＝DEVCOL-WB 文档账目窗第二批在途（EVIDENCE E-0191 行同线、e0191.md 尾部同位）——E-0191 行/e0191.md 待其落库后按通道 B 分层回填，TRACKS 菜单行异行可分离；他窗在途件零触碰零卷入；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。

## R165（2026-12-10，MENU-CHAT-SCROLLBAR-W 屏 11 `ChatScrollBar` 子件、滑块重排与位置通知消费写码窗；纯消费零新 job 零新 E-ID）

- **号位与基点**：开窗 `HEAD = e9241161`（台账末节实读 R164=CAMPLOAD13-W 已落）认领 R165；班中他窗四笔先落（`d9f015c9`/`a2daa16c`/`6ee57dbe` 等）提交前实读 `6ee57dbe`，`git status` 实读他窗在途件（`soundinfo.rs`、`soundinfo/`、`menu_resolution_*` 两套件、`model-sndx-animlookups` 记录）零触本刀文件面；基准身份核对＝testdata `War3.exe` `487622df…`／`Game.dll` `e04d1716…` 逐字一致。
- **消费对账（C-SB-1..5；预期全取自在库证据）**：
  1. **C-SB-1 四件绑定**＝新 `glue/textarea/scrollbar.rs`：`ScrollBarPartKind`（Backdrop/IncButton/DecButton/Thumb）＋`ScrollBarPart`（node/name/background/edge_file/width/height 全自生效 FDF 节点读）＋`ScrollBarParts::bind(tree, scrollbar)`（四具名槽属性→子树同名子定义，`descendant_named` 广搜；背板两形＝自身 BACKDROP 直读／`ControlBackdrop` 绑定名找背板）＋`unplaced_buttons()`。
  2. **C-SB-2 矩形**＝`scroll_rect`（geometry 单源）＋`chat_area::emit_chat_scrollbar_parts`（屏 11 施加矩形 `{−0.5475, 0.45975, −0.453125, 0.47625}`）；背景发射 `emit_scrollbar_backdrop`＝E-0223④ 背景片（Insets 0.004×4 内缩＋TileBackground 平铺 uv）＋`backdrop_border_pieces_xy` 九宫（EdgeFile 模式 8 片）。
  3. **C-SB-3 滑块锚**＝`thumb_offset_ui` 委托 `widgets::SliderState::thumb_offset` 单源＋`thumb_anchor_rect_ui`（垂直 BOTTOM 底边中点对齐）；不另写第二式。
  4. **C-SB-4 通知**＝`ScrollBarState::thumb_offset` ＋ `TextAreaState::set_scroll_position` 通知走 `on_global_event(SCROLL_CHILD_EVENT)`→`+0x220=1`；`event_triggers_refill` 判类（`0x4009006b` 判假＝ctor 双注册勘误 2 承载）。
  5. **C-SB-5 显隐与层序**＝`+0x20c` 隐藏零发射；runtime 屏 11 段滚动条并入 `deferred_editbox_quads` 后、`deferred_textarea_quads` 前＋纹理 `load_cache_misses` 补缺＋表内去重 remap。
- **验收（定向；全量未跑〔多窗口令 2026-12-05〕）**：新套件 `menu_chat_scrollbar_e0325h` **6/6**（T0 摘要 20,345 B／LF sha256 `bd94f5b6…0d783`／`[PASS]` 97／C 节与 G 节标题；T1 真档四件名/尺寸/纹理/`SliderLayoutVertical`/四节点互异/`unplaced` 两钮；T2 短历史零发射＋溢出 10 quad＋`scroll_rect` 同值＋背景内缩 4 px＋平铺 uv>1；T3 pos 0/中/上限锚＋端点贴边＋px 面；T4 锚 12 件＋一次重填＋无通知零审计＋GameListDelete 判假；T5 四件布局矩形不可解＝走查不发射＋发射面逐件唯一）；`menu_chat_hist_e0325` **13/13**、`menu_lan_e0325` **8/8**、`menu_lan_subscreen_e0331` **19/19**；`cargo check -p war3 --features render,fontraster --lib --bin menu_preview` **EXIT=0**（本刀文件零新增告警；`scrollbar.rs` 一处 `unused_mut` 自查修正）；触及五件 rustfmt 幂等＋行尾守恒（EVIDENCE 394/TRACKS 260/runtime.rs 5283 CRLF，textarea 系/chat_area/台账/新套件 bareLF=0）。
- **机械注记（本机执行环境）**：本机 `target/` 下测试二进制 CreateProcess 返回 5（拒绝访问；既有已绿套件 `menu_chat_hist_e0325`/`evidence_index_format` 复跑同现），故定向跑改走 `cargo test --no-run` 取 exe → 复制 `%TEMP%` 执行（cwd 保持项目根，`CARGO_MANIFEST_DIR` 编译期已钉）；非本刀代码差异，后续窗口沿用 `.local/run_test_temp.sh`。
- **未决（登记移交不写猜测）**：①增/减钮运行期定位站（模板只给尺寸无 SetPoint；`FUN_6f0ab630` ctor 五槽初值站／`slot66 FUN_6f0ab550` 只处理拇指）；②按钮点击 `0x40090064`/`0x40090067`、滚轮与按住自动重复站；③`FUN_6f0b6430` 次级臂（`[事件+0x2c]<0`）体未转录；④滚动条帧 `+0x1f8`（E-0315③ aspect）与 `FUN_6f0b64d0` 既有沿留维持。
- **账目**：e0325.md 消费注记七（LF，插于索引行迁移节前）＋EVIDENCE.md E-0325 行开发 token（CRLF 行内）＋TRACKS.md 菜单行 66–164→66–165＋R165 段前置（CRLF 行内）＋台账本节（LF 追加）＋任务记录 `.zcode/plans/menu-chat-scrollbar-e0325-w.md`；零 REA job、零新 E-ID、零 `font/markup.rs` 触碰、零 `render/frameui` 触碰（仅调用）、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## R166（2026-12-10，MENU-EV12 屏 11 `ChatScrollBar` 沿留四项清账纯取证窗；E-0325 增补六；零 REA job 零新 E-ID 零 War3.exe）

- **号位与基点**：台账末节实读 R165 认领 R166；开窗任务书时点 HEAD `a13cd89b`（班中他窗 `a481eac1` 等先落，提交前实读重核、零触本窗文件面）；基准身份核对＝testdata `War3.exe` `487622df…`／`Game.dll` `e04d1716…` 逐字一致。零 REA job（查库＋零桥 capstone 即闭合）、零 `War3.exe` 启动/attach、零运行期探针、零视觉判读、零 `crates/` 触碰。
- **R165 未决四项处置**：
  1. **①增/减钮运行期定位站＝定谳**：`FUN_6f0ab630`（CScrollBar ctor）内建两枚 CButtonFrame——钮 A/inc 落 `[+0x1fc]`（token 0x40110064→值+step）、钮 B/dec 落 `[+0x200]`（token 0x40110065→值−step）；**定位站＝`FUN_6f0abbc0`**（清锚 `FUN_6f0bcb50`×2＋按 `[+0x1e4]` 轴门一次性 SetPoint：垂直 inc TOP(1)←TOP／dec BOTTOM(7)←BOTTOM，水平 inc RIGHT(5)／dec LEFT(3)，偏移恒 (0,0)）；全库直调恰 6（ctor／apply[13] 轴写回后重跑／轴 setter `FUN_6f0954c0`／CTextArea ctor／两站归属沿留）；**slot66（vt+0x108）CScrollBar=CSlider=`FUN_6f0ab550` 共享只动拇指**——R165 `unplaced_buttons()` 缺位就此闭合（产品侧增/减钮按本事实定位）。
  2. **②事件站/相位/滚轮/自动重复＝可静态面全站钉**：注册原语四件桶键硬编码（`FUN_6f0bf020`→0x40090064、`FUN_6f0bf100`→0x40090065、`FUN_6f0bf060`→0x40090067、`FUN_6f0bf290`→0x4009006b），首参＝token；fire 五体与静态事件件（E-0244 既档＋站址补全）；**token 写回 `[事件+8]`**（imm32 普查：0x40110064/65 各恰 2 站、0x40110066 恰 3 站＝fire 侧零写站铁证）；相位门控＝域B bit1（按下即触发）／bit2（释放通知 0x40090065）——增/减钮域B=2|4|0x80 ⇒ 单击恰一步；接收站 `FUN_6f0aba60`（slot3：±step／0→vt+0x4c／0x40110066→撤武装／default→拇指拖拽）；自动重复 `FUN_6f0abd00`（武装）＋`FUN_6f0abd20`（0.125f 门限、方向判钮 A 域A bit2）＋slot11 泵 `FUN_6f0abb20`；滚轮＝CTextArea slot3 事件号 0 臂读 `[+0x2c]` delta（滚动条侧经 0x4009006b 转发同臂汇合）＋键盘滚动臂 `FUN_6f0b6070`（0x205↑/0x207↓/0x20a Home/0x20b End/0x20c/d 翻页，跳表 0x6f0b60e4）。
  3. **③`FUN_6f0b6430` 体转录＝定谳**：`[this+0x20c]`→`SetPosition(值−step, 通知1)`＝下滚一行；对称 `FUN_6f0b6460`＝+step 上滚；旁证臂 `FUN_6f0b6490`/`FUN_6f0b64b0`＝位取下限/上限（直调普查在案）。
  4. **④`+0x1f8`＝E-0315③ step_size 三站定谳**（CSlider ctor 缺省 0.01f／apply[11] bit2 xorps 0x80000000 符号翻转 abs／**聊天滚动条 CTextArea ctor 直写 1.0f 站 0x6f0b58ae**⇒一步一行）；`FUN_6f0b64d0` 既有沿留维持不展开；增补三事实③括注勘误候选登记（`FUN_6f0ab3b0(1.0,1)` 写 +0x1f4，+0x1f8=独立直写站）。
- **入档件**：`evidence/parsers/probe_e0325h_scrollbar_ev.py`（sha256 `a149a2e9…5ca9`）→ `evidence/summaries/e0325h-scrollbar-ev.txt`（219 PASS/0 FAIL，20,137 B，sha256 `6bff7380…c111`，双跑逐字节同）；详情档 `docs/evidence/e0325.md` 增补六（事实⑯–㉑＋勘误候选＋沿留五条）。
- **验证**：定向＝探针自检双跑同哈希；`evidence_index_format` 登记后实跑（见任务记录）；全量未跑（多窗口令 2026-12-05）。
- **账目**：e0325.md 增补六＋索引行迁移两行＋EVIDENCE.md E-0325 行开发/增补 token（增补列迁两段入档）＋TRACKS.md 菜单行 R165→R166＋台账本节＋任务记录 `.zcode/plans/menu-ev12-20261210.md`。

## R167（2026-12-10，MENU-SCROLLBTN-W 纯消费写码窗——屏 11 `ChatScrollBar` 增/减钮定位·点击 token·自动重复·滚轮键盘臂落码；E-0325 增补六消费 C-SB2-1..6 全量；零 REA job 零新 E-ID 零 War3.exe）

- **号位与基点**：台账末节实读 R166 认领 R167；开窗时点 HEAD `69e42b4d`（增补六落库提交；班中他窗 SPLAT-W5b/render-frameui 两件在途零触本窗文件面）；基准身份核对＝testdata `War3.exe` `487622df…`／`Game.dll` `e04d1716…` 逐字一致。零 REA job、零 `War3.exe` 启动/attach、零运行期探针、零视觉判读。
- **R165 未决四项消费处置**（增补六事实⑯–㉑ 全量落码）：
  1. **①定位＝落码**：`scrollbar::button_anchor_rect_ui` 纯核＝定位站 `FUN_6f0abbc0` 轴门分支（垂直 inc `TOP←TOP(1)`＝顶带／dec `BOTTOM←BOTTOM(7)`＝底带；水平 inc `RIGHT←RIGHT(5)`／dec `LEFT←LEFT(3)`；点锚中心对齐、偏移恒 (0,0)）；`ScrollBarParts::unplaced_buttons()` 缺位面退役（`placed_buttons` 在场性）；发射侧 `emit_chat_scrollbar_parts` 布点两钮（宽/高自 FDF 件节点读、轴取运行期 `ScrollBarState::axis`）。
  2. **②事件站/token/自动重复＝落码**：`ScrollBarState` 增五字段（axis/step_size/repeat_accum/repeat_threshold=0.125f/armed）；`TextAreaState::scrollbar_slot3`＝slot3 `FUN_6f0aba60` 五臂转录（±step＋武装／0→vt+0x4c 转发〔投递归 runtime〕／0x40110066 撤武装／default 拇指拖拽）；`arm/disarm/repeat_tick`＝`FUN_6f0abd00/6f0ab860/6f0abd20` 逐句（0.125f 门限、余数留存、方向判钮 A 域A bit2 显式入参）＋`scrollbar_repeat_pump`（基座门显式入参）；相位掩码域B=2|4|0x80 ⇒ 单击恰一步；token imm 普查 J8–J10 与注册原语/fire 体复用既有单源（`evtchain::targets::FAMILY_ROUTER` 同址、`glue::mousehit` 槽14–16/fire 三体）。
  3. **③滚轮/键盘臂＝落码**：`wheel_scroll`＝`FUN_6f0b6000` 事件号 0 臂（delta<0→`FUN_6f0b6430` −step／≥0→`FUN_6f0b6460` +step，聊天 step=1.0 一步一行）；`keyboard_scroll`＝`FUN_6f0b6070` 键码−0x205 六臂＋no-op 三键。
  4. **④step_size 三站＝锚段落定**：`SLIDER_CTOR_STEP_SIZE` 0.01f〔I4〕／apply[11] bit2 xorps abs〔D23/D24〕／聊天直写 1.0f 站 `0x6f0b58ae`〔I16，④勘误候选落定：`FUN_6f0ab3b0(1.0,1)` 写 +0x1f4、+0x1f8 独立直写站〕；`ScrollBarState::new()`＝CTextArea ctor 滚动条段终态。
- **发射布点与序注记**：`ChatScrollBarEmit.unplaced`→`buttons: Vec<(PartKind,[f32;4])>`；发射序＝背板→dec→inc→拇指（**承载推定**：头插序机制〔R165 C-SB-5〕＋ctor 创建序拇指→inc→dec〔B9/B19〕——滚动条内子件绘制序原版未逐证＝登记沿留）；slot66 只动拇指（A10）＝T6 值变化两钮矩形不变断言。屏 11 真档 px：inc `[460.5,453.125,475.5,468.125]`、dec `[460.5,532.5,475.5,547.5]`、纹理表五件。
- **登记移交（不写）**：runtime 实时输入接线（屏 11 鼠标相位→slot3、滚轮泵侧投递 `FUN_6f05a310` wheel 臂未定位＝增补六沿留 2）——转录面已就位，接线归后续菜单输入窗；`menuflow/runtime.rs` 屏 11 段「增/减钮不发射」陈旧注释移交该窗顺手更。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：新套件 `menu_chat_scrollbar_ev12` **7/7**（T0 摘要 `6bff7380…c111`／219 PASS；T1 锚段站址钉＋单源同址互证；T2 V3/V6；T3 V4；T4 V5；T5 ㉑；T6 V7 真语料）；`menu_chat_scrollbar_e0325h` **6/6**（T1 placed/T2 quad 12＋纹理表五件/T5 布点在场）；同域回归 `menu_chat_hist_e0325` **13/13**、`menu_lan_e0325` **8/8**、`menu_lan_subscreen_e0331` **19/19**；lib 过滤 `textarea`(11)/`scrollbar`(4)/`chat_area`(2) 全绿；`cargo check -p war3 --features render,fontraster --lib --bin menu_preview` **EXIT=0**（触及件零新增告警）；触及六件 rustfmt 二跑幂等＋行尾守恒（全 LF）。测试执行通道＝`.local/run_test_temp.sh`（本机 `target/` CreateProcess 5 既有环境注记）。
- **账目**：e0325.md 消费注记八（LF，插于索引行迁移节前）＋EVIDENCE.md E-0325 行开发/增补 token＋TRACKS.md 菜单行 R166→R167＋台账本节＋任务记录 `.zcode/plans/menu-scrollbtn-w-20261210.md`；触及文件面＝`glue/textarea/{anchors,scrollbar}.rs`＋`glue/textarea.rs`＋`menuflow/lan/chat_area.rs`＋tests `menu_chat_scrollbar_{e0325h,ev12}.rs`；零 `font/markup.rs`、零 `render/frameui`（仅调用）、零 `menuflow.rs`、零 `Cargo.toml` 触碰。

## R168（2026-12-10，LOADCHAIN-EV2 装载链沿留纯取证窗——E-0338 四件零桥清账＝会话接口 vt 实现结构／MM case0x16 静态面／+0x610 生产接线面／TLS 身份静态可证部分；零 REA job 零新 E-ID 零 War3.exe 零 crates/）

- **号位与基点**：台账末节实读 R167（MENU-SCROLLBTN-W 在途，任务记录在途未提交）认领 R168；基点 HEAD 实读（班中他窗 glue/textarea 系与 render/frameui 系在途零触本窗文件面）；基准身份核对＝testdata `War3.exe` `487622df…`／`Game.dll` `e04d1716…` 逐字一致（G0 机械钉）。零 REA job（查库＋在库 raw e0338a/c/d 复用＋零桥 capstone 即闭合）、零 `War3.exe` 启动/attach、零运行期探针、零视觉判读。
- **四件处置**：
  1. **①会话接口 vt 实现结构＝定谳（未决1 前半闭）**：ECX 数据流勘正——四原语 `FUN_6f30ed20/6f30eda0/6f30fa20/6f30f560` 逐指令＝table[0xd]→[R+0x10]→[P+8]=CNetData；注册/通知/注销 ECX＝**玩家记录=N+8+slot*0x304**（G1「[TLS 会话+0x34]」持有者勘正为玩家记录，按槽分域）；构造站全链＝boot `FUN_6f0280e0`（Engine.cpp 容器 R，`FUN_6f120628(0x14,"Engine.cpp",0x1e1,0)`＋ctor `FUN_6f0265c0`＋setter 安装 0x6f02819a）→工厂 `FUN_6f2ff190(idx)`（0x23c8 分配→CNetData ctor `FUN_6f3011e0` vt 0x6f987044＝**玩家数组 @N+8 stride 0x304×2 元素 ctor 对 {6f302160,6f303fb0}**→写 P[idx]）→记录基 ctor `FUN_6f3020b0`＝玩家记录 vt **0x6f987010 `.?AVCNetObserver@@`**＋**+4/+0x10 两 CObserver 子对象（ctor FUN_6f055c90）**＋+0x34 64 桶数组（count 0x40）；**派发环本体**＝CObserver（vt **0x6f95651c** `.?AVCObserver@@`，{+0 vt,+4 引用计数,+8 表指针}）：槽2 `FUN_6f056af0`＝get-or-create（0x6f0565e0）＋注册核 `FUN_6f056b10`（node {+4=键=ECX,+0xc=EDX=送达码,+8=target 引用计数++}）；槽4 `FUN_6f0562e0`（键=event+8）→槽5 `FUN_6f056300`（表=[this+8] 空返 0）→`FUN_6f056340` 桶走查（node+4==键→**event+8=node+0xc 载荷覆写**→target=node+8→**vt[3]＝屏槽3**）；eda0 尾跳 FUN_6f311ae0 12B（this=&rec+0x10）、fa20→FUN_6f3130a0 12B（B 表注销）、FUN_6f313040（64 桶＋A 表双清）；访问面普查＝setter 10 站（0xd 安装站 0x6f02819a＋0xe×3 provider 族）、getter `mov ecx,imm` 索引域 **{0x5×28, 0xd×220, 0xe×39}**。
  2. **②MM case0x16 静态面＝定谳（未决5/沿留② 销案；E-0271 未决②闭）**：case22 臂=0x6f2d270d（注销键补钉=**0x4009007d**＋DAT_6fb69028=2＋FUN_6f2e4470(1) 延迟切屏）；**注册站全库恰 2**＝FUN_6f30eda0 EDX 参=node+0xc 送达码（FUN_6f056b10 体级）：0x6f2d3cfb（宿主 FUN_6f2d3c80，键 7d/送达码 0x16/target=&MM+0x370 句柄/slot=event+0x10）＋0x6f2b1018（键 0x400900ec，BN/NetGlue 域）；**arm/disarm 对合链**＝MM case0x15 臂 0x6f2d26f7（`lea ecx,[edi+0x370]`→FUN_6f2d3c80 kind==1 支武装 7d 键）→session 通道 fire→送达码 0x16→target vt[3]→case0x16 臂同键同值注销；键 7d imm32 生态 33 站（C7 形事件码写站候选×4＝FUN_6f2d186e/6f2d19e0/6f2d1d80/6f2d30e0）；**准确 fire 站=网络泵 wire 域，E-0271 刀二 P3 口径维持**。负结论：ed20/fa20/ada0 首栈参-0x16 与 6a16 形零命中；`FUN_6f0b0130`＝屏侧聚合注册原语（键 0x400b0064 固定）30 站码解码——0x16 唯一站 0x6f2bc213＝BattleNetWorking 屏（BN 域非 MM）；`FUN_6f0bb810`＝双字段 setter 非 fire（G4 候选③定性勘正）；event+8=0x16 C7 形 7 站全带外或入场参数块；MM 槽55 名对无 22——G4 两候选落定，真身=7d 键 B 表送达码。
  3. **③+0x610 生产接线面＝登记**：语义引 E-0319 EV2③/EV3③ 不翻案（值域 {0,1} latch；写方全谱五站字节级复验 PASS）；接线定谳＝FUN_6f30f560＝R→P→CNetData[2]→**N+0x610**；工厂 P[idx] 写站 FUN_6f2ff190 0x6f2ff1f4/f7；**消费面普查 13 站**（slot55 0x6f2bd9a7 域/FUN_6f2856d0/FUN_6f281770/FUN_6f282140/6f287020/0x6f2bcd60×2/0x6f2d4240/0x6f2d448d/0x6f2d4652/0x6f3520f0/0x6f3a4070/FUN_6f3a56d0〔E-0192〕）；slot55 尾段字节窗钉 0x6f2bd99c。写码归后续消费窗。
  4. **④TLS 身份静态可证部分＝定谳（动态面只登记）**：两级访问代数终裁＝FUN_6f04efb0 体 27B 逐字节钉——**ECX=表索引、TLS 槽号=全局 [0x6fbb8628]**（E-0206 事实①「签名伪影候选」终裁成立）；FUN_6f158a30=TlsGetValue 包装（IAT 0x6f94e2f4/0x6f94e198 钉）；索引簇全库 6 站（0x6f04ef90..f018）；**安装站 FUN_6f04efe0**＝TlsAlloc 包装 0x6f158a10→存索引→0x6f158a60→就绪旗 [0x6fbb8624]=1；拆除体 0x6f04ef90；0x6f158a10/20/60=TlsAlloc/TlsFree/TlsSetValue 包装 IAT 钉。对合注记：E-0206/E-0230「TlsGetValue(13)[+0x34] 链死」读法按两级代数＝「槽 13」系表索引 13 非 TEB 槽（采样事实不动、不翻案，读法张力移交运行期窗）。
- **入档件**：`evidence/parsers/probe_e0338ev2_loadchain_ev2.py`→`evidence/summaries/e0338ev2-loadchain-ev2.txt`（**134 PASS/0 FAIL**，943 行，sha256 `0db00d02e63d0453923455af3cb5c5c18f97f5d3f8ea781616dd723198d306ed`，--check 双跑逐字节一致）；详情档 `docs/evidence/e0338.md` 增补节（①–④＋未决项更新四条）。
- **沿留移交**：键 7d 事件准确发出站（网络泵 wire 域＝P3 既有口径）／[MM+0x370] 子对象身份（vt[3] 实现＋+0x370 写方带 FUN_6f2b8198/6f2b8840/6f2bcc1d 关系）＝新增小项／CallbackObserver 独有槽 3/7/9（6f30fee0/6f306ba0/6f30ca60）体级／A/B 表 fire 触发语境（E-0210 泵域既有面）／TLS 动态身份（TEB 槽号/表基/跨线程序＝他机通道）。
- **验证**：定向＝探针自检双跑同哈希；`evidence_index_format` 登记后实跑（见任务记录）；全量未跑（多窗口令 2026-12-05）。
- **账目**：e0338.md 增补节＋tr-glue.md 待取证⑧/前沿行两处＋台账本节＋任务记录 `.zcode/plans/loadchain-ev2-20261210.md`；EVIDENCE.md/TRACKS.md 不在本窗文件域（索引 token 归收班窗）；零 `crates/` 触碰。

## R169（2026-12-10，MENU-INPUT-W 纯消费写码窗——屏 11 `ChatScrollBar` runtime 实时输入接线落码（E-0325 增补六事实⑰–⑳ 消费续刀＝R167 登记移交两件全量）；零 REA job 零新 E-ID 零 War3.exe）

- **号位与基点**：台账末节实读 R167 认领 R168（**撞号让号存证＝R168 被 LOADCHAIN-EV2 取证窗 df915a36〔19:39:37〕先落库占用，本窗 cffe6f6e〔19:43:50〕后落，按先提交保号惯例让号改 R169，本节随更正提交改号**）；开窗任务书时点 HEAD `e26c119f`（R167 落库提交；工作树 worldrender-parity-ledger＋render/frameui 两件 M 为他窗在途零触）；基准身份核对＝testdata `War3.exe` `487622df…`／`Game.dll` `e04d1716…` 逐字一致。零 REA job、零 `War3.exe` 启动/attach、零运行期探针、零视觉判读。
- **查库翻面（R167 沿留 2 处置）**：滚轮泵侧生产站**在库**——case12 `FUN_6f05a0e0`（float 增量+坐标→`FUN_6f05ae90` 投递）＝E-0244 事实①＋E-0273 未决④闭＋E-0277「滚动泵链全序」三处在档，增补六沿留 2 的「未定位」读法勘正为查库缺口；E-0277 同处明记 **sink＝运行期注册域沿留**（接收帧如何成为滚轮 sink 未证）＝本窗屏级路由工程承载的边界依据。**键盘臂到达链未证**：`FUN_6f0b6070`＝CTextArea 槽 21（e0325e 摘要）＋E-0244③ 0x4006006x 族通用链在档，但屏 11 ChatEditBox 持焦下 ChatTextArea 成为键目标的焦点域路径无在档证据——不接线，登记移交取证窗（转录面 `keyboard_scroll` 维持）。
- **消费处置（W1–W4 全落）**：①W1 相位→slot3＝`lan.rs` 按下部件登记 `chat_scrollbar_pressed`＋`handle_mouse_press_ex_xy` 布点命中臂（token 0x40110064/65→±step＋武装，按下即触发单击恰一步）＋`consume_chat_scrollbar_release`（0x40110066→撤武装，捕获语义释放位置不回测）＋`cancel_chat_scrollbar_press`（焦点丢失撤防）；命中矩形＝`chat_scrollbar_button_rects_px` 与发射布点单源（emit `buttons` UI→px 同源，零第二几何链）。②W2 重复泵＝`runtime.rs` `pump_chat_scrollbar_repeat` 挂 `pump_case_timers` caret 泵同站（slot11 `FUN_6f0abb20`；`base_update=true` 显式承载同先例；`inc_pressed`＝登记==Inc 域A bit2）。③W3 滚轮＝`feed_wheel` 屏 11 臂→`wheel_scroll`（`[ev+0x2c]`；宿主通道无光标位＋sink 注册域沿留 ⇒ 屏级路由同列表 carrier）。④W4＝`runtime.rs` 屏 11 段「增/减钮不发射」陈旧注释更正为事实⑯ 布点发射现势＋`scrollbar.rs` 档头④移交项改已落码态。
- **套件**：新外部 `menu_input_scrollbar_e0325`（T0 两摘要钉〔e0325h 219＋ev-p1-mousehit 94 与 case12/槽14/15/16 锚行〕／T1 接线锚常量〔token 三件/域B=2|4|0x80/七站址/`[ev+0x2c]`〕／T2 真档布点单源＋V7 px 钉＋隐藏空表／T3 pub 缝相位→slot3）；新内部 `menuflow::mouse::scrollbar_input_tests`（全缝四测：相位→token→±step→武装→0.125f 过门→释放撤武装零步进→dec 方向判；滚轮双向；布点外不消费；焦点丢失撤防——真语料 12 行 `apply_def`＋`frame_update` 真状态机溢出态）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`menu_input_scrollbar_e0325` **4/4**、lib `scrollbar_input_tests` **4/4**、同域 `menu_chat_scrollbar_e0325h` **6/6**／`menu_chat_scrollbar_ev12` **7/7**／`menu_chat_hist_e0325` **13/13**／`menu_lan_e0325` **8/8**／`menu_lan_subscreen_e0331` **19/19**、lib 过滤 `menuflow::`（102）／`textarea::`（11）／`chat_area`（3）全绿；`cargo check -p war3 --features render,fontraster --lib --tests --bin menu_preview` EXIT=0 零 error（触及件告警全数 HEAD 既有）；触及八件 rustfmt `--check` 幂等＋行尾守恒（CRLF 件守 CRLF、LF 件守 LF、新件纯 LF）。测试执行＝外部 `.local/run_test_temp.sh`／lib temp 复制通道（本机 `target/` CreateProcess 5 既有注记）。
- **账目**：e0325.md 消费注记九（LF，插于索引行迁移节前）＋索引行迁移一行（开发列裁迁「消费注记一至六＋增补一/二注记」）＋EVIDENCE.md E-0325 行开发 token（CRLF 行内，新列 99 字守整格上限）＋TRACKS.md 台账末节索引菜单行（167→168，CRLF 行内）＋台账本节（LF 追加）＋任务记录 `.zcode/plans/menu-input-w-20261210.md`；触及文件面＝`menuflow/{runtime,assemble,mouse,lan}.rs`＋`menuflow/lan/chat_area.rs`＋`menuflow/mouse/scrollbar_input_tests.rs`＋`glue/textarea/scrollbar.rs`（档头）＋tests `menu_input_scrollbar_e0325.rs`；零 `render/`、零 `Cargo.toml`、零他窗在途（frameui/editbox·text 两件 M 不卷入）。

## R170（2026-12-10，MENU-EV13 屏 11 `ChatScrollBar` 键盘臂到达链＋子件绘制序逐证＋增补六沿留扫尾纯取证窗；E-0325 增补七；零 REA job 零新 E-ID 零 War3.exe 零 crates/）

- **号位与基点**：台账末节实读 R169（MENU-INPUT-W）认领 R170；开窗时点 HEAD `378bedec`（R169 让号更正刀落库；工作树 font/frameui 系与 glue/cases 一件 M＝他窗在途零触本窗文件面）；基准身份核对＝testdata `War3.exe` `487622df…`／`Game.dll` `e04d1716…` 逐字一致。零 REA job（查库先行命中即引＋零桥 capstone 即闭合）、零 `War3.exe` 启动/attach、零运行期探针、零视觉判读。
- **三件处置（R167/R169 登记移交＋增补六沿留）**：
  1. **①键盘臂到达链＝定谳**（增补七事实㉒㉓）：0x40060064 主臂 `0x6f09b5f0` 体级全钉＝getter `FUN_6f099b70`（9d7c 键捕获＞9d98 焦点＞9d94/9d88 兜底 cmovne）→槽50 `call [vt+0xc8]`→槽49 `call [vt+0xc4]`（**四类共享 `xor eax,eax; ret`＝返 0 实证，不短路**）→模态窗 `FUN_6f0576f0(2)/(1)/(0)` 三站→接管者 `FUN_6f09bd80`→0x203 双击体 `FUN_6f09bdb0`（内含焦点移交×3＝0x6f09bddf/df4/be14）→键码查找 `FUN_6f099b30`（模态哈希 `FUN_6f099e00`＞9d7c＞9d98＞9d94/88）→**目标槽21 `call [vt+0x54]`**；CTextArea 槽21＝`0x6f0b6070` 四类唯一覆写（基 `0x6f09b9b0`＝尾跳 vt+0x10 fire 重派发）；键码门 `FUN_6f152dc0` 机械全解（VK 0x21..0x24→0x20c/0x20d/0x20b/0x20a、0x25..0x28→0x204..0x207＝滚动臂键域）。**焦点域路径**：焦点移交 `FUN_6f09cca0` 体（9d9c 锁门→旧焦点槽44→arg1=0∨arg3==候选清零→候选槽43 试接→过门写 9d98）；槽43 试接 `0x6f0beed0`＝域A bit0（基 ctor 缺省 1）∧**域B bit7 清→接受（域A|=2）**，否则子树候选 `FUN_6f099d50/6f099cb0`→移交他者自拒；**屏 11 slot55 `[edi+0x1fc]`=ChatTextArea（名串 0x6f97ef70 机械对拍）被置域B|=0x80（站 0x6f2bcea5-b0）＝焦点改派旗**；ChatEditBox=`[edi+0x200]`（0x6f98322c）仅缓冲容量站（0xfe→`FUN_6f0b05f0`＝254）无 0x80 站＋FDF `TabFocusDefault; TabFocusNext "StartGameButton"`（增补一语料）⇒ **键盘滚动臂 `FUN_6f0b6070` 在屏 11 无静态可达路径**（焦点恒在 ChatEditBox／Tab 链后继；方向键达编辑框槽21 覆写 `0x6f0af7b0` 键码−2 跳表＝E-0315⑤ 族既档）；转录面 `keyboard_scroll` 维持不接线判定升级为「静态不可达」定谳。焦点安装对＝槽25 `FUN_6f09c170`（KEYBOARDFOCUSCONTEXT 建挂，callers 恰 2＝`FUN_6f0998e0` 装上下文＋c8 按下 helper）＋拆除助手 `FUN_6f09b960`（焦点自清＋槽26 `FUN_6f09bf80`）；编辑框族槽3 激活臂 `FUN_6f0af340`（0x40090069→直接焦点移交 this,1,0,0＋弹层显隐）；五类编辑框虚表槽43 全＝覆写 `0x6f0afb20`（基试接前置，接受门同基＝bit7 仍须清）。
  2. **②子件绘制序＝勘正定谳**（增补七事实㉔）：四类槽9 全共享基体 `FUN_6f099210`（无覆写）；体序＝第一设备带（0x6f0993d7）→**自渲染族 槽11/12/13（0x6f099446/44d/454）→子链环（0x6f09946d 起：`[this+0x1c]` 头、node+0xc 取子、子槽9 递归、node+8 步进）**→第二设备带（0x6f0995a6）⇒ 自身内容（背板）先于全部子件；挂链 `FUN_6f098390`（SetParent `FUN_6f09d2b0` 尾调）：z 扫描 +0xa8、新节点落 `[parent+0x18]`、**空表标记别名 `[M+4]`≡`[parent+0x1c]`（0x6f09844d-5b 逐指令）⇒ `[+0x1c]` 恒持最旧端**、渲染环自 `[+0x1c]` 起 ⇒ **绘制序＝创建序**；三子件 ctor 实参全 `(owner,0,0)`（z 全 0 扫描不触发）；创建序＝拇指（CSlider ctor 0x6f0ab662）→inc（0x6f0ab6c4）→dec（0x6f0ab75b）；探针内机械模拟对拍（D6）。**★判定＝背板→拇指→inc→dec；R167 发射序「背板→dec→inc→拇指」勘正成立，消费窗按本序改 `emit_chat_scrollbar_parts`**。textarea 层行帧 vs 内嵌滚动条 z 序沿留。
  3. **③增补六沿留扫尾**（增补七事实㉕）：沿留1 闭＝`0x6f0acec7`∈`FUN_6f0acdf0 [0x6f0acdf0,0x6f0ad016)`（内嵌滚动条装配体变体；caller 唯一 0x6f08ebe6）、`0x6f0b4484`∈`FUN_6f0b4350 [0x6f0b4350,0x6f0b4554)`（同族变体＋聚合注册 `FUN_6f0b0130`；caller 唯一 0x6f08f106）；沿留2 销案＝wndproc 滚轮段 E-0174 D7 在档＋环压入体 `FUN_6f153650` 本窗复验 14 站全落 wndproc 体＝唯一调用函数（泵侧 case12 R169 查库翻面既闭）⇒ 投递侧全链闭合；沿留3 闭＝`0x6f2b99f1`∈`FUN_6f2b9990`（LAN 带聊天清空+滚到顶 handler；E8 零直调＝vtable 槽候选）、`0x6f2e8517`∈`FUN_6f2e8470`（帧树重建+滚到顶+焦点移交×2；callers={0x6f2ba8ed,0x6f2d0f15}）、`0x6f3945f6/0x6f394659` 同∈`FUN_6f3940e0`（对局带大体；零直调）；沿留4 静态面闭＝`FUN_6f30c950` E8 零站＋全段字节模式零引用＝静态死体定性（间接面沿留）；另登记 9d88/9d94 兜底全局站清单 12/8。
- **入档件**：`evidence/parsers/probe_e0325i_kbdraw_ev.py`（sha256 `b10f01e71d3a8bed8420651ccb0167aa56f400daf09d8e916663249e6175c76b`）→ `evidence/summaries/e0325i-kbdraw-ev.txt`（**140 PASS / 0 FAIL**，11,981 B，sha256 `fbbbb4fbd96c4fdc20130fe429933413d9b8300146b1e230101453abbf965382`，`--write`/`--check` 双跑逐字节同）；详情档 `docs/evidence/e0325.md` 增补七（事实㉒–㉕＋沿留五条）。
- **验证**：定向＝探针自检 140/140＋双跑同哈希；`evidence_index_format` 登记后实跑（见任务记录）；全量未跑（多窗口令 2026-12-05）。
- **账目**：e0325.md 增补七（LF，插于索引行迁移节前）＋台账本节＋任务记录 `.zcode/plans/menu-ev13-20261210.md`；**EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域**（索引 token 与轨道行归收班窗，沿 R168 先例）；零 `crates/` 触碰、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 第 171 轮（2026-12-10，PKG-W 出包窗第十三班——自开窗 HEAD `27964732` 重出 menu_preview 预览包并发布主仓 dist：R161–R169 菜单码九刀＋E-0338 装载真链/E-0187 fdf 对账/FONT-W 字体线随包发布；产物级驱动读数新旧包同机并跑复验；零码、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **取号与开工核**：开窗 HEAD `27964732`（台账末节实读 R169，当时 R170=MENU-EV13 在途未落，按调度令取 171 并注号位错开；**班中 R170 先落库 `086c44cb`**＝本节序号恰成实顺、无跳号）。`sentinel --fix` clean；基准身份核对＝testdata War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 逐字一致；开工 commit 余量巡检 FreeVirtual 27.79GB（护栏线以上）。主目录在途件照常不入包——**班中他窗两笔先落**＝`8610e139`（WSIM-W 对局线 R222，含 crates/ 面＝**不入本包源**，属 game_client 对局运行面）＋`086c44cb`（R170 纯取证/文档）；**包源维持开窗 HEAD `27964732`**（R160 先例），两笔差面归下一出包窗卷入。第 106 轮以来同法**隔离树出包**：`git archive 27964732` 显式钉提交＋**钉定 gitdir**（`.gitpinned` 静态 HEAD＋objects alternates，R137 勘误配方；树内 rev-parse 恒返钉定提交）＋独立 `CARGO_TARGET_DIR`（复用 `.local/pkg-r137-20261209/pkg-target` 温缓存，R140/R143/R160 先例）＋`CARGO_NET_OFFLINE`；零 testdata Junction（R131 先例）。
- **包（三件套）**：`dist/menu-preview/menu_preview.exe` sha256 `8c3bf39d4965ceafe40a75479d00f76b4ea86ffc11378f335d0ac03f18d929cd`，**10,813,952 B**，manifest `source-commit=2796473229a6030bd710da50601a2be41238c070`（＝归档提交逐字相等），features `render, fontraster, win32`，build-profile release。隔离树 `war3rs.ps1 package-milestone` 双跑：首跑 EXIT=0（1m05s 温构建——war3 crate 重编、依赖零重编，26 warning 零错）`REPRO first-run`→二跑 EXIT=0 cargo 空转 `REPRO previous=current result=match`——**同文件比对口径照实写**（release 链接无 /Brepro）。三方哈希一致（pkg-target release／发布主仓 dist 全等）；上包（`5a841be2…`，10,759,168 B，源 `4bd69c59`）备份 `.local/pkg-r171-20261210/base/`；发布事务＝暂存哈希核→备份→`os.replace` 原子上位→回读核一致；dist 黑名单零违反（仅 exe+manifest）。
- **相对第十二班包的新增面（源 `4bd69c59`→`27964732`，70 笔，本窗零码零改）**：**菜单码九刀**＝R161 SP4KB-W `2680ca63`（屏 4 编辑框窗口键入接线）·R162 SP4ROWS-W `85385af1`（屏 4 档案板真实列表与新增落盘）·R163 CHATWRAP-W `2f4380e6`（屏 11 聊天行串成串体 C-HIST3-1..3）·R164 CAMPLOAD13-W `d5c6df25`（屏 7 case 0x13 非返回场景装载分派）·R165 `b1610eaa`（屏 11 ChatScrollBar 子件与滑块锚）·R167 MENU-SCROLLBTN-W `e26c119f`（增/减钮布点·点击 token·自动重复·滚轮键盘臂）·R169 MENU-INPUT-W `cffe6f6e`（ChatScrollBar runtime 实时输入接线 W1–W4）＋**两修复刀**＝`e9241161`（屏 3 分辨率下拉点击路由修复＝R160 产物级发现②）·`600aa752`（屏 11 聊天编辑框鼠标焦点边沿配对诊断＝R160 产物级发现①）；**装载链两笔**＝E-0338 LOADCHAIN-W `20d1a27d`（装载会话执行链真链落码）＋`a481eac1`（载图正式入口验收窗 lib 侧＋scrollbar 挡路窄修）；**FDF 对账一笔**＝`a2daa16c`（E-0187：类 0/1/2 不出 token、0x100/0x101 是字面量 token）；**字体线一笔**＝FONT-W `27964732`（E-0217⑦⑧＋E-0294③ 定谳面消费）；**音频两笔**＝`24bd6035`（七项偏好与实际播放门控）·`a4b3297a`（EVTS→AnimLookups 标签查表）；**渲染/世界线**＝SPLAT-W5b `0c7b8b20`·SPLAT-STRIP `41e1bec4`·LAYS-W `be6b8d09`·PRE2DT-W `acf2ca1d`·HPBAR-W `10a20ba0`·W3ELEG-W `1a7df2b0` 等（编译入包，公共渲染链或对局面）；其余＝菜单纯取证/纯文档（R158/R159/R166/R168 与 TRACKS 拆两级 `d19d0622` 等）＋battle/worldrender/audio 各线文档笔（R131/R137 先例同口径）。
- **产物级驱动读数（发布件 exe＋上包 base 件同机同日并跑；离屏 y=-30000 全程在屏 0 次；exit=0；确定性像素普查＋产品日志行，零视觉判读；驱动/读数脚本与捕获留 `.local/pkg-r171-20261210/`）**：
  - **首帧（第 54 轮配方）**：新包三跑逐位同（sha256 `3820409bcb0cb3c2c1478dc16f5e72acf7b28ed621a7ad733641264ddddb5629`）：全帧均 RGB **(113.2,117.9,139.3)**、bright **60,332**（面占比 50.3%）、上带三格 luma 138.1/168.7/159.0、中行首格 (153.6,153.6,176.8)；**与上包首帧逐字节相同**（md5 `a2d50249…` 两包全等＝首帧面零差值）——R161–R169 增量不在主菜单 dt=0 像素面显形；对第 73 轮在档值（113.9/119.2/141.7·bright 50.1%，RTX 3060）同量级，跨机不可直接比（本机 adapter=Intel Arc 130T Vulkan，与第 71 节同机）。
  - **主菜单（屏 2）**：按钮带 ink 7511＝7511（两包全等）、全帧差 139/118 px＝动画底噪级；五钮墨迹＋LOGO 带正常。
  - **屏 8 打字**：s8-typed "Thrall" 出字墨迹 y=101..112 n=91＝与上包逐位同（R160 在案值复现）。
  - **屏 9 小地图**：minimap 区 thr40 ink=14855/128 行＝与上包逐位同（R160 在案值复现）、区 diff=0（逐位）；列表带 ink 7788＝7788。
  - **屏 11 TeamSetup**：`LAN-TEAMSETUP-PLAYERSLOTS rows=10` 十行槽带墨迹（ink 11578/11577±1＝底噪）＋`LAN-HOST-LISTENING tcp_port=6112`；**聊天编辑框聚焦仍不可达＝两包同况**（editbox 带两包 ink 0＝0）：新包新结构化行 `CHAT-EDIT-PRESS screen=11 root=GameChatroom point=(191,336) rect=[11.25,546.875,480.625,586.875] focused=false`（600aa752 配对诊断行产物级在案）＝命中矩形域数值对面（UI 域 y 546.875..586.875 vs 屏点 y 336）登给写码窗（E-0325 域沿留）。
  - **屏 22 装载**：`LOADING-BAND host container=LoadingMeleePlayerContainer frame=14 gate=flags=0x0`＋`LOADING-INIT budget=3.0` 与上包同；**`LOADING-REQUEST-CHAIN map=Maps\DotA v6.83d.w3x flags=0x200 adv_flags=0x678 game_start=armed`＝新包真链行替换上包 `LOADING-REQUEST-PLACEHOLDER ident=1`（E-0338 LOADCHAIN-W 产物级显形）**；装载屏两帧全帧 ink 32117/24200 vs 上包 32129/24200（−12/0＝底噪级）；新↔旧差值带 y[459,494) 872 px＝带内微差未归因（量级＝像素噪）。
  - **选项页（屏 3）**：R144 面两包全同＝Gameplay tab fired(case0x0)→OK fired(case0x3)→`SCREEN-SWITCHED from=3 to=2 path=delayed-options-0x180`＋重进 REINIT 分辨率三键 `0x0=800,0x1=600,0x2=16`→`0x0=3072,0x1=1920,0x2=32`（写回值＝显示模式表首档，headless 模式表无 800×600 档所致，环境相关非缺陷）；opts 面板 ink 244974/245025（−51＝底噪）、67987/68000（−13）。
  - **屏 3 下拉展开（R160 产物级发现②修复复验）**：b3a 四点扫描＝**t1/t3/t4 三点展开成立**（列表带 open-vs-closed 11806/15958/13370 px，高于 closed-vs-base 底噪 6374/10416/6374＝真实展开内容；开态屏 3 提交 quads 109→326/331/335＝列表项件入画）；t2 亮框右端点 (489,236) 仍 `MOUSE-HIT-MISS`＝沿留；R142 确认弹窗出字读数通道随展开恢复可达（本窗未驱动，归写码/验证窗）。
- **验证口径**：打包构建即 `render fontraster win32` 特性组合编译（package-milestone 为该组合唯一编译入口）EXIT=0；全量 cargo test 未跑（多窗口令 2026-12-05）。
- **登记**：本节＋任务记录 `.zcode/plans/pkg-w13-20261210.md`＋TRACKS 台账末节索引菜单行（169→171）＋README 菜单线下一刀句改指本包（保留 R160 句嵌套沿在）；EVIDENCE 零改动。构建日志 build1/build2.log、驱动/读数脚本、.bgr/.s2/.log 捕获与 runroot 留 `.local/pkg-r171-20261210/`（上包备份 base/）；隔离树 tree 已清（`git archive 27964732` 可再生）。菜单线下一刀＝用户对本包（`8c3bf39d…`，源 `27964732`）的目测回执——重点＝屏 4 档案板列表/新增落盘与窗口键入（R161/R162）＋屏 11 聊天行串成串（R163）与 ChatScrollBar 布点/输入（R165/R167/R169）＋屏 3 分辨率下拉展开与确认弹窗出字（R160 未决②修复）＋装载真链（E-0338）；产物级沿留＝聊天编辑框聚焦（rect 数值对已登）＋下拉 t2 点 miss。
## R172（2026-12-10，MENU-ORDER-W 菜单线纯消费小刀窗——屏 11 `ChatScrollBar` 子件绘制序勘正落码＋键盘臂静态不可达定谳落码面（E-0325 增补七事实㉒–㉔ 消费，两判定全量）；零 REA job 零新 E-ID 零 War3.exe）

- **号位与基点**：台账末节实读 R170（MENU-EV13）认领 R172——任务书载 PKG-W13 认领 R171 在途未落（开窗时点台账工作树实读干净、无 R171 落痕），本窗按 R172 取号并在本行注明与 R170/R171 错开；班中 R171 先落库（`448287c5`，20:41:54，PKG-W13 出包窗）⇒ 实落时序恰成 R170→R171→R172 顺号无跳号（更正提交存证）。开窗 HEAD 实读 `086c44cb`（增补七落库），班中 `448287c5`（R171）与 `e0b0e80a`（SPLAT-STRIP-EV2，他窗，20:47:49）先落库均不触本窗文件面（本窗落库 `80fed62d` 20:54:40 时点 HEAD=`e0b0e80a`）；基准身份核对＝testdata `War3.exe` `487622df…`／`Game.dll` `e04d1716…` certutil 实跑与增补七 G0 钉逐字一致。零 REA job（查库命中即引：E-0244③④/E-0335/E-0094①/E-0315⑤/E-0083③/E-0061/E-0174 D7/e0325e/h 摘要）、零 `War3.exe` 启动/attach、零运行期探针、零视觉判读。
- **消费处置（两判定全落）**：①**绘制序勘正落码**＝`menuflow/lan/chat_area.rs` `emit_chat_scrollbar_parts` 发射序按事实㉔改「背板→拇指→inc→dec」（滑块块前移两钮前；`scrollbar_button_rects_ui` 布点序改 `[inc,dec]`＝与发射序同；`buttons` 字段/命中面注记同步）——依据＝槽9 基体 `FUN_6f099210` 自渲染族槽11/12/13（站 0x6f099446/44d/454）先于子链环（环头 0x6f09946d）＋挂链 `FUN_6f098390` 空表标记别名 `[M+4]≡[parent+0x1c]` ⇒ 渲染环自 `[+0x1c]` 最旧端起＝绘制序＝创建序〔拇指→inc→dec，D4/D5＋机械模拟 D6〕；R167「背板→dec→inc→拇指」头插序推定作废；纯序变更（纹理入表序/quad 序/列表序），布点矩形与命中几何零变化，`lan.rs` 按 kind 匹配消费序无关零改动。②**键盘臂静态不可达落码面**＝`glue/textarea.rs` `keyboard_scroll` 文档注事实㉒㉓ 定谳段（主臂 0x6f09b5f0→槽21 `0x6f0b6070` 体级＋ChatTextArea 域B|=0x80 站窗 0x6f2bcea5-b0 焦点改派旗＋无 TabFocus FDF 属性＋模态哈希/键盘捕获无静态绑定站 ⇒ 方向键/HOME/END/PgUp/PgDn 恒达 ChatEditBox 槽21 覆写 0x6f0af7b0）——**转录面保留不拆不接**（he/BN 域 textarea 或未来证据推翻时按本链接线）；`glue/textarea/scrollbar.rs` 档头④沿留①②改闭账/定谳态（③④改事实㉕ 已闭态）＋`chat_area.rs` 档头新增补七段。
- **套件**：序断言锚更新三套件——`menu_chat_scrollbar_e0325h`（t2 纹理表/quad 索引/buttons 序＋t3 滑块 px 改拇指矩形同值寻件〔序无关〕）、`menu_chat_scrollbar_ev12`（T6 布点/quad/纹理表序＋T4 横幅不可达注记）、`menu_input_scrollbar_e0325`（T2 序注记）；零新套件（消费面＝三既有套件锚改）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`menu_chat_scrollbar_e0325h` **6/6**、`menu_chat_scrollbar_ev12` **7/7**、`menu_input_scrollbar_e0325` **4/4**、同域 `menu_chat_hist_e0325` **13/13**／`menu_lan_e0325` **8/8**／`menu_chatroom_teamsetup_e0321` **6/6**／`menu_lan_subscreen_e0331` **19/19**／`menu_lan_ingame_e0325` **5/5**；lib 过滤 `menuflow::` **102/102**／`glue::textarea` **11/11**／`glue::` **218/218**（lib 测试件 /tmp 复制通道）；`cargo check -p war3 --features render,fontraster --lib --bin menu_preview` **EXIT=0**（告警全数 HEAD 既有）；触及六件 rustfmt 两轮幂等＋行尾守恒（六件 i/lf w/lf 纯 LF 守恒，零 CRLF 件触碰）；sentinel clean。e0325h t3 首跑红如实记录＝`quads.last()` 推定序残留，改序无关寻件后绿（套件输出在任务记录）。
- **账目**：台账本节（LF 追加）＋任务记录 `.zcode/plans/menu-order-w-20261210.md`；触及文件面六件＝`menuflow/lan/chat_area.rs`＋`glue/textarea/scrollbar.rs`（档头）＋`glue/textarea.rs`（keyboard_scroll 注）＋tests `menu_chat_scrollbar_e0325h.rs`／`menu_chat_scrollbar_ev12.rs`／`menu_input_scrollbar_e0325.rs`；零 `render/`（frameui 两件无主 M 留树不卷入）、零 world_runtime/tick 系（WSIM-W 在途）、零 dist/.local 出包面（PKG-W13 在途）、零 evidence/ 证据档、零 menu_resolution_*、零两份 loadchain-accept 任务记录；EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域（索引 token 与轨道行归收班窗，沿 R168/R170 先例）。沿留移交＝textarea 层行帧 vs 内嵌滚动条 z 序／模态哈希动态绑定/焦点切换时序/E-0244 未决①／改派目标身份（+0x3c 聚合域）/CSlashChatBox 虚表位三候选/FUN_6f09b960 槽位/9d88、9d94 语义/TabFocusDefault 初始激活写站（增补七沿留 1–5 全数在档）；下一刀＝重打包目测（屏 11 子件层序并观）。

## R173（2026-12-10，LOADCHAIN-EV3 装载链沿留续取证窗——E-0338 沿留移交三件零桥清账＝7d 事件准确发出站 wire 域定谳／[MM+0x370] 子对象身份／CallbackObserver 虚表区结构勘正＋独有槽体级；零 REA job 零新 E-ID 零 War3.exe 零 crates/）

- **号位与基点**：任务书载 PKG-W13=R171、MENU-ORDER-W=R172 均在途未落；台账末节实读 **R172 已有落痕**（本节上方 R172 节在档且其落库 `80fed62d`）→按实读顺延取 **R173**（号位行注明与任务书预排错开）。基准身份核对＝testdata `War3.exe` `487622df…`／`Game.dll` `e04d1716…` certutil 实跑逐字一致（探针 G0 机械钉）。零 REA job（查库命中即引＝E-0338＋EV2 摘要 S2/S3/S4、E-0271、E-0210 增补、E-0335 INPUT-EV2、E-0319 +0x610、E-0328、e0219h typed 表 0x1a/0x1b 行＋真档记录序、在库 raw e2219e〔FUN_6f3098d0 全文〕case0x1a 分支文本机械复认）、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **三件处置**：
  1. **①7d 事件准确发出站＝wire 域定谳（未决5 残面闭；E-0271 刀二 P3 口径落地面）**：泵 FUN_6f3098d0 两级分派（粗分派 remap 字节表 **0x6f30acb4**〔slot-0x17 界 0x18〕→四桶＝录像再串行化带 FUN_6f311750／[esi+0x1c6c]=2 桶 0x6f309c71 等→主跳表 **0x6f30acd0 按 slot-1 索引** 0x6f309ca1-d）→case0x1a 臂 **0x6f30a399**（门 `cmp [esi+0x2274],0`＋构参序 {0, turn [esi+0x1c68], 门值, 0, 0, 名串 **0x6f987528**"CNetEventGameClose", 栈 CDataStore [ebp-0x1f4]}＋`mov edx,edi`（slot→事件+0x10）＋`imul eax,edi,0x304; add ecx,eax`＝**ECX=玩家记录**）→**CNetEventGameClose ctor FUN_6f2f6e70 体级（213B/71 条）**＝栈事件 {vt **0x6f9869a4** RTTI `.?AVCNetEventGameClose@@`, +4=0, **+8=0x4009007d**, +0xc=0, **+0x10=EDX=slot**, **+0x14=读器出参＝kind 域**}——读器 call **0x6f83e280**@0x6f2f6ec7（e0219h typed 表 0x1a 行 `[dword]` 同体）出参 [ebp-0x10]=事件+0x14＝**E-0271 事实①「kind 来源=投递载荷」字节级直证**；流探针 [eax+0x18]==0→FUN_6f310e40 ParseError；cb1/cb2 门（GameClose=0/0）；日志 fmt **0x6f987f9c**"War3Net: (INFO): turn %u: %s\n"→FUN_6f0520f0；**fire＝0x6f2f6f1f call FUN_6f30ada0（ecx=玩家记录，双接口 E-0109 形）**；E8 全库唯一 caller=0x6f30a3d5。GameStart ctor FUN_6f2f7a40 同族逐站对合（vt 0x6f9869b0 RTTI .?AVCNetEventGameStart@@、键 7e@0x6f2f7a70、读器 0x6f83e410、唯一 caller 0x6f30a41e）。wire 序列化面＝`[1a][dword]`（装链 6f2fdb10）；真档记录序首组 [0x10][0x19][**0x1a**][0x1b][0x1c]=GameClose 恒前于 GameStart（大厅收场→装载屏语义自洽）；0x6f2ef 带两站归属**注销面**（FUN_6f2ef940＝11 键 FUN_6f30fa20 批量扫除含 7d@0x6f2ef9de／FUN_6f2efa10＝7d 注销 slot=[esi+0x168]）。
  2. **②[MM+0x370]＝定谳（未决3 闭）**：＝**嵌入式装载请求记录基址**（FUN_6f2d8880 载荷布局逐域对合：case0x14 臂体 FUN_6f2cbb40 以 edi=&MM+0x370 直读 [edi+0x8] byte／[edi+0xc] flags（==0x200＝存档局位支）／[edi+0x14] 名 0x104／[edi+0x118]/[edi+0x128]/[edi+0x12c]）；**记录 +0 域＝属主屏回指针＝MM 本身**（FUN_6f2d8880 `mov [esi],eax`＝[ebp+8]=param_1@0x6f2d88f3；MM case6 臂 FUN_6f2d8610 `push ecx; add ecx,0x370; call`@0x6f2d8643-4a＝填装现场直证；MM ctor 零 0x370 触碰＋MM 带 disp32/SIMD 0x370 写站负扫描全零＝静态闭）；**vt[3]＝CMainMenu slot3=0x6f2d2410**（vt **0x6f983c90** RTTI `.?AVCMainMenu@@`；slots={shim 6f031fb0, dtor 6f2ae300, reg 6f056af0, slot3 6f2d2410, 别名 thunk 6f0991f0, guard 6f056300}＝屏对象即派发宿主）⇒注册 target=MM→fire→MM slot3 跳表 0x6f2d27a4 case0x16 臂＝**EV2② 到达链 target 侧终局闭合**；跳表映射 [0x14]→0x6f2d26e1／[0x15]→0x6f2d26f7／[0x16]→0x6f2d270d；case0x14 体双注册 **{键 0x40090073, 送达码 0x15, target=[MM+0x370], slot 0/1}**@0x6f2cbc65/78＝case0x15 臂到达源（链级自洽 case0x14→0x15→7d/0x16→泵 case0x1a）；arm 体级补全（FUN_6f2d3c80 全转录：0x40090073 slot{0,1} 旧注扫除＋kind {0/5→弹窗串，1→武装}＋**FUN_6f30f960**（33B）＝[N+0x610] latch 比对→FUN_6f840e80 provider（单例 0xe）通知尾 0x6f852150）；写方带三体勘正＝**同偏移跨屏复用、各存自己 by-name 子帧柄**（FUN_6f2b8198=Tournament 四柄 "UpcomingTournament*"/FUN_6f2b8840=Clan "ClanManagementCancelButton"/FUN_6f2bcc1d=OK/Cancel 弹层，查柄原语 FUN_6f09ef40/FUN_6f2c36c0）——与 MM 的「请求记录＋属主回指针」不同域；FUN_6f2d1a40＝焦点回退（[esi+0x370]=MM→FUN_6f09cca0，E-0325 增补七对合）。
  3. **③CallbackObserver＝主虚表恰 6 槽勘正＋独有槽体级（闭）**：.rdata 0x6f986fe0..0x6f987044 原文钉——**EV2 S3.8 flat dump「槽6..9」勘正＝邻接三虚表结构**（0x6f986ff4 CallbackObserver COL 0x6fa8539c 主表 slots[0..5]={6f031fb0,6f306d70,6f056af0,**6f30fee0**,6f0562e0,6f056300}；0x6f98700c COL=**CNetObserver**（vt 0x6f987010）；0x6f987014 COL=**TSHashTable<CPlayer>**（vt 0x6f987018），RTTI 逐 COL 钉死）；槽3=FUN_6f30fee0（20B 全体逐字节钉 `558bec8bc18b4d088b50188b4014ffd05dc20400`＝fn(ecx=event, edx=[this+0x18])，E-0335 thunk 语义 byte 复验）；flat「槽7」=FUN_6f306ba0（43B）＝**CNetObserver deleting-dtor**（FUN_6f303ea0 本体 251B＋FUN_6f1205ce(this,"delete"@0x6f950b70,-1,0)）；flat「槽9」=FUN_6f30ca60（32B）＝**TSHashTable dtor**（FUN_6f302e10 本体 111B＋FUN_6f1205ce(ptr,CPlayer TD 名 ".?AUCPlayer@CNetData@@",-2,0)＝Storm 型化释放）；三体 E8 直调全零＝纯虚表派发。
- **入档件**：`evidence/parsers/probe_e0338ev3_loadchain_ev3.py`（零桥 capstone，脚手架同 EV2＝probe_e0250e_cells.Img）→`evidence/summaries/e0338ev3-loadchain-ev3.txt`（**124 PASS/0 FAIL**，807 行，sha256 `f8cb6cdebafbf60506bd95918a96af94dc5827f70d382dbd02a90c79267e5eda`，--write/--check 双跑逐字节一致）；详情档 `docs/evidence/e0338.md` 增补节（①–③＋未决项更新）。
- **沿留移交**：FUN_6f852150（provider 通知尾体）／FUN_6f09f000（查柄内层）／7d 族其余送达码臂（0x6f2d39xx-4exx）逐体＝低优；FUN_6f3098d0 A-F 段余臂粒度＝E-0210 六段表既有面；A/B 表 fire 触发语境（泵域既有）；TLS 动态身份＝运行期面只登记不变；未决 1/4/6/7/8 原样（EV2 延续）。
- **验证**：定向＝探针自检双跑同哈希（124/124）；`evidence_index_format` 登记后实跑（见任务记录）；全量未跑（多窗口令 2026-12-05）。
- **账目**：e0338.md 增补节（LF 追加）＋tr-glue.md 待取证⑧/前沿行两处（CRLF 行内替换）＋台账本节（LF 追加）＋任务记录 `.zcode/plans/loadchain-ev3-20261210.md`；EVIDENCE.md/TRACKS.md 不在本窗文件域（索引 token 归收班窗，R168/R170 先例）；零 `crates/` 触碰、零 dist/.local 出包面、零 e0325/e0231/e0221 系、零 menu_resolution_*、零两份 loadchain-accept 任务记录。

## R174（2026-12-10，CHATFOCUS-W 菜单线纯消费写码窗——屏 11 `ChatEditBox` 点击聚焦不可达修复（E-0244④ 槽14 基座门焦点舞步＋E-0325 增补七事实㉓ 焦点域路径消费）；零 REA job 零新 E-ID 零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **号位与基点**：开窗时台账末节实读 R172，任务书载 LOADCHAIN-EV3 认领 R173 在途未落，取 R174 注明错开；班中 R173（07a12449）先落库（本窗落库前末节实读 R173），实顺 R173→R174 无跳号。开窗 HEAD `80fed62d`，班中 `d0e0548f`（R172 号位勘正）、`07a12449`（R173）、`5aa0391a`（SPLAT-STRIP-W2）先落均不触本窗文件面。
- **对账读证**：600aa752 诊断面（`.zcode/plans/menu-chat-focus-e0325-w.md`）＝框内外四点配对（框内 (245,566) 获焦/框外 (191,336) 失焦）＋按下聚焦/抬起 caret 配对已落；PKG-W13 R171 读数＝CHAT-EDIT-PRESS point=(191,336) rect=[11.25,546.875,480.625,586.875] focused=false 两包同况＋editbox 带 ink 0＝「聚焦仍不可达」。增补七证据面＝焦点移交 FUN_6f09cca0 唯一写站（锁门→旧焦点槽44→候选槽43 试接→过门写 9d98；清焦站仅 arg1==0／arg3==候选两支）＋槽43 试接 0x6f0beed0（域A bit0∧域B bit7 双谓词；改派路 FUN_6f099d50/9cb0 +0x3c 走查自拒 ret 0）＋★ChatTextArea 域B|=0x80（slot55 站 0x6f2bcea5-b0）＋编辑框族槽3 激活臂 FUN_6f0af340（0x40090069→自取焦点＋弹层显隐）＋槽14 覆写 0x6f0afa70（基调用接受→FUN_6f0b0260(1)）＝E-0244④ 槽14 基座门「置域A(4)＋焦点舞步」。
- **断点定位**：`handle_mouse_press_ex_xy` 对框外一切按下无条件 `set_focused(hit)`＝命中即设焦/不命中即清焦——与舞步证据相抵：文本区按下＝槽43 试接走改派路自拒（不清焦），inc/dec（ctor push 0x80 站族）同改派，屏根/背景（CSimpleFrame 槽14 0x6f0b9b50 无舞步／CScreenFrame thunk 族尾跳 fire，E-0244）不变焦点。产品入屏初始焦已有（Default/enter_hosted/enter_joined `set_focused(true)`＝TabFocusDefault 承载）——R171 症状根因＝文本区点击清掉初始焦。
- **修复范围（窄）**：lan.rs 焦点写站改舞步形＝`if hit { set_focused(true) }`（接受支同时承载槽14 覆写弹层显隐＝`set_focused(true)` 含 caret_visible＋blink 相位重启），非命中分支零焦点写；消费返回值/按下登记/释放配对（槽15 caret_click）/滚动条相位零改动（守 R169 T3 `!handled` 断言）；mouse.rs feed_button 光标面对齐注记同步勘正；consume_chat_editbox_release 注记补激活链锚（释放→点击门捕获→槽59→0x40090069→槽3 FUN_6f0af340）。e2e_t5（600aa752 所立）旧模型断言按证据改写＝文本区点击后 focused 保持＋键入入框＋Backspace 清基线（原 `assert !focused`／键入被拒＝残留模型作废）。
- **套件**：新 lib 测试模 `menuflow/mouse/chat_focus_tests.rs`（menu_chat_focus_e0325 面）——T0 证据身份钉（e0325i 摘要 11,981 B/140 PASS＋K5d/K6a/K10f/K14d 四锚＋e0244.md 舞步段＋e0325.md 事实㉓/改派路/屏11 判定＋ev-p1-mousehit 槽14 锚）＋T1 文本区改派不清焦键入照常＋T2 框内接受/释放捕获配对（位置不回测）＋T3 inc/dec 按下不清焦（溢出态真状态机路）＋T4 无登记释放惰性＋T5 第二按下 capture 单占用移交。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：chat_focus_tests 6/6（首跑即绿）＋lib 过滤 menuflow:: 108/108（R172 读 102＋本窗 6）、glue::textarea 11/11（lib 测试件 /tmp 复制通道）＋同域八套件 menu_chat_hist_e0325 13/13、menu_lan_e0325 8/8、menu_input_scrollbar_e0325 4/4、menu_chat_scrollbar_e0325h 6/6、menu_chat_scrollbar_ev12 7/7、menu_lan_subscreen_e0331 19/19、menu_chatroom_teamsetup_e0321 6/6、menu_lan_ingame_e0325 5/5（.local/run_test_temp.sh）＋cargo check -p war3 --features render,fontraster --lib --bin menu_preview EXIT=0（告警全 HEAD 既有）＋触及三件 rustfmt 幂等＋行尾守恒（lan.rs/mouse.rs 纯 CRLF 守恒〔rustfmt 翻 LF 已按配方复原〕、新测试模纯 LF 与邻模同形）＋基准身份 War3.exe 487622df…/Game.dll e04d1716… certutil 实跑一致。
- **账目**：台账本节（LF 追加）＋任务记录 `.zcode/plans/menu-chatfocus-w-20261210.md`；触及文件面五件（src 两＋新测试模＋台账＋任务记录）；零 render/（frameui/editbox.rs 他窗在途不卷入）、零 world_runtime/ai 系（他窗在途）、零 evidence/ 证据档、零 dist/.local 出包面、零 docs/evidence（e0294/e0334 他窗在途 M 不触）、零 menu_resolution_*、零两份 loadchain-accept 任务记录；EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域（索引 token 与轨道行归收班窗，沿 R168/R170/R172 先例）。
- **沿留移交**：改派目标身份（FUN_6f099d50/9cb0 的 +0x3c FRAMENODE 聚合域走查查得帧＝增补七沿留1，本窗只锁「不清焦」侧）／TeamSetup 真控件族按下焦点舞步归属（`set_focused(false)` 粗模型沿留）／屏 3/4 空白处点击焦点面（各自窗）／编辑框插字符定位精确映射（600aa752 沿留维持）／TabFocusDefault 初始激活写站逐屏核（增补七沿留3）。
## R175（2026-12-10，MENU-EV14 菜单线纯取证窗——E-0325 增补八：增补七沿留①②③④可静态面清账；零 REA job 零新 E-ID 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates/）

- **目标**：①改派查找对 `FUN_6f099d50/6f099cb0` 体级定谳（沿留1「查得帧怎么来」）；②CSlashChatBox 虚表位三候选定谳（沿留2）；③9d88/9d94 全局兜底 12/8 站逐站定性（沿留4）；④TabFocusDefault 初始激活写站逐屏核（沿留3）。
- **基线**：开工 HEAD `61da56c1`（台账末节实读 R174，班中无他窗先落本台账，实顺取 R175）；`War3.exe` `487622df…5e0f2`／`Game.dll` `e04d1716…0c3a` certutil 实跑核符。
- **定谳面（探针 `evidence/parsers/probe_e0325j_refocus_defocus_ev.py` 638 行 sha256 `f3bb378b…5a0d8d` → `evidence/summaries/e0325j-refocus-defocus-ev.txt` 105 PASS/0 FAIL/0 SKIP，18,490 B sha256 `27e8969c…5bc91`，--write/--check 双跑逐字节同）**：
  ①查找对＝全局焦点环容器侧表走查（门 `[0x6fb66344]` atexit 标记→`S2=desc[+4]`→slot=`[S2+8]+&帧+0x3c` 直址算术；主体=节点帧 `[X+8]`、谓词 `(+0xb0)&3==0` 首中即返、`cmp esi` 回起点终止；fallback 环首走查 `FUN_6f099a70` 与命中测试 `FUN_6f0996e0` 同谓词）；**勘正候选＝沿留1 原「+0x3c＝FUN_6f0bd520 FRAMENODE 锚点聚合域」读法不获支持**（查找对体内零 bd520/FRAMENODE 引用；容器 RTTI＝TSHashTable<USHORTCUTREGNODE>，atexit 生命周期 `0x6f002bd0`/`0x6f943aa0`）；
  ②**CSlashChatBox 虚表＝0x6f977278**（RTTI `.?AVCSlashChatBox@@`；三候选销案：0x6f97e1f4/0x6f98fb7c＝CBattleNetChatEditBox/CChatEditBox）；
  ③9d88=活动控件（setter `FUN_6f09c9f0` vt+0x74/0x70 通知对＋wrapper＋getter 三件＋拆除体清＋泵体读×3）、9d94=第二活动域（setter `FUN_6f09cee0` vt+0xa0/尾跳 0x9c＋wrapper）；拆除体 `FUN_6f098f50`＝CFrame 拆除体（连同 9d8c/9d90/9d98 清除族＋+0xb0 bit10 键盘焦点上下文拆除对）；20 站全归类；
  ④**翻面定谳**＝frame-apply 主体 `FUN_6f092a90`（callers 恰 7）四 token 全链：**TabFocusPush(def+0xb4)→FUN_6f0998e0 装键盘焦点上下文；TabFocusDefault(def+0xa0)→FUN_6f09cd80 焦点环环首搬移；TabFocusCurrent(def+0xa4)→FUN_6f09cca0(帧,1,0,0)＝实例化即焦点→写站 0x6f09cce7＝真初始激活写站**；语料普查＝TabFocusDefault 34 处/24 档（全部走环首搬移）、TabFocusCurrent 0 处（直取焦点通道语料恒闭）、TabFocusNext 145 处、TabFocusPush 16 处；apply[10] EDITBOX 尾段 def+0x1e8/0x1ec 门恒闭维持（置非零 imm 写站全枚举 13 站、def 域零站；`FUN_6f084f50`＝帧字段施加体对象域相异字节钉）；E-0315 屏 4「初始焦点非 FDF 通道」措辞勘正候选（通道存在、屏 4 语料未触发）。
  勘正候选另两条＝E-0061「a5a0 双态遍历（激活/收回）」实为拆链/释放（vt[0]=USHORTCUTREGNODE dtor）；e0325i K15a「c700 TABFOCUSNODE 插入」归属勘正（c700＝模态键码哈希登记头，TSHashTable 插入站属 `FUN_6f09c760`）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：探针自检 105/105 双跑同哈希（首跑 73/92→逐项字节核对修正：ops 断言地址偏移×10、disp32 扫描器「结束于 disp+4」漏长写形、imm/寄存器写形分类、语料唯一名 88/Default 24 档——**初版「def+0xa0 死旗」读法被扫描器修正流程推翻后翻面**，中途修正如实记录）；行尾守恒（e0325.md 纯 LF +46 行纯增量、台账纯 LF 追加、探针/摘要/任务记录纯 LF）；`evidence_index_format` 见验证注（索引零改动仍实跑守门）；共享索引 `EVIDENCE.md`／`TRACKS.md` 不在本窗文件域＝增补 token 与轨道行归收班窗（R168/R170/R174 先例）。
- **账目**：`docs/evidence/e0325.md` 增补八（事实㉖–㉙＋勘正候选四条＋沿留五条）；台账本节（LF 追加）；任务记录 `.zcode/plans/menu-ev14-20261210.md`。触及文件面四件＋evidence/ 两件（parsers＋summaries），零 render/、零 world_runtime/、零 menuflow/、零 dist/.local 出包面、零 menu_resolution_*、零两份 loadchain-accept 任务记录、他窗在途件（ai 系/editbox 系/e0279 系/e0323/e0313/e0294/e0334 系）零触碰零卷入。
- **沿留移交**：环基值运行期实值与槽表展布（机制面已转录，运行期形态只登记不领）；`FUN_6f084f50` token 身份与帧型码 0x160/0x161 对 E-0016 型表归属；TabFocusNext 名串 def 域存储 disp 与运行期消费；9d94 类域归属与屏切换写序（运行期域）；增补七沿留4/5 运行期域原样。消费移交＝焦点改派路消费窗按「环侧表走查＋(+0xb0&3) 谓词」接线（替换聚合域读法）；TabFocus 通道消费窗按「Default=环序置顶／Current=实例化即焦点（写站 0x6f09cce7）」接线。

## 第 176 轮（2026-12-10，PKG-W 出包窗第十四班——自开窗 HEAD `932e4ead` 重出 menu_preview 预览包并发布主仓 dist：R172 MENU-ORDER-W 绘制序勘正＋R174 CHATFOCUS-W 屏 11 ChatEditBox 点击聚焦修复（用户可感知缺陷）＋SPLAT-STRIP-W2/WSIM-W 随包；产物级驱动读数新旧包同机并跑复验＋屏 11 聚焦面专项；零码、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **取号与开工核**：台账末节开窗实读 R174（e70b9410 已落），任务书载 MENU-EV14 认领 R175 在途——本窗按 R176 取号并注错开；**班中 R175（`cc6680ca`，MENU-EV14）先落库（本窗落库前末节重读实见）⇒ 实顺 R174→R175→R176 无跳号**。开窗 HEAD `932e4ead`；班中 SPLAT-STRIP-W3 `144e4bae`／FONT-W2 `ed186d8e`（均含 crates/ 面）与 R175 先落——**包源维持开窗 HEAD `932e4ead`**（R160/R171 先例），差面归下一出包窗卷入；`sentinel --fix` clean；基准身份 testdata `War3.exe` `487622df…5e0f2`／`Game.dll` `e04d1716…0c3a` certutil 实跑逐字一致；runroot 复用 R171 班 `.local/pkg-r171-20261210/runroot/`（复制型语料，Game.dll/War3.exe 哈希同值复核）；开工内存巡检 avail_phys 12.45GB（护栏线上）。主目录在途件（crates/ ai·editbox·frameui·lightning_strip·splatkeys·camstate·menuflow 系 M、loadchain-accept/menu-lobby-textx 等新件）照常不入包——git archive 只取钉定提交内容，零卷入。
- **包（三件套）**：`dist/menu-preview/menu_preview.exe` sha256 `bd6a9f20f731278ace0963ddbf63c86866135180ad90e613a720925cccb9f9ac`，**10,813,952 B**，manifest `source-commit=932e4eada6d06f6d749530f9b9d63c3c6dd12ee3`（＝归档提交逐字相等），features `render, fontraster, win32`，build-profile release。隔离树出包（R160/R171 同法）：`git archive 932e4ead`＋钉定 gitdir（`.gitpinned`：静态 HEAD＋config＋alternates→主仓 objects；**配方补全＝空 `refs/heads/` 目录为骨架必需，缺则 git 拒识仓库（`fatal: not a git repository`，本班实证，R137 配方勘误补记）**）＋独立 `CARGO_TARGET_DIR`（复用 `.local/pkg-r137-20261209/pkg-target` 温缓存，R140/R143/R160/R171 先例）＋`CARGO_NET_OFFLINE`；树内 rev-parse 恒返钉定提交；零 testdata Junction（R131 先例）。`war3rs.ps1 package-milestone` 双跑＝首跑 EXIT=0（1m30s 温构建——war3 crate 重编、依赖零重编，27 warning 零错〔R171 班 26→27＝班间新刀面增量，零错〕）`REPRO first-run`→二跑 EXIT=0 cargo 空转 0.19s `REPRO previous=current result=match`——**同文件比对口径照实写**（release 链接无 /Brepro）。三方哈希一致（pkg-target release／发布主仓 dist／manifest 自报全等）；上包（`8c3bf39d…`，10,813,952 B，源 `27964732`）备份 `.local/pkg-w14-20261210/base/`；发布事务＝暂存哈希核→备份→`os.replace` 原子上位→回读核一致；dist 黑名单零违反（仅 exe+manifest）。
- **相对第十三班包的新增面（源 `27964732`→`932e4ead`，15 笔，本窗零码零改）**：**菜单码两刀**＝R172 MENU-ORDER-W `80fed62d`（屏 11 ChatScrollBar 子件绘制序勘正落码「背板→拇指→inc→dec」＋键盘臂静态不可达定谳落码面）·**R174 CHATFOCUS-W `e70b9410`（屏 11 ChatEditBox 点击聚焦不可达修复——本班重点复验对象）**；渲染一刀＝SPLAT-STRIP-W2 `5aa0391a`（条带提交侧门序/z 写回/数学原语消费）；对局一刀＝WSIM-W `8610e139`（世界模拟订阅面消费）；其余 11 笔＝菜单纯取证/文档（R171 自身 `448287c5`、号位勘正 `d0e0548f`）＋纯取证窗笔（E-0221 STORM-EV `196f5cff`／E-0313 EV2·EV3 `e0b0e80a`·`1e0350da`／E-0323 CAM-EV `61da56c1`／E-0325 增补七 `086c44cb`／E-0279 AUDIO-EV5 `4616d9a0`＋微勘正 `932e4ead`／E-0294 FONT-EV2 `cff6a036`／E-0338 EV3 `07a12449`）——入包源零行为差面。
- **产物级驱动读数（发布件 exe＋上包 base 件同机同日并跑；离屏 y=-30000 全程在屏 0 次〔dump 首跑 1 次 re-move 即离〕；exit=0；确定性像素普查＋产品日志行，零视觉判读；驱动/读数脚本与捕获留 `.local/pkg-w14-20261210/`）**：
  - **首帧（第 54 轮配方）**：新包三跑 md5 `a2d502491664b17449300b50da80df8b` 逐位同，**且与 R171 班在档捕获 `f171-1.s2` 逐字节相同**：全帧均 RGB **(113.2,117.9,139.3)**、bright **60,332**（50.3%）、上带三格 luma 138.1/168.7/159.0、中行首格 (153.6,153.6,176.8)；上包本班重跑三跑同值，readout54 两 组内两两差 0.00%＝**首帧面零差值**（R172/R174 增量不在主菜单 dt=0 像素面显形；本机 Arc 130T Vulkan，跨机不可直比）。
  - **主菜单（屏 2）**：按钮带 ink 7511＝7511（两包全等）、带内差 10px、全帧差 147/116 px＝动画底噪级。
  - **屏 8 打字**：s8-typed "Thrall" 出字墨迹 y=101..112 n=91 两包逐位同（R160 在案值复现）；name-field ink 158=158／251 vs 250（±1 底噪）。
  - **屏 9 小地图**：minimap 区 thr40 ink=14855/128 行两包逐位同（R160 在案值复现）、区 diff=0 逐位（thr96 9810=9810）；列表带 ink 7788=7788；全帧差 51,574/49,543 px＝背景动画相位漂移（区带均值差 ≤0.4，噪声级注记）。
  - **屏 11 TeamSetup**：`LAN-TEAMSETUP-PLAYERSLOTS rows=10` 十行槽带（ink 11576＝11576）＋`LAN-HOST-LISTENING tcp_port=6112` 两包同。
  - **屏 11 聚焦专项（R174 修复产物级显形——本班重点，判据全过）**：①结构化行＝`CHAT-EDIT-PRESS … point=(191,336) rect=[11.25,546.875,480.625,586.875] focused=true`（新包）vs `focused=false`（上包同点同刻）；第二按 (689,494) 同型 true/false——R171 班「聚焦仍不可达」读数在新包翻转为可达。②键入路由＝新包 `UNROUTED-KEY` **0 条**（键全达编辑框）vs 上包 **8 条**（KeyH KeyE KeyL KeyO KeyR Digit1 Digit6 Digit0）。③Enter 发送＝新包 `CHATROOM-CHAT-SENT sender=Thrall line=|CFFFED312Thrall:|R hello r160 (E-0323 C5 FUN_6f2dc3e0)` 1 条 vs 上包 0 条。④编辑框可视带键入 ink（同刻配对差机械重锚）＝新包 **117 px**（thr96，y[560,572) x[21,97]＝键入文本字幅＋光标）vs 上包同带 **0**。⑤**读数带注记**＝R104-era readout 带（S11_EDITBOX y[326,352)）对现布局已陈旧——编辑框可视带本班以同刻配对差重锚＝y[556,576)；R171 班「editbox 带 ink 0＝0」在该陈旧带上测得，其缺陷定性（UNROUTED-KEY＋focused=false）独立于带位、维持成立；屏 11 读数带迁移归布局窗复核（登记面）。⑥Enter 后帧差带 y[444,470) 763 px（delta>8 同刻对拍；发送后帧面变化带，内容归布局窗）。
  - **屏 22 装载**：`LOADING-REQUEST-CHAIN map=Maps\DotA v6.83d.w3x flags=0x200 adv_flags=0x678 game_start=armed`＋`LOADING-BAND … gate=flags=0x0`＋`LOADING-INIT budget=3.0` 两包全同；装载两帧全帧 ink 32066 vs 32076（−10）、loading-2 首段 24171 vs 24144（±27）＝底噪级；loading-1 差值带 y[448,494) 1205 px（R171 班 y[459,494) 872 px 同区段——带内微差未归因维持，像素噪量级）。
  - **选项页（屏 3）**：R144 面两包全同＝Gameplay tab fired(case0x0)→OK fired(case0x3)→`SCREEN-SWITCHED from=3 to=2 path=delayed-options-0x180`＋重进 REINIT 三键 `0x0=800,0x1=600,0x2=16`→`0x0=3072,0x1=1920,0x2=32`（写回值＝显示模式表首档，headless 模式表无 800×600 档所致，环境相关非缺陷）；opts 面板 ink 244977/244970（−7）、67982/67998（−16）＝底噪。
  - **屏 3 下拉展开（R160 发现②修复维持复验）**：b3a 判据两包同＝t1/t3/t4 展开（新 10746/13119/12251 vs 底噪 2811/6148/2894；旧 10721/13136/12206 vs 2823/6173/2904）、t2 不展开（1727<3725／1685<3737）。**区域注记**＝本班区域 x[160,500) y[230,420) delta>8（R13 班内联区域未存档，px 值不可直比；判据同法「open-vs-closed＞closed-vs-base」；判据脚本对 R171 在档 r171c 捕获复现 R171 结论后定稿）。
  - **宽屏（客户区 2541×1311）**：两包同刻配对差＝main 123,435／s8-idle 34,317／s9-map 140,058／s11-empty 3,778／idle2 4,321／idle3 10,637 px，全 tag 均值差 ≤0.1（s9 ±0.9）＝动画相位漂移噪声级，零布局回归差面；ws 日志聚焦/键入行零条（ws 日程无编辑框驱动步，原定如此）。
- **配方勘误在档（跨班复用）**：①R171 班遗留 drive_ws.py 的 `--windowed`／`--frames 0` 对发布件均非法（`ARG-ERROR: unknown argument` exit=2 usage——发布件参数面＝--frames/--ms/--datadir/--registry/--headless/--audio-backend/--prefs-store/--dump-frame/--time-offset；R171 班 ws2541/gc2541 捕获系他窗对在途 exe 所跑非发布件）；本班 ws 配方＝默认窗＋SetWindowPos resize 客户区（cmd 同场景 A）。②dump_first/drive_b/b3a/ws 均 import drive_a（模块体含整段场景 A）＝每跑先产一套场景 A 捕获再入本段（R13「import 副作用碎片」同现象；fw14-N/fo171-N 前缀自带 30s 预算场景 A 捕获至 s11-history）。③`.gitpinned` 须含空 `refs/heads/` 目录（本班实证补配方）。④MSYS `/d/...` 形参入 python 须写 `D:/...`（readout54 首跑 FileNotFoundError 实证，记忆条目复现）。
- **验证口径**：打包构建即 `render fontraster win32` 特性组合编译（package-milestone 为该组合唯一编译入口）EXIT=0 双跑 REPRO match；全量 cargo test 未跑（多窗口令 2026-12-05）。
- **登记**：本节＋任务记录 `.zcode/plans/pkg-w14-20261210.md`；TRACKS 台账末节索引菜单行与 README 下一刀句不在本窗文件域（索引 token 归收班窗，R168/R170/R172 先例）。构建日志 build1/build2.log、chain.log、驱动/读数脚本（drive_*.py/readout_*.py/ro_b3a.py/diff_w14.py/dump_first.py/publish_w14.py）、readout 汇总（ro54_w14.txt/ro_a_*.txt/ro_b_*.txt/diff_a.txt/diff_b.txt）、.bgr/.s2/.log 捕获、上包备份 base/ 留 `.local/pkg-w14-20261210/`（runroot 复用 R171 班目录未复制新份）；隔离树 tree 已清（305MB，`git archive 932e4ead`＋本班 .gitpinned 配方可再生）。菜单线下一刀＝用户对本包（`bd6a9f20…`，源 `932e4ead`）的目测回执——重点＝屏 11 聚焦修复手感（点击文本区后键入与回车发送）＋ChatScrollBar 绘制序观感＋屏 3 下拉展开与确认弹窗＋装载真链；产物级沿留＝屏 11 读数带重锚（y[556,576)）迁移归布局窗＋Enter 后帧差带 y[444,470) 内容归属＋装载差值带 y[448,494) 未归因维持。

## R177（2026-12-10，MENU-FOCUS2-W 菜单线纯消费写码窗——屏 3/屏 4 按下焦点舞步推广消费（E-0244④ 槽14 基座门＋E-0325 增补六事实㉓ 域B bit7 置位站普查＋增补八① 改派走查 消费；R174 沿留「屏 3/4 空白处点击焦点面／TeamSetup 真控件族」清账）；零 REA job 零新 E-ID 零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **号位与基点**：台账末节实读 R175（MENU-EV14），任务书载 R175/R176（PKG-W14）在途未落，本窗取 R177 并注明错开（实读有变按实读顺延）。基准身份核对＝testdata `War3.exe` `487622df…5e0f2`／`Game.dll` `e04d1716…0c3a` certutil 实跑一致。零 REA job（查库命中即引：E-0244③④/E-0325 增补六事实㉓/增补八①④/E-0169③④/E-0315/e0325i 摘要/600aa752 诊断/台账 R174-R175）、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **对账判定（逐屏证据适用域）**：舞步判定＝**屏类无关静态链**——E-0325 增补六事实㉓ 域缺省定谳（CControl 基 ctor `FUN_6f0bddc0`：域A bit0 全控件缺省 1〔站 `0x6f0bde98`〕＋域B 清 0）＋**域B bit7 置位站普查恰三类＝CSlider ctor 拇指+滑条／CScrollBar ctor inc+dec／屏 11 ChatTextArea（slot55 实例级）**＝普查三类外全部控件（按钮/复选/下拉/编辑框/列表项/TeamSetup 族）槽43 试接接受；屏根/空白处＝E-0244④（CSimpleFrame 槽14 rect 自测无子命中无舞步／CScreenFrame thunk 族尾跳 fire）＝零焦点写。屏 3/4/TeamSetup 控件族无 bit7 站（FDF 档语料＋ctor 普查逐屏核）；屏 3 下拉展开态菜单项点击焦点面**证据不足不接线**（CMenu 槽3 链 FUN_6f09c6f0 焦点效应未取证，移交）。
- **消费处置（两屏改舞步形＋两支注记升级）**：①屏 3 `options_widgets.rs handle_mouse_press_impl` 非命中支撤销 `blur_editbox()`＝零焦点写；Slider/CheckBox/Popup 三命中支 blur 站注记升级（Slider ctor bit7→改派路查得帧移交＝编辑框失焦方向一致；复选/下拉 ctor 无 bit7→试接接受→焦点移交）；②屏 4 `sp_profile.rs handle_press_at` 未命中支撤销 `set_focused(false)`＝零焦点写（doc 改写）；③`mouse.rs consume_click` cur==3 支尾新增注册控件命中→`blur_editbox_for_control_click`（新 pub(super) 接口）＋cur==4 新支 `sp_profile.edit.set_focused(false)`——**相位近似注记**＝槽14 按下舞步以 click 配对承载（单响等价；press 坐标命中判定＝drag-out 按下即移交对合；空白处 HIT-MISS 提前返回零焦点写不在本支）；④TeamSetup 真控件命中支（`lan.rs` L1094 系）`set_focused(false)` **定谳对合**＝行为零改动＋注记升级（R174 沿留清账）；⑤mouse.rs 头注/屏 4 臂注释勘正（R169「屏 3/4 归各自窗」句随消费作废）。
- **套件**：新 lib 测试模 `menuflow/mouse/focus2_tests.rs`（menu_focus2_e0325 面）5 测——T0 证据身份钉（e0325i 11,981 B/140 PASS＋K9a/K9b/K6a＋e0325.md 域A ctor 缺省/bit7 置位站恰三类/谓词极性＋e0244.md 舞步段/屏根链＋e0169.md 域B bit7 阻断门）＋T1 屏 3 空白处零焦点写（获焦→空白→保持→键入照常＝同构屏键入验证面）＋T2 屏 3 CancelButton 命中（consume_click 支）→失焦＋T3（fontraster 门）屏 4 空白处零焦点写＋键入＋T4（fontraster 门）屏 4 AddProfileButton 命中→失焦；既有断言按证据改写两处＝`sp_profile` 内部测试改名 `press_focuses_inside_and_keeps_outside`、window.rs 屏 4 键入链 T5b「框外失焦」→「零焦点写＝焦点保持⇒键入照常」＋T6 期望值同步。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：focus2_tests **5/5**（/tmp 复制通道，fontraster 档）＋lib `menuflow::mouse::` **17/17**／`menuflow::` **113/113**（R174 读 108＋本窗 5）／`glue::textarea` **11/11**＋外部十套件 **81/81**（e0315 6/6、teamsetup_e0321 6/6、subscreen_e0331 19/19、lmcreate 7/7、chat_hist 13/13、lan 8/8、lan_ingame 5/5、input_scrollbar 4/4、scrollbar_e0325h 6/6、scrollbar_ev12 7/7）＋`cargo check -p war3 --features render,fontraster --lib --bin menu_preview` EXIT=0（27 告警全 HEAD 既有）＋触及六件 rustfmt 幂等＋行尾守恒（CRLF 四件纯 CRLF 守恒〔rustfmt 翻 LF 两件已按配方复原〕、LF 两件纯 LF）。班中修正实录＝focus2 首跑 2/5 三红（布局矩形须带控件叠层／blank_point 须排除屏根全屏矩形〔屏根恰是零焦点写语义本体〕／&mut 签名借用形）＋window.rs T5b/T6 旧断言改写两红，修正后全绿。
- **账目**：台账本节（LF 追加）＋任务记录 `.zcode/plans/menu-focus2-w-20261210.md`；触及文件面七件（src 五＋新测试模＋台账）；EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域（索引 token 与轨道行归收班窗，沿 R168/R170/R174 先例）；零 render/、零 world_runtime/、零 dist/.local 出包面、零 evidence/ 证据档、零 menu_resolution_*、零两份 loadchain-accept 任务记录、他窗在途件零触碰零卷入。
- **沿留移交**：屏 8 LMJoin 空白失焦粗模型（`handle_mouse_press_xy` 尾支）＝同证据相抵、不在本窗屏域→归屏 8 窗注记＋落码；改派路查得帧身份（屏 3 Slider 支产品承载窄化＝编辑框失焦，焦点落点未建模）；屏 3 下拉展开态菜单项点击焦点面（无在档证据→移交取证窗）；TeamSetup 5 组控件命中点无单源布点函数（套件不加命中向量，行为由 e0321 回归守）；TabFocusDefault 初始激活写站接线（增补八④移交）。
## R178（2026-12-11，MENU-FOCUS3-W 菜单线纯消费写码窗——屏 8 LMJoin 空白失焦舞步形落码＋TabFocusDefault 初始激活接线（E-0244④ 屏根链＋E-0325 增补六事实㉓ 域B bit7 普查＋增补八事实㉙ TabFocus 真通道 消费；R177 移交「屏 8 空白失焦粗模型／TabFocusDefault 接线」两件清账）；零 REA job 零新 E-ID 零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **号位与基点**：台账末节实读 R177（MENU-FOCUS2-W），本窗顺延认领 **R178**（R176 PKG-W14 对局线号不入菜单台账）。基准身份核符 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` certutil 实跑；哨兵 clean。零 REA job（查库命中即引：E-0244③④/E-0325 增补六事实㉓/增补八事实㉙＋沿留5/e0325j 摘要 105 PASS/E-0125 LM_JOIN_CASES case5 焦点音频旁证/台账 R174–R177）。
- **消费①屏 8 空白失焦舞步形**＝`LanJoinState::handle_mouse_press_xy` 非命中支撤销 `set_focused(false)`＝**零焦点写**（E-0244④ 屏根链＝CSimpleFrame 槽14 `0x6f0b9b50` rect 自测无子命中无舞步／CScreenFrame thunk 尾跳 fire）；PlayerNameEditBox 命中支舞步接受注记＋GameListContainer 命中支舞步移交注记升级（列表项族 ctor 无 bit7 站→槽43 试接接受→焦点移交→旧焦点槽44 失焦；容器带整域＝粗承载，**行为零改动**）；`handle_mouse_press` doc 同步。
- **消费②consume_click 屏 8 支**＝cur==8 新支：Create/Load/Join/Cancel 四钮命中（ctor 无 bit7 站＝普查恰三类外）焦点移交→`player_name` 失焦（相位近似注记同屏 3/4＝槽14 按下舞步以 click 配对承载，drag-out 按下即移交对合；空白处 HIT-MISS 提前返回不在本支；GameListContainer 移交支 lan 层先行消费不落本链）＋feed_button 头注补屏 8 推广句。
- **消费③TabFocusDefault enter 链接线**＝语料机械对合：四 LAN FDF 经库内 `fdf::parse` 机械解析 Default 帧名（原始文件解析＝证据源；E1 attribution x1/x1/x1/x1 钉）＝Join→`GameListPanel/PlayerNameEditBox`、Create→`PlayBackdrop/PlayButton`、Load→`OKBackdrop/OKButton`、Chatroom→`ChatEditBox`（＝e0325.md 增补一 SLASHCHATBOX 行对合）。产品 enter 落点对合注记五处（屏 8 ctor/load_from_prefs＋屏 11 ctor/open_hosted/enter_joined `set_focused(true)`）＝声明帧即编辑框＝对合承载（引擎初始焦点写链＝屏侧装配/广播→槽3 激活臂→`FUN_6f09cca0` 写站 `0x6f09cce7`〔D6b〕，屏侧广播落点=运行期域沿留；TabFocusCurrent 语料 0 处＝直取通道恒闭）；屏 9/10＝声明帧为按钮＝产品无编辑框焦点面、零 enter 焦点写＝一致承载（语料事实登记，行为零改动）。
- **套件**：新 lib 测试模 `menuflow/mouse/focus3_tests.rs`（menu_focus3_e0325 面）**8 测**＝T0 证据身份钉（e0325j 18,490 B/105 PASS＋D2f/D2g/D2h＋E1 计数与四 FDF attribution＋e0325.md 事实㉙四锚＋SLASHCHATBOX 语料行＋e0244.md 屏根链）＋T1–T3 四 LAN FDF Default 帧名机械钉＋T4 屏 8 空白处零焦点写（焦点保持＋键入照常）＋T5 GameListContainer 命中失焦（推点避开编辑框重叠域）＋T6 CancelButton drag-out 失焦＋屏不切＋T7 enter 链对合（屏 8 装配＋屏 11 三入口）；既有断言证据改写一处＝`lan.rs` e2e_t7「空白处失焦→泵 2 s 停摆」段改「零焦点写＝焦点保持⇒闪烁照常推进」（单调时间线逐半周期；R177 window.rs T5b/T6 先例）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：focus3_tests **8/8**＋lib `menuflow::` 默认档 **115/115**（−8=107＝R177 默认档基数；fontraster 档 /tmp 复制通道 **121/121**＝R177 读 113＋8 账合）＋外部十套件默认档 79/79（lmcreate/chat_hist 差值＝fontraster 门测，fontraster 档补跑 **7/7＋13/13**⇒十套件 fontraster 口径 **81/81**＝e0315 6/6、teamsetup 6/6、subscreen 19/19、lmcreate 7/7、chat_hist 13/13、lan 8/8、lan_ingame 5/5、input_scrollbar 4/4、scrollbar_e0325h 6/6、scrollbar_ev12 7/7）＋`cargo check -p war3 --features render,fontraster --lib --bin menu_preview` **EXIT=0**（27 告警全 HEAD 既有；lan.rs:53 unused import＝HEAD 既有）＋触及三件 rustfmt 幂等（focus3_tests 6 hunk 归一后 --check 全绿）＋行尾守恒（lan/mouse 纯 CRLF 守恒、focus3_tests/台账/任务记录纯 LF）。班中修正实录＝T0 一红（D2g 锚串误抄校档版本「，K5e 既档」——该句只在 e0325.md 不在摘要）→按摘要字节改正；e2e_t7 两红（旧模型 (false,false) 断言＋首版泵相位算术错——泵内相位推进为单翻机制实测 (true,false,0.0)）→改单调时间线逐半周期后全绿；班中一次共享 target 竞态瞬态 BUILD-FAIL 复跑即清（AI-REDRESS-W 先例）。
- **账目**：台账本节（LF 追加 +10 行）＋任务记录 `.zcode/plans/menu-focus3-w-20261210.md`；触及文件面四件（lan.rs/mouse.rs/新测试模 focus3_tests/台账）；EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域（索引 token 与轨道行归收班窗，R168/R174/R177 先例）；零 render/、零 world_runtime/tick/ai、零 dist/.local 出包面、零 evidence/ 证据档、零 menu_resolution_*、零两份 loadchain-accept 任务记录；他窗在途件（editbox.rs/ai 系/tick_exec 系/e0061/e0064/e0294/e0313q/e0323 系 job/menu-lobby-textx）零触碰零卷入。
- **沿留移交**：屏 9/10 Default 帧（PlayButton/OKButton）环首置顶后的屏侧激活广播落点＝运行期域沿留（增补八沿留5 同域）；GameListContainer 容器带内行级/背板舞步分工（列表项命中点无单源布点函数＝R177 移交原样）；屏 3 下拉展开态菜单项点击焦点面（R177 移交取证窗，原样）；改派路查得帧身份（R177 移交，原样）；TabFocusNext/TabFocusPush 运行期 Tab 环导航消费（D1 族面在档，产品 Tab 臂 `uidispatch::tab_focus_gate` 接线归下一刀）。
## R179（2026-12-11，MENU-TABNAV-W 菜单线纯消费写码窗——FDF 域 Tab 环导航落产品 Tab 臂（E-0325 增补八事实㉙ TabFocusNext 串通道 token 0x1d6／handler 0x6f074130＝E-0069 #16＋TabFocusPush def+0xb4→FUN_6f0998e0 装键盘焦点上下文＝D1b/D2e/D4＋E-0061 焦点移交全模型 消费；R178 沿留「TabFocusNext/Push 运行期 Tab 环导航消费」清账）；零 REA job 零新 E-ID 零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **号位与基点**：台账末节实读 R178（MENU-FOCUS3-W），本窗顺延认领 **R179**。基准身份核符 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` certutil 实跑；哨兵 clean。零 REA job（查库命中即引：E-0325 增补八事实㉙＋沿留3＋增补一语料行/e0325j 摘要 105 PASS/E-0069 事实③＋摘要 #16 行/E-0085 §五联表 0x6f074130 行 STRSET 站族/E-0061 移交全模型/E-0083③/台账 R177–R178）。
- **对账判定**：产品 Tab 臂现状＝`feed_face(KeyFace::Tab)`→`rt.tab_key`（E-0094 win32 域转录，ScreenRuntime control_set 域槽67 传播）——对 menuflow 编辑框焦点面零联动＝Tab 不移编辑框焦点；FDF 域 TabFocusNext/Push 属性零解析零消费＝差距面。`uidispatch::tab_focus_gate`（E-0094 win32 分发器域焦点门 trait 法）menuflow 不消费——产品实际臂位＝`feed_face` Tab 分支（R178 沿留句按臂位落码）。语料机械解析（原始 FDF＝证据源，仓内 `fdf::parse` R178 先例）：menuflow 屏域 12 档 Next **50 对**／Push **5 处**（屏根）；E1 全域对合算式 50+67(BN)+28(EscMenu)=145 ✓、5+3+8=16 ✓；「编辑框出发」对恰 3＝屏 4 `NewProfileEditBox→AddProfileButton`（十二帧环首边）／屏 8 `PlayerNameEditBox→LoadButton`／屏 11 `ChatEditBox→StartGameButton`，三行目标帧全为按钮。
- **消费落码**：①新 `menuflow/tabnav.rs`＝证据契约头四段式＋`EDITBOX_TAB_NEXT` 三行表（语料机械解析钉值）＋`editbox_next_target` 查表＋`TAB_FOCUS_PUSH_HOSTS` 五行声明表（allow(dead_code)＝声明面登记常量有意保留）；②`runtime.rs` 新增 `MenuRuntime::tab_handover_editbox`（屏 4/8/11 聚焦门＋表对合 debug_assert＋移交＝旧焦点失焦〔E-0061 FUN_6f09cca0 旧 +0xb0 失焦面〕＋TAB-NAV 诊断行）＋`feed_face` Tab 分支接线（无修饰键＋承接→互斥门不落 rt.tab_key；否则 E-0094 域既有面原样）。产品承载＝**对合承载**（R178 同形）：三行目标帧全为按钮＝零新焦点写（R178 屏 9/10 一致承载先例）；「按钮→编辑框」环回边出发帧＝按钮＝产品无按钮焦点面＝不可承载域（登记不造，编辑框未聚焦时 Tab 落既有臂）；Shift 反向遍历＝FDF 域无在档证据＝不造（E-0102；E-0094 域 Shift=backward 转录面两域不混用）；TabFocusPush＝声明面＋零行为（运行期切换时序＝增补七沿留4/5 域沿留）。
- **触发链边界（显式未决）**：Tab 键在 FDF 帧域的运行期触发链＝增补八沿留3 未展开域——产品按串语义（环数据源在档）＋移交语义（E-0061 在档）对合承载，触发点接线＝工程声明（R178 屏侧广播落点沿留注记同形）；TabFocusNext def 域存储 disp（STRSET 落点）未逐站钉＝不逐 disp 钉（沿留3 原样移交取证窗）。
- **套件**：新 lib 测试模 `menuflow/mouse/focus4_tests.rs`（menu_focus4_e0325 面）**9 测**＝T0 证据身份钉（e0325j 18,490 B/105 PASS＋D1b/D2e/D4＋E1 计数与三 FDF attribution＋EscMenu 域锚＋e0325.md 事实㉙四锚＋沿留3 锚＋e0069.md 族派发句＋e0069 摘要 #16 表行＋e0085 摘要联表行 STRSET 族＋e0061.md 移交/重排/TABFOCUSNODE 三锚）＋T1 四 LAN FDF Next/Push 逐对机械钉（Join 4 对＋1 Push／Create 4 对／Load 2 对互指／Chatroom 3 对三帧环）＋T2 menuflow 域 12 档合计钉（50/5＋E1 全域算式）＋T3 关键环形状钉（屏 4 十二帧环首尾边＋屏 2 五链＋屏 12 SaveReplay 回环边）＋T4 tabnav 表对合钉（三行/五行逐对语料对合＋查表命中/未命中三支）＋T5 屏 8 Tab 移交（聚焦→失焦＋文本保持＋屏不切＋键入封闭）＋T6 屏 11 Tab 移交＋二次 Tab 零焦点写（环回边不可承载）＋T7（fontraster 门）屏 4 Shift+Tab 不承接（焦点保持）＋正向 Tab 移交（focus2_tests T3 同形真测叠层命中前置）＋T8 屏 3 GamePortEditBox Tab 焦点保持（OptionsMenu 环全按钮＝表无行＝一致承载）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：focus4_tests 默认档 **8/8**／fontraster 档 **9/9**＋lib `menuflow::` 默认档 **123/123**（R178 基数 115＋8 账合）／fontraster 档 **130/130**（121＋9 账合）＋外部十套件默认档 **79/79**（e0315 6／teamsetup 6／subscreen 19／lmcreate 6／chat_hist 12／lan 8／lan_ingame 5／input_scrollbar 4／scrollbar_e0325h 6／scrollbar_ev12 7）＋fontraster 档差值补跑 lmcreate **7/7**＋chat_hist **13/13**⇒十套件 fontraster 口径 **81/81**＋`glue::textarea` **11/11**＋`cargo check -p war3 --features render,fontraster --lib --bin menu_preview` **EXIT=0**（27 告警＝R178 基线全 HEAD 既有）＋触及五件 rustfmt --check 全绿＋行尾守恒（runtime/mouse/menuflow 三件纯 CRLF 守恒〔rustfmt 重写翻 LF 已按 wstage-eol-guard 配方复原；mouse.rs 无格式 diff 未被重写＝行尾自守〕、tabnav/focus4_tests 两新件纯 LF）。班中修正实录＝首跑编译红（KeyFace/InputReadings 导入缺）＋t0 三红（锚串误抄——E-0069 详情档无逐 token 行与 0x6f074130，只在 e0069 摘要表；按摘要字节改正）＋t7 红（屏 4 装配态 focused=false→真测叠层命中前置＋fontraster 门）＋fontraster 档 center helper 丢失→局部补回＋TAB_FOCUS_PUSH_HOSTS never-used 告警→声明面常量 allow(dead_code) 收敛回 27 告警。
- **账目**：台账本节（LF 追加）＋任务记录 `.zcode/plans/menu-tabnav-w-20261211.md`；触及文件面五件（tabnav.rs 新／runtime.rs／mouse.rs／menuflow.rs／focus4_tests.rs 新）；EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域（索引 token 与轨道行归收班窗，R168/R174/R178 先例）；零 render/、零 world_runtime/tick/ai、零 glue/（evtrt/dispatch 域零触碰）、零 camstate/font/soundinfo、零 dist/.local 出包面（探索探针 `.local/menu-tabnav-w/` 不入仓）、零 evidence/ 证据档、零 menu_resolution_*、零两份 loadchain-accept 任务记录、零 menu-lobby-textx 任务记录（外部窗）；他窗在途件（editbox.rs/ai 系/tick_exec 系/e0061/e0064/e0294/e0313q/e0323 系 job）零触碰零卷入。
- **沿留移交**：Tab 键 FDF 帧域运行期触发链（沿留3 原样）与 TabFocusNext def 域存储 disp（STRSET 落点）＝归取证窗；「按钮→编辑框」环回边与环上按钮态步进＝产品按钮焦点面建模（按钮焦点态视觉/激活面无在档取证＝登记不造）；Shift 反向遍历（FDF 域）沿留不造；TabFocusPush 运行期切换时序＝增补七沿留4/5 域沿留原样；ui_dispatch（win32 域）修饰键路由与 FDF 环臂两域互斥门＝工程接线声明（原版两域关系未取证）；屏 12 SaveReplay 环段/屏 2 五链/屏 3 ConfirmOK↔ConfirmCancel 环＝产品对应屏无编辑框焦点面在环＝零承载域（语料已钉，行为零改动）。

## R180（2026-12-11，MENU-EV15 菜单线纯取证窗——R177/R179 移交三面清账＝Tab 键 FDF 帧域运行期触发链＋TabFocusNext def 域存储 disp＋屏 3 下拉展开态点击焦点面＋改派路查得帧身份（E-0325 增补九登记）；零 REA job〔调度令〕零新 E-ID 零 crates/ 触碰 零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **号位与基点**：台账末节实读 R179（MENU-TABNAV-W），本窗顺延认领 **R180**。基准身份动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；哨兵开工 `--fix` 核 clean。重启续跑存证＝开窗审批后宿主卸出，OpenSession 重载续跑；重核 HEAD=`08c8eeeb` 未动、工作树在途件归属未变（cornerseq/maplist/editbox 三 M＝外部窗、.zcode/plans 三未跟踪＝外部窗任务记录，零触碰零卷入）。**零 REA job**（调度令 2026-12-11「零 REA job」；查库命中即引：E-0061 键盘焦点全模型／E-0069 #16＋摘要表行／E-0083③ token 派发／E-0085 §五联表 0x6f074130 行 STRSET 族／E-0244③④＋31 行／E-0315④⑤／E-0334④／E-0335 126 行／e0325i K11g·K3h·K6d／e0325j 全档／e0108 摘要 PopupMenu vt 行／e0337② 屏 3 下拉填充体——三面查库全命中，零桥 capstone＋数据表直读即闭合，无登记空洞）。
- **入档件**：探针 `evidence/parsers/probe_e0325k_tabchain_popup_ev.py`（sha256 `04003d83…61cd1`）→摘要 `evidence/summaries/e0325k-tabchain-popup-ev.txt`（**68 PASS / 0 FAIL / 0 SKIP**，10,969 B，sha256 `b4325677…5892`，`--write`/`--check` 双跑逐字节同；纯 Game.dll 零 MPQ 档）；班中修正实录＝首跑 52/12 红（A9 三站偏移错位＋空串出口偏移三体不同 c9b/ebe/efb／B1 站址错挂 +0xb4／B6 call 位在 +6／B12 host_of 自写版无覆盖判定→换 probe_e0325j 版／C3 callers 实恰 2＝第二站 0x6f09b737∈0x6f09b717 臂体同形 0x203 支＋C3b 补钉／C10 站址 +0x2C 与 +0x24／D3 断言序错＋SelectIndex 站补钉／D5 漏函数头 +3／D9 站址 +0x26/+0x30／E8 地址笔误 0x6F0BEF1→0x6F0BEEF1），修正后 68/68 全绿双跑同哈希。
- **面一定谳（E-0325 增补九事实㉚㉛㉜）**：①**TabFocusNext def 域存储 disp＝def+0xa8**（RCString 槽；handler `0x6f074130` 跳表分派＝token−0x151∈[0,0x8b]→字节表 `0x6f0741f0`→跳表 `0x6f0741d8` 六臂；token 0x1d6→idx3→`call 0x6f075ea0`＝`add ecx,0xa8` 尾调 `FUN_6f051310`；同族对合＝CursorSprite `0x151`→def+0x5c／ToolTip `0x1db`→def+0x68；其余 token→idx5 默认汇合）。②**运行期消费＝frame-apply 尾段延迟解析注册记录**（`FUN_6f092a90@0x6f092b39 lea ecx,[def+0xa8]`→`FUN_6f0516f0` 读串→空串门（常量 `0x6f950d90`）→非空走 Storm alloc 0x14 节点（tag `0x6fb7c984`）＝**{+8=TabFocusNext 目标名〔池 tag 0x23b，push 全 .text 恰 1 站〕, +0xc=自身帧名 [帧+0x1c]〔tag 0x23c，恰 7 站同池异域〕, +0x10=def+0x4c≠0?arg3:0}**→挂 [ebp+0x10] 链＝目标帧名不即时查名；def 构造清零站 `0x6f039e1f`（host `0x6f039d40`））。③**Tab 键触发链全链闭合**＝VK_TAB→键码门 0x203（K11g 既档）→主臂 0x203 分支（`0x6f09b661`→模态窗查询(0)→`push eax`→`call FUN_6f09bdb0`，callers 恰 2＝第二站 `0x6f09b737`∈0x6f09b717 臂同形支）→`FUN_6f09bdb0`＝Tab 臂焦点步进体（esi=[9d98]→焦点零支 `FUN_6f099a70` 环首走查→cca0(查得,1,0,0)；非零→[ebp+8] 分流 9d50/9cb0 无参 thiscall→查得 cca0(查得,1,[ebp+8],0)／查得零清焦）→`FUN_6f09cca0`（E-0061）；**编辑框支**＝CEditBox 族槽21 `0x6f0af7b0` 三域分流（>0x200 引擎键码域 idx=键码−0x201→字节表 `0x6f0afa08`→跳表 `0x6f0af9f4`；**键码 0x203→idx4＝尾段 `0x6f0af963` ret 0 不处理**⇒落主臂）＝编辑框聚焦按 Tab 仍走环步进移交（产品 R179 tab_handover 引擎形对合成立）；**Tab 臂体内零查名零串读**＝「串解析」不在即时路（环数据源=TabFocusDefault/Push/Current 旗＋TABFOCUSNODE 环＋注册记录延迟形）。
- **面二定谳（E-0325 增补九事实㉝）**：屏 3 下拉＝`CGluePopupMenuWar3`（vt `0x6f975fb8`，e0108 既档）槽3 `0x6f0b3c40` 全事件臂逐钉——0x40090065 选中臂＝内嵌 CMenu `[esi+0x1ec]` `(+0xb0)&3==0` 门（展开态）→`GetHoverIndex 0x6f0b3240`×2→`SelectIndex 0x6f0b36e0`→`CloseMenu 0x6f0b3f80`→基类槽3 `FUN_6f09b470`＝父件 `[this+0x20]` vt+0xc 尾跳向上转发（非焦点站）；**「激活路」真位精化**＝`槽7(1)＋FUN_6f09c6f0` 在 `0x6f0b3dcf` 段、宿主臂＝0x40090064 展开支（OpenMenu `0x6f0b4020` 后）＋0x4009006a 支（非选中臂）；`FUN_6f09c6f0`＝`mov [0x6fbb9d7c],ecx; ret` 单指令路由捕获 setter（9d7c 域非焦点）；CloseMenu 尾＝`vt+0xd0` 槽52 隐＋槽7(0)＋尾跳 `FUN_6f09dd80` 捕获清除；槽14 `0x6f0b3e60`＝双重门＋标题/箭头两子件（`+0x1e4/+0x1e8`）→GetHoverIndex→SelectIndex→CloseMenu ret 1。**★焦点站普查＝八体零命中**（cca0/9d50/9cb0/9c9f0/[9d98]/vt+0xac/0xb0）⇒**展开态菜单项点击/选中/收起零焦点写**；R177 移交「CMenu 槽3 链 FUN_6f09c6f0 焦点效应未取证」＝**零焦点效应**定谳（产品承载＝展开态点击零焦点写＋捕获/激活通知非焦点域对合）。
- **面三定谳（E-0325 增补九事实㉞）**：改派路查得帧身份＝**焦点环链上从起点沿链步进的第一个 `(+0xb0)&3==0` 帧**（Tab 序号环序；9cb0＝+4 域直读视图 `[entry+4]` 起步→`[B+n+8]` 帧→步进 `n=[B+n+4]`→≤0 转第二段 `n=[edx+0x10]` 绕回端；9d50＝+0 域三重解引用视图＝两索引视图机械坐实；9a70＝从绕回端起；`cmp n,esi` 回起点退 ret 0）＝**非 TabFocusNext 串边即时解析**。槽43 `0x6f0beed0` ret 8 全体钉＝域A(1)→域B(0x80)→接受路 `FUN_6f0be2d0(this,2)`；改派路查得→`cca0(查得,1,[ebp+8],[ebp+0xc])`（`0x6f0bef26`）→自拒 ret 0；体内零查名零串读。屏 3 Slider 场景（点击→槽43 试接→域B bit7→改派路→查得帧→cca0）＝产品「编辑框失焦方向一致」的**焦点落点＝环上下一可激活帧**（R177 沿留「焦点落点未建模」补齐）。
- **勘正候选两件（归属窗裁，登记节在档）**：①「0x203 双击（体 FUN_6f09bdb0）」措辞（E-0244 31 行／E-0335 126 行／e0325i K3h）——0x203=Tab 键码（K11g 机械值）⇒FUN_6f09bdb0＝Tab 臂焦点步进体非双击；②e0325j 头注释「cca0(查得,1,arg2,arg1)」实参序——push 序实证＝(查得,1,[ebp+8],[ebp+0xc])／(查得,1,[ebp+8],0)，arg1=栈参首参非倒序（摘要哈希锚定件不改字节）。
- **沿留移交**：TabFocusNext 注册记录链（arg4）消费者与「名串→环边/TABFOCUSNODE」运行期解析站（屏带/装配带域）；+0xb0 低两位位级写方归属（读方全域 test 读形普查在档）；`push 0x23c` 同池屏带/对局带 6 站域归属；9d50/9cb0 两索引视图与 `[edx+0xc]/[edx+0x10]` 两槽写入方；0x6f09b717 臂槽位归属（增补七臂谱域）。产品接线提示＝写码窗消费面＝R179 tab_handover 引擎形对合（编辑框 Tab 落环步进）＋屏 3 展开态点击零焦点写承载＋改派路焦点落点建模（环下一可激活帧）。
- **账目**：台账本节（纯 LF 追加）＋任务记录 `.zcode/plans/menu-ev15-20261211.md`＋`docs/evidence/e0325.md` 增补九（纯 LF 852→901 loneLF 追加守恒）＋evidence/parsers/＋evidence/summaries/ 各一件。EVIDENCE.md 索引表本窗不动（增补 token 归收班窗，R168/R174/R178 先例；`evidence_index_format.rs` 无需跑）。零 render/、零 world_events/tick/ai、零 camstate/font/soundinfo、零 glue/、零 fdf/、零 menuflow/（MENU-TABNAV 刚落 tabnav.rs 稳定面不动）、零 menu_resolution_*、零 dist/.local 入仓面（探索脚本 `.local/menu-ev15/` 12 轮不入仓）、零两份 loadchain-accept 任务记录、零 menu-lobby-textx 任务记录（外部窗在途）；他窗在途件（cornerseq.rs/maplist.rs/editbox.rs/ai 系/tick_exec 系）零触碰零卷入；全量未跑（多窗口令 2026-12-05；本窗零 crates/ 触碰＝无测试面）。

## R181（2026-12-11，MENU-FOCUS4-W 菜单线纯消费小刀窗——R180 增补九面三定谳（改派路焦点落点）消费＝产品焦点落点契约升级＋勘正候选①②产品侧核转（R177 移交「焦点落点未建模」清账）；零 REA job 零新 E-ID 零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **号位与基点**：台账末节实读 R180（MENU-EV15），本窗顺延认领 **R181**。基准身份动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；哨兵 `--fix` 核 clean；重核他窗在途件归属（cornerseq.rs/maplist.rs M＝外部窗、camstate/campaign 系 M＝CAMPAIGN-W、lightning 系 M＝SPLAT-STRIP-W4）零触碰零卷入。
- **①改派路焦点落点消费（零行为改动刀）**：等价性判定＝查得臂落点身份（TABFOCUSNODE 环成员资格与逐帧 `+0xb0` 低位态＝增补九沿留2/4 运行期展布域）静态不可定谳 ⇒ 两类承载按各自臂对合保留零翻转：屏 3 Slider 支「blur」＝查得支对合（屏 3 串环全按钮＝落点域为按钮＝产品无按钮焦点面＝可见面等价；**串环机械钉＝OptionsMenu 恰 6 对全按钮闭环 Gameplay→Video→Sound→OK→Cancel＋ConfirmDialog OK↔Cancel**，套件 T10）；屏 11 ChatTextArea/滚动条钮支「不清焦」＝查不得臂对合（ChatTextArea/ScrollBar 非串边域成员，套件 T11）——「改派路自拒＝不清焦」旧标签勘正＝两臂机制（查得→`FUN_6f09cca0(查得,1,…)` 移交〔旧焦点失焦〕／查不得→ret 0 自拒零焦点写）＋+0x3c 环侧表读法（增补八事实㉖★勘正）。落点＝`options_widgets.rs`/`lan.rs`/`mouse.rs` 头注契约升级＋`tabnav.rs` 档头「触发链边界（显式未决）」升级＝事实㉜ 全链闭合消费（0x203→`FUN_6f09bdb0`〔勘正候选① Tab 臂焦点步进体〕环步进→`FUN_6f09cca0`；编辑框槽21 ret 0 落主臂；零串读＝串解析不在即时路）＝R179 对合承载引擎形对合成立；`chat_focus_tests.rs` 档头同面升级；R179 focus4 T5–T8 零改全绿。
- **②勘正候选核转（产品侧）**：①「0x203 双击」＝`game_input/router_arms.rs` 20 站同误勘正（措辞＋标识符 `double_click_hit`→`tab_arm_hit`／`DoubleClickHandled`→`TabArmHandled`；crate-public 全库零外部消费方＝零波及）；②e0325j 实参序＝产品侧全库 grep 零引用＝零改动；glue `dialog/confirm.rs` E-0167⑤ 沿留（0x201/0x203 键码身份已定谳）不在本窗文件域＝登记沿留。
- **套件**：新 lib 测试模 `menuflow/mouse/focus4b_tests.rs`（menu_focus4b_e0325 面）3 测＝T9 证据身份钉（e0325k 摘要 10,969 B/68 PASS＋E1/E5/E7/E10/C9/C14/D13＋事实㉝㉞＋勘正候选①②＋沿留2/4）＋T10 屏 3 串环 6 对全按钮钉＋T11 改派候选域/串环域分离钉；`focus4_tests` 三 helper 提 `pub(super)` 单源复用。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：focus4+focus4b 11/11／lib `menuflow::` 默认档 126/126（123＋3 账合）／fontraster 档 133/133／lib `game_input::` 74/74／外部九套件 79/79（chat_hist 13／scrollbar_e0325h 6／scrollbar_ev12 7／teamsetup 6／lan 8／lan_ingame 5／lan_subscreen 19／editbox_caret 9／options_widgets 6）／`cargo check -p war3 --features render,fontraster --lib --bin menu_preview` EXIT=0（1 告警＝HEAD 基线 erefs 零新警）；触及八件 rustfmt 幂等＋行尾守恒（四 CRLF 件守恒、四 LF 件守恒）。
- **账目**：台账本节（纯 LF 追加）＋任务记录 `.zcode/plans/menu-focus4-w-20261211.md`＋`docs/evidence/e0325.md` 消费注记十（纯 LF 901→909 loneLF 追加守恒）＋crates 触及八件（menuflow 六＋game_input 一＋新套件一）。EVIDENCE.md 索引表/TRACKS.md/tr-glue.md 不在本窗文件域（增补 token 与轨道行归收班窗，R168/R174/R178/R180 先例；`evidence_index_format.rs` 无需跑——索引表未动）。零 render/、零 world_events/tick/ai、零 camstate/font/soundinfo、零 glue/（confirm.rs 沿留不动）、零 fdf/、零 menu_resolution_*、零 dist/.local 入仓面、零两份 loadchain-accept 任务记录、零 menu-lobby-textx 任务记录；他窗在途件（cornerseq.rs/maplist.rs/camstate 系/campaign 系/lightning 系/editbox.rs/evidence/raw 四份）零触碰零卷入；未决移交＝TABFOCUSNODE 环成员资格与逐帧 `+0xb0` 低位态运行期展布（增补九沿留2/4 原样）＋屏 3 Tab 表无行不承接两域互斥门（R178 既有登记原样）。

## R182（2026-12-11，MENU-EV16 菜单线纯取证窗——菜单焦点域移交面四面清账＝TabFocusNext 注册记录链解析站＋TABFOCUSNODE 成员写入站全谱＋按钮焦点面＋Shift 销案核（E-0325 增补十登记）；零 REA job 零新 E-ID 零 crates/ 触碰 零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **号位与基点**：台账末节实读 R181（MENU-FOCUS4-W），本窗顺延认领 **R182**。基准身份动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；哨兵开工 `--fix` 核 clean。**零 REA job**（查库命中即引：E-0061 键盘焦点全模型/E-0055 摘要 KEYBOARDFOCUSCONTEXT 节/E-0013 工厂链/E-0069 全集/E-0068④/E-0094 写码收口 Shift=backward/hudbd 摘要「FUN_6f091430=双名查+FUN_6f09d040 后步（ctx+8 链）」在档锚/ev-p0-pagebind bindtables 槽55 尾步/e0325j·e0325k 全档——四面查库全命中或空洞面零桥可证，零桥 capstone＋byte-scan＋capstone 全带线性普查闭合）。
- **入档件**：探针 `evidence/parsers/probe_e0325l_tabring_ev.py`（sha256 `3e457811…e80947`）→摘要 `evidence/summaries/e0325l-tabring-ev.txt`（**52 PASS / 0 FAIL / 0 SKIP**，14,630 B，sha256 `e5e3c1b5…441480`，`--write`/`--check` 双跑逐字节同；纯 Game.dll 零 MPQ 档）。班中修正实录＝首跑 46/52 六红机械修正（A7/B4/B6 ops 窗偏移一条／C2 宿主界＝`int3_end` 被 `push 0x6fb7ccdc` 立即数内嵌 0xCC 误导〔零桥坑族实录〕改按 E-0055 extent 2547B／C12 期望序未排序／E3 臂头写站在臂头+3）后全绿；Write 长文残片规避＝探针分两块落盘 `cat` 拼接（part1/part2 在 `.local/menu-ev16/` 不入仓）。
- **面一定谳（E-0325 增补十事实㉟）**：**TabFocusNext 注册记录链消费者＝FUN_6f091430 解析站**（`[0x6f091430,0x6f091487)`：`esi=[ecx+8]` 首端门→逐记录四门（双名指针与首字节非零）→`FUN_6f09ef40` 双查名（`edx=[n+0x10]` scope 透传）→双非空→`FUN_6f09d040(目标帧, 自身帧)`（0x6f091478）＝环边挂接＋环重排；空名/查名失败记录跳过）＝hudbd 在档锚全体逐指令坐实；唯一 caller 宿主＝**FUN_6f090750 帧实例化尾**（站 0x6f0907b4，callers 恰 5＝0x6f0909c0 子屏递归工厂〔E-0013 在档〕/FUN_6f094510 DIALOG apply×2〔hudbd 表项 20〕/FUN_6f0957b0 FRAME apply 子帧趟〔hudbd〕/FUN_6f095cb0）；尾序＝走查器 FUN_6f095a50→解析→槽55→slot54 显＝**解析时机＝每帧实例化尾，非屏进入期**；链形＝apply arg3 端槽尾插（0x6f092bd3）→消费首端 [arg+8]＝双端指针容器 {arg+4 一端/arg+8 首端/node+0 prev/+4 next}（arg3==arg4 同对象 plumb＝095a50 arg3 透传＋090750 esi=[ebp+0x14] push/mov ecx 双路同源＝在档「ctx+8 链」与「挂 [ebp+0x10] 链」两记法对合无矛盾）。
- **面二定谳（事实㊱）**：环边原语 FUN_6f09d040(A,B) 三支（未入环/半入环 splice＋双入环序门 `[B+0xc]` vs `[A+0xc]` Tab 序比较→ae00(1)/ae00(2)/b330 后继走查插入，尾 c8c0）＋FUN_6f09c8c0 重排 node+0xc=1,2,3…逐指令坐实（E-0061 机制面）；**槽55 尾成对形**＝`push [esi+off]; mov ecx,[esi+prev]; call d040` 链式接力＝ecx=前帧/arg=后帧逐边建环（d040 callers 恰 35＝解析站 1＋屏带/对局带 34，四 LAN 屏 slot55 在档锚区间归类各 2 站）＝**E-0243「尾步 FUN_6f09d040 焦点族」精化＝双参成对形**；环构建时机五路＝slot55 尾步/apply 实例化尾解析/TabFocusPush 装上下文 FUN_6f09c170（8890 清→a670 环插→a5a0(0) 释放〔勘正①语义〕→c8c0 重排→cca0 清焦＝E-0055 摘要序逐指令坐实；callers 恰 2＝98e0 尾/bb60 按下 helper）/槽26 拆除重建 bf80＋环首搬移 cd80 尾重排（0x6f09ce1c）/快捷键注册支 c760（增补八勘正②复验）。
- **面三定谳（事实㊲㊳）**：成员写入站全谱＝FUN_6f098890 TABFOCUSNODE free（池 tag 0x6fb7ccc0 站 0x6f0988ce；callers 恰 2）＋a670 通用哈希插入原语 callers 恰 4（a4f0 wrapper〔E8 零＝登记面〕/bf80/c170/c760）＋d040 35 站＋cd80 3 站；**+0xb0 帧带写站恰 16**（capstone 全带线性）＝位1（0x2）帧带专写站零＝低两位写方仅 d450 bit0 清 RMW＋xor 值变形＋mov 全覆写＝**位级归属沿留收窄为「写站全谱已普查」**；全 .text 249（带外 233＝多域同偏移坐实）。**按钮焦点面（R179「无在档取证＝登记不造」补证闭合）**＝域A setter FUN_6f0be2d0 只-OR 合并+值变化尾跳 [vt+0xf0]／槽44 FUN_6f0befa0＝push 2→FUN_6f0bf2f0 清位镜像＋同通知／vt+0xf0 基体 FUN_6f0befd0（自动失焦门 bit0 变∧[9d98]==this∧be360(1)==0→cca0(0,0,0)＋FUN_6f0be4f0 0x40090068 事件 fire＋slot66）／**CButtonFrame 槽66=FUN_6f0aadd0＝纹理状态索引选择器**（外态 0x66/0x67＝域A bit2∧域B bit9；内态 0x65 禁用/0x64＝焦点 bit1∧bit4∧域B bit0；取样 FUN_6f186590）＝焦点位可见效应在状态索引组合域（位语义名沿留不越证）；四类 vt+0xac/0xb0/0xf4 同值＋vt+0xf0 分派表（CButtonFrame/CTextArea=0x6f0befd0／CSlider=0x6f0ab310／CScrollBar=0x6f0abb70）。
- **面四销案（事实㊴）**：**Shift 反向遍历（FDF 域）销案**＝主臂带 call 恰 19（直接目标全列）零 FUN_6f14d8b0（E-0068④ win32 域修饰键探针）零 IAT 间接调用＋Tab 臂/9d50/9cb0/9a70 四体零修饰键探针＋FDF 焦点属性 token 派发恰 5 臂（写站臂头+3 `mov [eax+0x80/0xb4/0xa0/0xa4/0x54],1`＝增补八 D1 复验）无 Shift/反向 token（E-0069 全集零 Shift 属性在档）＋环步进无方向参＋键码门既档（K11g 修饰键→键码 0/1/2，Tab 恒 0x203）⇒ **Shift+Tab ≡ Tab（FDF 帧域）＝反向遍历静态无支持＝销案**；R179「不造」对合维持成立；E-0094 win32 域 Shift=backward 两域不混用维持。增补九沿留3 部分闭合＝`push 0x23c` 屏带 4 站＝0xae 字节 FUN_6f288a90 ctor 三族基类对象（0x6f120628 tag 池）＝非 TabFocusNext 记录（同池异域定谳；对局带 2 站同族推定沿留）。
- **账目**：台账本节（纯 LF 追加 3156→+N 行守恒）＋任务记录 `.zcode/plans/menu-ev16-20261211.md`＋`docs/evidence/e0325.md` 增补十（纯 LF 909→959 loneLF 追加守恒）＋evidence/parsers/＋evidence/summaries/ 各一件。EVIDENCE.md 索引表/TRACKS.md/tr-glue.md 不在本窗文件域（增补 token 与轨道行归收班窗，R168/R174/R178/R180 先例；`evidence_index_format.rs` 无需跑——索引表未动）。零 render/、零 world_events/tick/ai、零 camstate/font/soundinfo、零 glue/、零 fdf/、零 menuflow/（MENU-FOCUS4 刚落稳定面不动）、零 menu_resolution_*、零 dist/.local 入仓面（探索脚本 `.local/menu-ev16/` 不入仓）、零两份 loadchain-accept 任务记录、零 menu-lobby-textx 任务记录（外部窗在途）；他窗在途件（cornerseq.rs/maplist.rs/editbox.rs M＋tick/world 系 M＝对局域窗、e0231 系新件）零触碰零卷入；全量未跑（多窗口令 2026-12-05；本窗零 crates/ 触碰＝无测试面）。
- **沿留移交**：+0xb0 低两位位级语义名（写站全谱已普查）／双端容器端点哨兵形态／slot66 状态索引位语义名与 0x64..0x67 纹理槽位名／屏带 d040 其余宿主逐屏 slot55 名（9 宿主域清单在档）／FUN_6f09ae00/6f09c130/6f09d7d0/6f095cb0 体（机制面下探）／`push 0x23c` 对局带 2 站同族推定。产品接线提示＝写码窗消费面＝①环构建五路模型（slot55 成对建环＋apply 注册记录解析＝TabFocusNext 显式边）②按钮焦点面（焦点接受→vt+0xf0→0x40090068 fire＋槽66 状态重选；自动失焦门）③Shift 销案（FDF 域 Tab 臂无 Shift 判定＝产品 Shift+Tab 不需反向遍历臂）。

## R183：2026-12-11，POPUP-TITLE-X 菜单线用户报障定因＋消费写码窗——「Options 下拉框标题文字太靠左」定因＝出字器漏消费 FontJustificationOffset＋E-0339 勘正落码（新增 E-0339；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe 487622df…/Game.dll e04d1716…；开工 HEAD 2f304abf、收刀 HEAD 4c1abb09——班中并行窗落库四提交 WSIM-W2/WSIM-EV5/MENU-EV16/FONT-EV5）

①定谳＝**FontJustificationOffset／FontShadowOffset 全链真字节**（零桥 Capstone＋Unicorn 执行台，装配复用 e0325f rig＋e0334 基座未改）：属性处理器 FUN_6f081e90 按 token 分派（站 0x6f081ee4 `sub edi,0x172; je`／`sub edi,2`）——token **0x172 FontJustificationOffset→FUN_6f082060→def+0x1e0/+0x1e4（掩码 8）**；token **0x174 FontShadowOffset→FUN_6f0820b0→def+0x1d8/+0x1dc（掩码 0x80）**；影色 0x173→FUN_6f082090→def+0x1c8..+0x1d4（掩码 0x10）。TEXT apply FUN_6f092fd0：`&8`→FUN_6f0a9fe0(帧,def+0x1e0,def+0x1e4)→rt+0x208=x/rt+0x20c=y＋脏 0x22c/0x230；`&0x90`→FUN_6f0a9390(帧,影色,&def+0x1d8)→rt+0x210/+0x214＋旗位 4＋脏 0x23c。槽66 FUN_6f0aa2d0 原点式＝origin.x=[rt+0x208]×[帧+0x114 尺度]＋[帧+0xfc 左沿]、origin.y=[rt+0x20c]×尺度＋[帧+0xf8 底沿]→FUN_6f17f6e0 建块；尾旗位 4 门→FUN_6f17f660(块,EDX=&rt+0x210,影色)＝阴影拷贝。自适应宽高体（6f0a9b80/6f0a9770）零位移读站＝位移只进原点不进帧矩形/测宽。执行台端到端（真 ctor→真处理器→真 apply→真槽66，记录 FUN_6f17f6e0 原点实参，期望值模型独立算）：无声明＝(左沿,底沿)；FontJustificationOffset 0.01 0.0＝左沿＋0.01；0.015＝＋0.015；0.0 -0.002＝底沿−0.002；0.01 0.001；＋FontShadowOffset 0.002 -0.002＝原点不动＋阴影调用对 (0.002,−0.002) 影色 0xE5000000；帧尺度 2.0（真 FUN_6f0bd7e0）＝位移×2。语料（有效源 88 件；E-0130 基线）：四下拉标题模板（Standard/Campaign/EscMenu/BattleNet）子 TEXT 仅 FontJustificationOffset 0.01|0.015 0.0＋FIXEDSIZE，PopupButtonInset 同值；OptionsMenu 屏链 OptionsPopupMenuTemplate→PopupMenuTitle→StandardPopupMenuTitleTemplate 空块、11 下拉实例无本地覆写；普查 FontJustificationOffset 11 处／FontShadowOffset 36 处。②**勘正＝E-0275 事实⑥／E-0224 ② 勘误二「名效倒挂」作废**（引擎语义与属性名一致；错因＝两 token 定义侧写站认反——FUN_6f0820b0 实为 token 0x174 写站）＋**E-0224 ④ 槽66 原点式轴标勘正**（x←+0x208＋左沿、y←+0x20c＋底沿）；e0275.md/e0224.md 各追加勘正注记（CRLF 追加原文不改写）；E-0325 增补五「名效倒挂」归属注记归该窗（e0325.md 他窗在途未触）。③落码＝出字器补消费（text.rs `justification_offset_e0339` 解析＋`justification_anchor_rect_e0339` 锚矩形平移 [x·sx,−y·sy]；emit.rs TextParams.just_offset＋emit_frame 出字锚＝帧矩形平移——Options 11 下拉标题左内缩 0.01×1000＝10px@800×600、Campaign 族 15px）＋注册表/常量勘正（text_apply.rs TEXT_FONT_FIELDS 两行 token↔def↔setter↔mask↔gate↔rt_off＋TEXT_APPLY_ORDER 两名回名效序；statecolor.rs RT_JUSTOFF_OFFS=[0x208,0x20c]/RT_SHADOW_OFFSET_OFFS=[0x210,0x214] 归位＋SET_ORIGIN_OFFSET_FN 0x6f0a_9fe0/SET_SHADOW_COPY_FN 0x6f0a_9390；masks.rs MASK_SETTERS 两行 attr；value.rs BLOCK_FONT_CASES 注记）＋测试四件（新套件 menu_text_origin_e0339 6 测＝T1 摘要钉/七组原点向量〔期望模型独立算〕＋T2 字节钉 38 站＋T3 注册表＋T4 纯核/真语料＋T5·T6 fontraster 门〔九下拉左内缩 10px 逐 quad＋逐框判别／属性撤除回归钉／纵向 −0.002 下移 2px／影只进影副本〕；menu_text_emission_e0315 T3 期望接 C3 +10px；fdf_fontfields_e0224 影支期望改 FontShadowOffset＋新测 offset_pair_rows_follow_e0339_name_semantics；font_shadow_e0234 头注）。验证（定向；全量未跑〔多窗口令 2026-12-05〕；.local/run_test_temp.sh 隔离通道实际输出）＝24 套 161/0（新 6/6＋触及三件 8/8·7/7·4/4＋同域回归 20 套）＋evidence_index_format 6/6＋cargo check -p war3 --features render,fontraster EXIT=0 零本窗告警＋触及 11 件 rustfmt 幂等＋行尾守恒（CRLF 件盘面检出形、新件纯 LF）；--all-targets 下 death_source_e0263/melee_stopmap_e0269 HEAD 即编译红（TriggerJournalOp 三新变体未入 match＝对局线在途域不代修）；menu_lan_e0325 批内首跑 BUILD-FAIL 复跑 8/8＝构建噪声登记。班中修正实录＝探针首跑 56/17 红六类机械修正后 73/73（序钉漏序言/中间指令九处、own_props 首`{`、嵌套 Frame 头并段、PopupTitleFrame 属性名被 Frame 前缀判别误吞、影支脏位期望、有效源件数 93→88〔同名覆盖 9〕）＋新套件首跑 T6 一红＝测试自身（未接真测回调→走查估测宽≠出字真测宽两路几何不一致；出字镜像按帧名取树节点同名末者胜→改单实例无效，须改全部同名模板节点＋接 SharedTextMeasurer）——产品码零回改。登记面＝docs/evidence/e0339.md 新档（事实①–⑤＋勘正表六行＋契约 C1–C5＋验收向量表＋未决四项＋消费注记一）＋EVIDENCE.md（索引行 E-0339＋计数 336→337＋E-0224/E-0275 两行增补 token）＋tr-font.md（范围行＋可写刀行＋前沿行三处）＋台账本节（LF 追加）＋任务记录 .zcode/plans/menu-popup-titlex-20261211.md＋探针＋摘要。号位＝开工实读台账末节 R182（MENU-EV16 d66eb8f6 已落库）顺延实取 R183。沿留移交＝原点像素落位取整（设备带归一 FUN_6f0e2da0 带既留；非整数倍视口差）／帧尺度≠1 产品建模／直接出字站逐站未核〔HUD/runtime 直发/展开项/editbox——展开项=CListBoxItem 零内缩写方维持，带属性 HUD 域 FDF 归对局线〕／运行期像素一致性归用户目测。文件域＝源码七件＋测试四件＋证据五件＋轨道档＋台账＋任务记录；共享索引 TRACKS.md 总览行不在文件域（R180 先例）；他窗在途件（cornerseq/maplist/editbox/e0231/e0250/e0267/e0325/battle 台账/wsim-ev5 记录/ws16 系列/loadchain-accept×2/menu-lobby-textx）零触碰零卷入；零 dist/.local 入仓面（探索脚本 .local/popup-title-x/ 不入仓）；全量未跑（多窗口令 2026-12-05）

## R184：2026-12-11，POPUP-BGX 展开菜单背板对版窗——「下拉出现的 options 的背景与原版对不上」定因＝展开浮层从 MENU 节点直读 Backdrop*（面属性在 ControlBackdrop 子帧上恒缺席）＝实心深色错面；改接 ControlBackdrop 面帧＋emit_backdrop 单源（纯消费零新 E-ID、零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe 487622df…/Game.dll e04d1716…；开工 HEAD＝R183 收刀 d9ffdff7）

①定因（查库先行命中 E-0315 事实④＋E-0223②③④ 与 2026-12-01 勘误增补＋E-0255 def 写域＋E-0209 点名子帧机制；语料直读＝E-0130 基线 StandardTemplates.fdf〔文件锚 sha256 5abcba7a…3d73a＝E-0334 A2〕）：展开菜单背景面＝CMenu 节点 `ControlBackdrop` 指向的**子 BACKDROP 帧**＝`StandardPopupMenuMenuBackdropTemplate` INHERITS `StandardBorderedButtonBackdropTemplate`（`BackdropTileBackground`＋`BackdropBackground "UI\Widgets\Glues\GlueScreen-Button1-BackdropBackground.blp"`＋`CornerFlags "UL|UR|BL|BR|T|L|B|R"`＋`CornerSize 0.016`＋`BackgroundSize 0.032`＋`Insets 0.004×4`＋`EdgeFile "UI\Widgets\Glues\GlueScreen-Button1-BorderedBackdropBorder.blp"`）——面属性全在 ControlBackdrop 子帧上；旧 `options_widgets` 从 MENU 节点直读 `BackdropBackground/BackdropEdgeFile/BackdropCornerSize` 恒缺席 ⇒ walk 旧承载画「无面实心深色 [0.08,0.08,0.12,0.94]」整贴，有面支也是「整贴拉伸 UV 0..1」，均非 E-0223②③④ 定谳形（背景片 Tile/Insets＋边框九宫）。②修＝`OpenPopupOverlay` 撤 `backdrop_tex/edge_tex/corner_px` 三字段改携 **`backdrop_frame: Option<String>`**（ControlBackdrop 子帧名）＋`options_widgets` 解析链＝MENU 节点 `ControlBackdrop` 名＋走查侧 `LayoutSolver::node_of_name`（新增 FDF 名直查定义树节点访问器）按名解析（同名模板实例共享同一继承面）→ **`FrameWalker::emit_backdrop` 单源发射**（背景片几何=帧矩形∩Insets 四向 0.004×scale、UV=Tile 平铺倍数 BackgroundSize 0.032、边框九宫 CornerSize 0.016 分轴厚度 EdgeFile repeat 八片；`None`=宿主无 ControlBackdrop 不画＝原版无背景面）；菜单/逐项几何（E-0315④ CMenu::Layout）不动。③验证（定向；全量未跑〔多窗口令 2026-12-05〕；.local/run_test_temp.sh 隔离通道实际输出 --features render,fontraster）＝触及四套 menu_options_widgets_e0315 **7/7**（新 T7 `t7_popup_menu_backdrop_face_resolution_and_emission`＝语料锚逐值＋MENU 节点无 BackdropBackground 回归钉＋叠层携面帧名＋背景片＝菜单矩形四向内缩 0.004 精确矩形恰一片/平铺 UV>1＋菜单矩形内边框八角片＋旧实心整贴废止）/menu_popup_items_e0334 5/5/menu_text_origin_e0339 6/6/menu_text_emission_e0315 8/8＋同域回归 20 套（7/5/8/5/2/9/11/5/7/4/4/7/11/21/4/7/4/5/3/7）＝**24 套 162/0**＋触及六件 rustfmt 幂等＋行尾守恒（CRLF 件盘面检出形；menu_popup_items_e0334 rustfmt 翻 LF 已复原）＋cargo check -p war3 --features render,fontraster EXIT=0 零本窗告警。班中实录＝T7 两红均测试自身钉值过严（自检红先核自己的钉值；产品码零回改）：①背景贴图全局计数未圈定——同一 BackdropBackground 也挂可见下拉按钮 `StandardButtonBackdropTemplate` 绑定面（语料同背景仅边文件不同 BackdropBorder≠BorderedBackdropBorder）；②圈定菜单矩形后仍双片——菜单矩形与 `ResolutionBackdrop` 按钮背板盒重叠，改按「帧矩形四向内缩 0.004 精确矩形」判归属恰一片；另补丁两度未命中＝CRLF 文件用 \n 锚点（newline="" 读入保留 \r\n）——统一「读入归一 LF→替换→写回 CRLF」配方。登记面＝e0315.md 消费注记十一（纯 LF 追加）＋e0223.md 消费注记（CRLF 追加）＋tr-prefs.md 前沿行＋台账本节（纯 LF 追加）＋任务记录 .zcode/plans/menu-popup-bgx-20261211.md；EVIDENCE.md/TRACKS.md 不在文件域（无新 E-ID 无勘误 token；R180 先例）。号位＝实读台账末节 R183（本窗前刀 d9ffdff7）顺延取 R184。文件域＝源码四件（frameui/layout.rs＋frameui/widgets.rs＋frameui/walk.rs＋menuflow/options_widgets.rs）＋测试两件（menu_options_widgets_e0315.rs＋menu_popup_items_e0334.rs）＋证据两件（e0315.md＋e0223.md）＋轨道档＋台账＋任务记录；他窗在途件（cornerseq/maplist/editbox/e0231/e0250/e0267/e0325/battle 台账/wsim-ev5 记录/blight_core/geom_region/dispatch48/rebuild_flush/ws16 系列未跟踪件/loadchain-accept×2/menu-lobby-textx）零触碰零卷入；零 dist/.local 入仓面（探索脚本与 FDF 转储 .local/popup-title-x/ 不入仓）；全量未跑（多窗口令 2026-12-05）。沿留＝无（旧三字段工程承载撤除即原版形；E-0223 既档沿留不涉本面）；验收＝用户重开菜单展开下拉目测背景（平铺底纹＋九宫边，本机运行归用户）
## R185：2026-12-11，LAN-START-W 局域网开始游戏世界交接补承消费刀——「点开始游戏不进游戏界面」定因＝屏 11 StartGame 臂（(11,0)）缺 play_handoff（世界交接第二生产调用点，载图验收窗任务档沿留「记录不验收（非本地地图入口）」）；本刀补承＝同 Skirmish Play 形置交接（纯消费零新 E-ID、零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe 487622df…/Game.dll e04d1716…；开工 HEAD＝e65d479b）

①定因（查库先行全在档字节级）：(11,0) 臂既有三步＝switch_with_audio(1)＋loading_request_chain（E-0338 G2 登记＋布防）＋LOAD-REQUEST 行，缺第四步 play_handoff＝菜单相位终止门（window.rs 出口门/menuflow.rs feed_script_inputs 门）永不满足→世界相位不启动→用户停装载屏；grep play_handoff 生产侧置位点全仓原仅 Skirmish Play 臂一处（runtime.rs:1911；测试面 take() 不计）；沿留凭据＝.zcode/plans/loadchain-accept-20261210.md「第二生产调用点 LAN StartGame 臂（(11,0)）记录不验收（非本地地图入口）」。②修＝(11,0) 臂 LOAD-REQUEST 行后补交接（Skirmish Play 臂同形：E-0229 面2⑧ 启动体尾=世界启动面产品承载＋E-0338 G3 执行链全景③段交接同链）：门=chat.return_screen!=10（新对局域创房源 LMCreate (9,0) open_hosted=8；LMLoad 读档源=10 走读档局装载链 FUN_6f2d8880 族未建模〔屏 1 切入臂注记〕不交接不终止——工程承载声明登记不越证，return_screen 双臂分立值在档）∧map_path Some（防御支；LMCreate 空选已被 (9,0) NETERROR_NOMAPSELECTED 弹窗门拦）→play_handoff{PlayRequest{map_path=大厅地图, flags=PLAY_REQUEST_GATE_BIT}, adv_flags=创房旗标}＋PLAY-REQUEST-REGISTERED source=lan-chatroom-start 行；菜单相位终止→组合根 game_client 消费 from_play_request 进世界相位。③测试＝lib e2e e2e_t5_chatroom_chat_echo_start_and_escape 尾增三断言（真点击链 CreateButton→PlayButton→StartGameButton 后：handoff 在案／gate_bit()／路径=选中地图非存档）。④验证（定向；全量未跑〔多窗口令 2026-12-05〕；主树 cargo check -p war3 --lib EXIT=0 三告警全既有/他窗域〔prmaps_patrol erefs＝R228 既有件＋tabnav EDITBOX_TAB_NEXT/editbox_next_target 两枚＝焦点窗在途重构余留〕；隔离树 D:/Temp/war3rs-iso-lanstart＝git archive HEAD e65d479b＋仅本刀两件叠加＋独立 target＋testdata Junction——共享树 lib test 目标被他窗在途半成品 focus5_tests.rs 未跟踪件编译红挡〔String 整数索引 E0277×4，非本刀域零代修〕）：lib menuflow:: 126/126（lan 全模块＋焦点线既有面全绿）＋e2e_t5 1/1＋e0338_entry_skirmish_play_loadchain_acceptance 1/1（Skirmish 交接面回归）＋集成四套 loadchain_e0338 10/10、menu_lan_e0325 8/8、menu_lmcreate_widgets_e0325 7/7、menu_skirmish_deep_e0321 4/4；rustfmt 幂等（runtime.rs blob --check 零 diff；lan.rs 主树已格式化 RECHECK=0，fmt 后 e2e_t5＋e0338_entry 复跑仍绿）。⑤班中实录（自检红先核方法与他窗在途，本刀码零红）：红1＝共享树 lib test 编译红＝他窗未跟踪 focus5_tests.rs（非本刀域）；红2＝隔离树 5 字节钉红＝git archive autocrlf smudge 摘要 LF→CRLF（11,981→12,125＝+144 恰行数；HEAD 摘要 11,981 B 与钉值全等＝HEAD 零红）——配方面 -c core.autocrlf=false 重抽 evidence/ 即愈；红3＝隔离树 lmcreate t0 红＝测试内嵌 git show HEAD: 需 .git——iso git 基线提交即愈；红4＝rustfmt 一处链式折行（本刀测试行）已格式化。⑥提交＝runtime.rs 走 HEAD blob 手术（HEAD bytes 280,733＋仅本刀臂切片 CRLF 原样拼接＝blob 282,784 +2051B；断言锚唯一＋本刀标记恰 1＋他窗在途特征串 focus_frame/current_focus_frame/defocus_all 零混入＋blob↔工作树臂区段逐字节一致；脚本 .local/lanstart-w/make_runtime_blob.py），PATH=BLOBFILE 通道提交，其余件普通路径；提交前 sentinel --fix。⑦登记面＝e0323.md 消费注记二（纯 LF 追加 9 行）＋e0338.md 消费注记（纯 LF 追加 5 行）＋tr-prefs.md 前沿行（1:1 替换）＋台账本节（纯 LF 追加）＋任务记录 .zcode/plans/lanstart-handoff-20261211.md（新件纯 LF）；EVIDENCE.md/TRACKS.md 不在文件域（无新 E-ID 无勘误 token；R183/R184 先例）。号位＝实读台账末节 R184（9358918f 已落库）顺延实取 R185；班中零并行落库。文件域＝源码两件（runtime.rs blob 手术＋lan.rs 测试尾三断言）＋证据两件＋轨道档＋台账＋任务记录；他窗在途件（assemble/cornerseq/maplist/tabnav/editbox/focus4_tests/focus5_tests/zz_dump_tabring 等焦点线与在途面）零触碰零卷入；零 dist/.local 入仓面（blob 手术脚本与隔离树 .local/lanstart-w/ 不入仓）。⑧沿留移交＝LMLoad 读档源开始游戏（读档局装载链 FUN_6f2d8880 族建模后接交接）／客机（joined multiplayer=true my_pid!=1）点开始行为门（现行臂不区分 host/client——host_start_game 无条件 multi 支既有，交接同形随行；客户端侧 gating 归 E-0325 域）／装载屏逐帧预算泵与真实装载会话耦合（menuflow 档头既有沿留）／原版一致性验收＝用户完整包 game_client 实测创建游戏→开始游戏→游戏界面（本机运行归用户；菜单预览包不接世界相位=设计定位，点开始游戏后登记交接即退出，不出现游戏界面）。

## R186（2026-12-11，MENU-FOCUS5-W 菜单线纯消费写码窗——R182 增补十（MENU-EV16）「产品接线提示」三面清账＝环构建五路模型落码＋按钮焦点面落码＋Shift 销案核转；零 REA job 零新 E-ID 零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）

- **号位与基点**：开工实读台账末节 R182 备号 R183；班中三次被落号（R183 POPUP-TITLE-X/R184 POPUP-BGX/R185 LAN-START-W）——本窗让号顺延实取 **R186**（R185 LAN-START-W 班中落库 runtime.rs HEAD blob 手术：收刀核 `git diff HEAD -- runtime.rs` 恰四 hunk 全为焦点域增量、其交接块工作树在场零回退＝零卷入核毕；基点 HEAD `2f304abf`）。零 REA job（查库命中即引：E-0325 增补十事实㉟–㊴＋沿留带/E-0061 移交全模型/增补九事实㉜㉞/E-0069/E-0102/E-0094 两域不混用/R177–R181 台账）。
- **对账判定**：产品焦点面现状＝R179 `tab_handover_editbox`（三行编辑框出发表＋移交零焦点写）＋R177/R178 舞步 blur 承载＝R182 接线提示三面差距域。语料机械提取（仓内 `fdf::parse` 同源探针跑毕即删）：menuflow 屏域 12 档 TabFocusNext **50 对**全量脱出、每屏裸名零冲突；**表序勘正＝语料声明序**（屏 4 CancelPanel 行先于 MainPanel 链、屏 8 Create 行先于 Load 行＝套件 T1 逐屏机械对合钉死）；**屏 4 环形勘正＝11 对闭链＝11 帧**（旧注「十二帧」＝R179 期记法勘正面，focus4 T3 banner/注记＋tabnav 注记同面修）。
- **落码面①（环构建五路模型＝事实㉟㊱）**：`tabnav.rs` 整形重写＝新 `TAB_RING_EDGES` 50 对声明环边全表（语料机械钉值；屏 2/3/5/8 开链分支形、屏 6/10/11/13/14 声明全环、屏 4 十一帧全环、屏 12 双环段含编辑框）＋`ring_next`/`ring_is_member`/`walk_declared_ring`（c8c0 步进序纯核＋9cb0「回起点」终止对合；闭链返回序含首元不含重复尾元）——五路逐路判定：路②apply 注册记录解析＝表消费／路③TabFocusPush＝声明面维持（TAB_FOCUS_PUSH_HOSTS R179 原样）／路④拆除登记不造＋环首搬移支＝R178 初始激活承载＋walk 纯核钉／路①slot55 默认环边（沿留4）与路⑤快捷键注册支＝登记不造。`runtime.rs` `tab_handover_editbox` 升级 **`tab_ring_step`**＝当前聚焦帧（编辑框∨按钮槽）在环按声明出边移交（目标编辑框＝聚焦写＝**环回边承载**〔屏 11 `CancelButton→ChatEditBox`／屏 4 `ProfileButton→NewProfileEditBox`＝R179「环回边不可承载」登记闭合〕；目标按钮＝槽接受）／环外帧与声明开链端＝自拒零焦点写（事实㉞ 查不得臂对合；开链端闭合边＝默认环边沿留4 不造）／无聚焦承载＝落既有臂维持。
- **落码面②（按钮焦点面＝事实㊳）**：`MenuRuntime::focus_frame` 按钮焦点槽（域A `+0x1d4` bit1 承载）＋`current_focus_frame` 双域解析（全局单焦点槽 `DAT_6fbb9d98` 对合＝同屏至多一承载位）＋`defocus_all`（槽44 清位对合单点）＋`accept_ring_target`（槽43 试接接受对合）＋`mouse.rs` **`dance_control_focus`** 舞步 accept 侧单点（屏 3/4/8 既落 blur＋三类外槽接受；屏 11 主区按钮支新承载＝blur＋槽接受；三类 kind∈{SLIDER,SCROLLBAR,TEXTAREA}＝改派路承载维持：屏 3 Slider 查得支 blur 对合槽不写〔R181〕、屏 11 三类查不得零写〔R174〕）。纯核＝`button_state_index`（slot66 外态 0x67/0x66＋内态 0x65/0x64 全支转录；内态余支未钉＝None 不猜）＋`auto_unfocus_on_disable`（vt+0xf0 基体门三支；`FUN_6f0be360(this,1)==0`＝使能位现值清读法〔D9 内态 0x65 禁用同位对合推定；位语义名沿留〕）＝**登记不接线**（0x64..0x67 纹理槽位名＝沿留3；自动失焦门无活使能状态机＝接线入口登记）；0x40090068 fire＝契约注记（观察者未登记）。
- **落码面③（Shift 销案核转＝事实㊴）**：`feed_face` Tab 臂门 `!r.shift` 位**移除**（FDF 域 Tab 臂无 Shift 判定——聚焦承载 Shift+Tab 同臂同移交/自拒；focus4 T7 换面「Shift+Tab≡Tab」＋focus5 T15 钉）；`!r.ctrl && !r.alt` 两支＝两域互斥门工程声明维持（跨域关系未取证域，R178 先例）；E-0094 win32 域 Shift=backward 另一域不混用维持＝产品无反向遍历臂 R179「不造」对合维持成立（销案核转）。屏 3 GamePortEditBox Tab＝「落 E-0094 步进」改「查不得自拒零焦点写」（事实㉞ 对合；T8 断言焦点保持不变＋按钮槽零写断言）。
- **套件**：新集成套件 `menu_tabring_e0325` **6 测**（T0 摘要 sha256/52 PASS/事实锚＋T1 表↔语料逐屏全表机械对合 50 对＋T2 编辑框行视图子集＋T3 walk 七向量〔11/4/8/3×2/10/12/5〕＋T4 选择器/失焦门九向量＋T5 Push 宿主对合）；新 lib 测试模 `menuflow/mouse/focus5_tests.rs` **5 测**（T12 证据身份钉＋T13 屏 11 三步全环走查＝R179 回边登记闭合＋T14 屏 8 五帧开链＋链端自拒＋T15 Shift+Tab≡Tab/Ctrl+Tab 互斥门＋T16 舞步 accept＝CancelButton click 槽接受）；focus4_tests T5–T8 承载注记升级（T5 槽接受断言/T6 二次 Tab 环步进面/T7 Shift 换面/T8 自拒注记）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`menu_tabring_e0325` 6/6（默认＋fontraster 双档）／lib `menuflow::` 默认档 **131/131**（R181 基数 126＋5 账合）／fontraster 档 **138/138**／lib `menuflow::mouse::` fontraster 42/42／外部十一套件（chat_hist 12／lan 8／lan_ingame 5／lan_subscreen 19／lmcreate 6／options_widgets 7／teamsetup 6／editbox_caret 8／scrollbar_e0325h 6／scrollbar_ev12 7／input_scrollbar 4）全绿／`cargo check -p war3 --features render,fontraster --lib --bin menu_preview` EXIT=0（1 告警＝HEAD 基线 erefs 零新警）。触及七件 rustfmt 幂等＋行尾守恒（tabnav/focus4/focus5/tabring 纯 LF；runtime/mouse/assemble 纯 CRLF 守恒——**runtime.rs rustfmt 重写翻 LF＝坑族第二起，wstage-eol-guard 配方复原**〔LF→CRLF 全量重写后 --check 幂等〕）。班中修正实录（自检红先核自己钉值）＝T1 首跑红表序未按语料声明序（屏 4/屏 8 行序重排后对合）＋sha256 消息排程笔误（w[i] 式多加 w[i-15] 项）对照既有套件正身修正＋walk 期望勘正（闭链 11 元素）＋tabnav 表内 `///` 注记落表达式内＝unused_doc_comment 改普通注释。
- **账目**：`docs/evidence/e0325.md` 消费注记十一（纯 LF 958→970 loneLF 追加守恒）＋台账本节＋任务记录 `.zcode/plans/menu-focus5-w-20261211.md`（新件纯 LF）＋触及七件（tabnav.rs/runtime.rs/mouse.rs/assemble.rs/focus4_tests.rs/focus5_tests.rs 新/menu_tabring_e0325.rs 新）。EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域（索引 token 与轨道行归收班窗，R168/R174/R178/R180/R184/R185 先例）；零 render/atlas 系（用户窗在途 M 避让）、零 fdf/fields 与 font 系（用户窗在途 M 避让）、零 render/lightning、零 world_events/tick/world_sim_sub、零 lan.rs/campaign 系、零 evidence/ 证据档（e0325m 探针＝他窗在途件零触碰零卷入）、零 dist/.local 入仓面（语料提取探针 zz_dump_tabring.rs 跑毕即删）、零 menu_resolution_*、零两份 loadchain-accept 任务记录、零 menu-lobby-textx 任务记录；他窗在途件（cornerseq.rs/maplist.rs＝外部菜单窗、render/frameui/editbox.rs＝用户窗）零触碰零卷入。
- **沿留移交**：slot55 默认环边逐屏帧名（沿留4 原样＝开链端闭合边不造）／环走查激活谓词 `(+0xb0)&3==0`（产品全环可激活承载）／0x40090068 观察者域／slot66 0x64..0x67 纹理槽位名与位语义名（沿留3＝焦点可见效应不接线）／三类改派路查得臂落点帧身份（R181 沿留维持）／屏 12 SaveReplay 环编辑框成员（屏 12 无焦点承载域）／ctrl/alt 两域互斥门（跨域关系未取证域）／自动失焦门接线入口（按钮使能状态机建模后消费）／屏 9/10 Default 帧按钮初始激活焦点面（无承载域维持登记）。
## R187：2026-12-11，MENU-EV17 菜单线纯取证窗——E-0325 增补十一：增补十沿留六项全清账（①+0xb0 位级语义名定谳＝位0 自隐藏/位1 父隐藏继承＋E-0059 极性勘正候选／②双端容器哨兵={+0=0,+4=自指锚,+8=~自指锚}锚头自哨兵＋RTTI 实名 TSExplicitList/TSHashTable<USHORTCUTREGNODE>／③slot66 四态名集 Hilighted/Disabled/Up/Down＋位名焦点资格 bit0·激活显示 bit1＋EV16 外态读法勘正候选／④d040 宿主 35/12 复现＋七 vtable slot55 RTTI 名＋CCampaignMenu=屏7 对合＋EV16 两处宿主勘正候选／⑤四体转录 ae00=摘除原语·c130=哈希查找·d7d0=双段清空·95cb0=帧创建助手／⑥push 0x23c=alloc 尺寸 572B＋屏带 CListBoxWar3 vs 对局带 CLeaderBoard/CMultiBoard ctor 异族＝同族推定证伪＋「0xae 字节」勘正候选；零 REA job 零 crates/ 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读）

- **号位与基点**：台账末节实读 R182（MENU-EV16）顺延预取 R183；班中他窗四窗先落库（R183 POPUP-TITLE-X／R184 POPUP-BGX／R185 LAN-START-W／R186 MENU-FOCUS5-W）＝号位顺延，落库前实读台账末节 R186 改认领 **R187**（先落保号惯例）。基准身份动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。**零 REA job**（查库命中即引：E-0059 帧字段图/E-0021 CLayer ctor/E-0177 极性/E-0169 四原语·位表·增补②/E-0074 三线/E-0163 Hilighted 表·登记体/E-0243 bindtables/E-0333 vt/E-0061 焦点全模型/E-0233 请求形/E-0101 node[3]/e0325l 全档）——零桥 capstone＋byte-scan＋全域普查闭合。
- **入档件**：探针 `evidence/parsers/probe_e0325m_focusres_ev.py`（722 行，sha256 `1330a4a8…79a6d3`，复用 e0325e/j/l 基建单源 Dis/PE/Report·host_of·e8_callers·ops_at·body_calls·write_station_scan）→摘要 `evidence/summaries/e0325m-focusres-ev.txt`（**129 PASS / 0 FAIL / 0 SKIP**，39,366 B，sha256 `8b23db2f…90e54`，`--write`/`--check` 双跑逐字节同；纯 Game.dll 零 MPQ 档）。
- **面①定谳（事实㊵）**：+0xb0 位0=自隐藏位（slot52=`0x6f09a320` 隐=`or eax,1`／slot53=`0x6f09d450` 显=`and eax,~1`；E-0177 槽52=隐/槽53=显极性＋slot52/53 子链传播逻辑＋FUN_6f09aa40 可见族查询三重锁定＝**E-0059「位0 可见」极性勘正候选**）；位1=父隐藏继承位（三写方：d2b0 attach 规则 child.bit1=((parent.&3!=0))*2〔源测 0x6f09d30d＋xor 0x6f09d331〕/d3a0 显式 setter〔0x6f09d3b1〕/6f099610 子链重写器〔0x6f099637＋test al,3 状态变门递归〕）；CLayer ctor 初始化窗＝清 0/1/4/5＋力置 2/3(0xC)→写 0x6f0971b9→d2b0(child,父,1,1)（E-0021 对合）；位4 键盘焦点上下位＝清 3 站＋置 2 站（**FUN_6f0998e0=无序言帧式函数起点**＝host_of 启发边界实录）；位2 xor 站 0x6f0a21c2/222c＝EV16「xor 值变形」定名＝slot46 边界/相交有效；读站普查＝133 test/cmp（mask3 恰 98）；EV16 容器归属勘正候选两处（0x6f09b991→0x6f09b8e0／0x6f09bb16→0x6f09ba80）。
- **面②定谳（事实㊶）**：容器=栈上三 dword 头 {+0=0, +4=自指锚(&+4), +8=~自指锚}（FUN_6f0909c0 站 0x6f0909ff-1b）＝**锚头自哨兵双端链**（apply 插入段全转录：alloc 0x14B `(0x14,'.?AUTABCHAINNODE@@',-2,8)`→{+0=0,+4=0}→失败支 edx=&[arg3+4]→splice node+0=[arg3+4]/node+4=[旧端+4]/[旧端+4]=new→[arg3+4]=new 0x6f092bd3；**首插旧端=锚自身→[锚+4]=[arg3+8]=head 写**）；消费首端=[arg3+8]（0x6f091431）终止 jle＝负 ~锚 编码（E-0163 同族）；**RTTI 实名正面证实**＝`.?AUSHORTCUTREGNODE@@`＋TSExplicitList/TSHashTable<USHORTCUTREGNODE,HASHKEY_NONE>＝沿留2「TSHashTable<USHORTCUTREGNODE>」标签在档成立。
- **面③定谳（事实㊷）**：0x6f0aadd0 全体（0xb1B）＝外态 0x66(Up) 默认／0x67(Down)=bit2∧~bit9〔**EV16 外态读法勘正候选**：bit2 清×bit9 清象限=0x66〕／内态 0x65(Disabled)=bit0 清／0x64(Hilighted)=bit1∧bit4∧域B bit0→6f186590 取样 count 1|2（E-0233 请求形）；位名＝域A bit0 **焦点资格位**（E-0074 三线维持）＋bit1 **激活·持焦显示位**（slot43 接受路 push 2→be2d0 置／slot44=0x6f0befa0 push 2→bf2f0 清——字节坐实＝EV16 转录复验；「焦点位（bit1）」措辞精化候选）；cca0 焦点移交全体（守卫 9d9c→旧 vt+0xb0→候选 vt+0xac→全局槽 9d98 置 esi|0）＋befd0 三门＋auto-defocus 0x6f0beff4＋0x40090068 fire＋slot66 尾复验；**0x64..0x67 名集={Hilighted, Disabled, Up, Down}**（0x6f95cbc0 表 E-0163 复验→FUN_6f0bf210；**新表 0x6f95b2f0 {Up→0x66,Down→0x67}→FUN_6f0aad60＝按钮四态注册体**＝bf210＋直走 {名指针,值} 逐条 6f18e490 intern；第三表 0x6f95b848 {Checked,Unchecked,Depressed}→0x6f0ac630 CheckBox 域）；vt 锚 slot66=0x6f0aadd0∈0x6f95b318（E-0333 对合）＋0x6f975d40/0x6f9922fc 两表同槽沿留。
- **面④定谳（事实㊸）**：d040 callers 恰 35/恰 12 宿主复现；**七 vtable slot55 RTTI 名**＝CBattleNetChatPanel 3（0x6f2b8519/852a/853b）/CBattleNetClanInviteDialog 2/CBattleNetCustomJoinPanel 4/CBattleNetStandardPanel 2/**CCampaignMenu 2（=屏7 E-0243 vt 0x6f982ca0 精确对合）**/CLoadingPlayerSlot 2/CSinglePlayerMenu 9＋CGameChatroom 2＋CLocalMultiplayerJoin 4＝35；LAN 三锚 vtable RTTI 复验；**EV16 宿主归属勘正候选两处**＝「LMCreate 窻」站 0x6f2bdd26/37 实宿主=CLoadingPlayerSlot(0x6f2bda00)／「LMLoad 窻」站 0x6f2be23d/24e 实宿主=CLocalMultiplayerJoin(0x6f2bdd90)（0x6f2bda90/0x6f2be0e0 零 d040 站）；解析站宿主=0x6f0913d0（55 8B EC 真起点＝**FUN_6f091430 体内入口勘正候选**，站 0x6f091478 归属不变）；两 helper＝0x6f2e60d0（3 站共享环构建器←CBattleNetCustomFilterDialog slot25）/0x6f38cd80（1 站←0x6f38cfa0→0x6f226580→0x6f1f2xxx 带三站；类名静态不可定谳登记面）。
- **面⑤定谳（事实㊹）**：FUN_6f09ae00（170B）=**多结构摘除原语**（key 选择→哈希算术 unlink×2 段＋零化；callers 恰 2=0x6f09d1e8/d209∈d040 支3；「环插入助手」标签精化候选）/FUN_6f09c130（56B）=**id 数组哈希查找器**（mask [esi+0x24] −1 门/桶基 [esi+0x1c] stride 12/链走 cmp key；唯一 caller∈c760＝E-0061 双索引查找侧）/FUN_6f09d7d0（121B）=**双端容器双段清空器**（callers 恰 2∈c760+de10 注销体）/FUN_6f095cb0（1334B）=帧创建助手机制面（0x6f095d4d call 090750 第四 caller 复验；call inventory 全列摘要）。
- **面⑥定谳（事实㊺）**：`push 0x23c` 恰 7 站复现（byte-scan）＝**0x23c=alloc 第一参=尺寸 572B**（0x6f120628 池）；屏带样例 ctor=FUN_6f288a90（0x6f2a3026；名串 glue\CListBoxWar3.h；vtable 0x6f976390 RTTI .?AVCListBoxWar3@@＝E-0169 对合）；**对局带同族推定证伪**＝站1 ctor=FUN_6f381fc0（名串 UI/CLeaderBoard.cpp）/站2 ctor=FUN_6f3bf420（名串 CMultiBoard.cpp）——同池同尺寸 ctor 异族；**「0xae 字节」读法勘正候选**＝0xae=alloc 第三参非尺寸（第三参屏带 0xae/对局带 0x272/0x3b3 语义沿留）。
- **账目**：`docs/evidence/e0325.md` 增补十一（纯 LF 970→1032 loneLF 追加守恒；班中截断事故一起＝write TypeError 截断，按 HEAD blob 真身重建配方复原并核 CR=0/1032 loneLF/增补十一 972 行接续消费注记十一完好）＋台账本节（纯 LF 追加守恒）＋任务记录 `.zcode/plans/menu-ev17-20261211.md`（新件纯 LF）＋evidence/parsers/＋evidence/summaries/ 各一件。EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域（索引 token 与轨道行归收班窗，R168/R174/R178/R180/R186 先例；`evidence_index_format` 无需跑——索引表未动）。零 crates/、零 render/、零 world 系、零 fdf/、零 font 系、零 glue/、零 dist/.local 入仓面（探针分块/追加脚本/重建工作区 `.local/menu-ev17/` 不入仓）、零 menu_resolution_*、零两份 loadchain-accept 任务记录、零 menu-lobby-textx 任务记录。他窗在途件（menuflow/render atlas-text 系/fdf-font 系 M＝外部窗、e0339 系新件＝对局窗在途）零触碰零卷入。全量未跑（多窗口令 2026-12-05；纯取证窗零测试面）。
- **沿留移交**＝增补十一沿留六项（slot52/53/d450/d3a0/6f099610 直接 caller 全谱定性／alloc 第三参·第四参 Storm 侧签名语义／FUN_6f095cb0 逐句／BN 四类 slot55 逐屏 `[esi+off]` 字段名表／0x6f975d40·0x6f9922fc slot66 表类身份／域B bit9 FDF 旗标字 +0x18c 位级映射闭环）＋勘正候选六件归属窗裁。产品接线提示＝写码窗消费面：①+0xb0 可见族门模型（位0 自隐藏/位1 父隐藏继承＝slot52/53 Show/Hide 承载＋9cb0 激活谓词对合）②slot66 四态索引（Up/Down/Hilighted/Disabled＝按钮纹理态承载）③双端容器哨兵形（锚头自哨兵＋负锚终止＝TabFocusNext 注册链承载）④d040 宿主屏名表（BN 四类=屏带身份＋屏7 对合）。

## R188：2026-12-11，LMLOAD-EV 读档局装载链纯取证窗——E-0338 增补 LMLOAD-EV＝四址填充克隆族＋续臂三体＋LAN 读档局入口直调形＋StartGame 臂收口＋存档局支全支＋return_screen=10 来源消费（零 crates/ 触碰、零视觉判读；1 REA job 零 isError；基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）

- **号位与基点**：开工实读台账末节 R185（bb341266）顺延预取 R186；班中 R186（cc3c6a1f）与 R187（e7e4bd70 MENU-EV17）先后落库——落库前实读台账末节 R187 已落库，顺延实取 **R188**（无跳号）。基点 HEAD `e7e4bd70`。目标复核＝War3.exe `487622df…`／Game.dll `e04d1716…` certutil 一致＋探针 G0 钉。
- **查库命中即引**＝E-0338（G1–G4/EV2②/EV3② 键域＋嵌入式记录）/E-0271②＋增补/E-0229⑤⑥⑦/E-0126⑥⑦/E-0125 摘要（e0125.md＝误写复本异常在档，真身=e0125-joinchat.txt）/E-0325②③④⑤/E-0214①/e0286 增补四/E-0287 消费注记二 item6/E-0076·E-0060/E-0329③/E-0102；在库 raw 复读 e102b/e123a/e126a/e124a/e0338a/e126b——零重复取证。
- **REA**＝1 job `evidence/jobs/e0338e-lmload-bodies.json`（`3e9d835a…`，21 调用＝open_binary＋batch_decompile 12 体＋procedure_callers×9，桥热零 isError）→raw `evidence/raw/out-20261211051404-e0338e-lmload-bodies-mxyd.json`（`b744d058…1fa94`）；零桥探针 `evidence/parsers/probe_e0338ev4_lmload_ev.py`（`a83ea106…`，脚手架 probe_e0250e_cells.Img）**110/110 PASS**→摘要 `evidence/summaries/e0338ev4-lmload-ev.txt`（`226a1d8e…5658c`，--write/--check 双跑逐字节一致，纯 LF）。
- **面①（四址填充克隆族）**：装载请求填充体恰四址 {FUN_6f2d8790=LoadSaved 屏 14 case0／FUN_6f2d8880=MM case5·case6／FUN_6f2d8970=Skirmish Play case11／FUN_6f2d8a60=ViewReplay 屏 13 case0}，入口 **0xF0 步进**；体（至终端 ret 0x24）96 条指令流 delta 归一后**恰一差＝尾通知 `mov edx,<送达码>`** {3, 0x14, 0xd, 4}＝屏 slot3 case 号（3→LS case3／0xd→Skirmish case0xd／0x14→MM case0x14＝EV3② 链／4→VR case4）；伪码级先证＝e102b 四体剥名逐字全等；字节级 E8 被调集合跨体全等（n=8，四体同址共享零克隆被调）；尾序字节＝push [记录+0 属主屏回指针]→mov ecx,0x40090064→FUN_6f30eda0→xor edx,edx→mov ecx,'LOOP'→FUN_6f30e610→mov eax,1→ret 0x24（E-0271 增补 LOOP 族四站 6f2d876b/885b/894b/8a3b 即本四体尾站）；返回＝成 1 败 0。
- **面②（续臂三体）**：LS case3=FUN_6f2cb820／VR case4=FUN_6f2cc180／Skirmish case0xd=FUN_6f2cc4b0（96B 透传→FUN_6f2cbe60，唯一 caller=6f2cc4b0）——三体**骨架逐条全等（202 条）**；**四站 `mov edx` 常量差 {LS=4, VR=5, Skirmish=0xe}＝FUN_6f283320 edx 实参**（E-0338 G3-5 mode 域 {0,1,4,5} 对合候选，业务名沿留）；0x200 存档支＝FUN_6f1bb0f0 CSaveGame 构造→FUN_6f22fb40(记录+0x14) 联机 GameSetup 注册（E-0076 槽15）→FUN_6f283320 12 参形(flags=0x200)→成功双注册 FUN_6f30eda0(*记录,0)/(1)；!0x200 支＝9 参形；kind==5/else＝弹窗+拆除族。**勘正候选②＝E-0126 事实⑦「全等」精化为骨架全等＋四站 edx 常量差**。
- **面③（LAN 读档局入口直调形＝勘正候选①）**：屏 10 LMLoad case0=FUN_6f2cd2e0（callers 恰一=LMLoad slot3 0x6f2d22f0）＝LMCreate Play 主路 FUN_6f2cd000（e123a 在库）孪生形——选中名→音频对→**FUN_6f2c5980（新洞登记）**→偏好 0x41 局名→存档会话对象 **[edi+0x168]**→[eax+0x400] 在场门×2（与 FUN_6f282fc0 存档局支同门同域）→**直调 FUN_6f283320(选中名, [会话+0x3e4], 0xc, 0x200 字面, [byte +0x379], [+0x37c], 局名, 0,0,0, [+0x404])**（call 站 0x6f2cd3df push 0x200 字面在案）→败支 vt+0x12c 槽75 IdReg→成支双注册——**不经 FUN_6f2d8880 族**；R185 消费注记/e0287 消费注记二 item6/e0323 消费注记二门句/runtime.rs 注记四处「FUN_6f2d8880 族」表述按字节证据改读（原文不改归归属窗）。
- **面④（StartGame 臂收口＝E-0125 未决① 落地）**：FUN_6f2dc570＝FUN_6f30e890（NONE 哨兵 0x4e4f4e45＋stride 0x304 槽门 {+0x278<3,+0x28c}；usercall ECX=槽＝签名伪影候选 E-0206 先例）＋FUN_6f2821e0 TeamSetup 门→阵容走查（FUN_6f287280=lea eax,[ecx+0x18] 记录组；9 字节步长；[+2]==2 占用／[+4] 队伍／0xc 裁判／混杂位）→FUN_6f2820b0=[ecx+0xc] 门→非法（单占用∨占用−裁判<2∨同队多占用）取串 0x200 弹窗(0,0,0,4,0)→合法支 vt+0x10c(0) 隐面板＋**FUN_6f30d5c0（+0x610 latch 比对→尾跳 0x6f83fa30＝provider-0xe 转发族头 mov ecx,0xe；Ghidra 伪码名 FUN_6f84ed30＝归属伪影登记）＋FUN_6f286d40(0)/FUN_6f286d60(0)（[TeamSetup+0x34]/[+0x38]=0 单存体）**——本臂**零装载请求填充零会话生成零通知**＝create/load 两态不分叉，装载链经会话通道后继。
- **面⑤（存档局支全支）**：FUN_6f282fc0 门 `mov ecx,[ebx+0xa0]`+`test ecx,0x200`（站 0x6f283016/1c）→**FUN_6f2821f0＝mov eax,[0x6fbe5358];ret（存档会话全局 DAT_6fbe5358 定名）**→[ecx+0x3c]==[esi+0x430] 失配直返（站 0x6f2830df）→[esi+0x400] 在场门×4→**movdqu [esi+0x348]/[esi+0x358] 32B 名拷贝**（站 0x6f283105）→FUN_6f051310→[obj+0x48]=[esi+0x3e4]→FUN_6f212450([byte +0x379])→FUN_6f051310(FUN_6f1c62b0())→[obj+0x38]=[esi+0x37c]→FUN_6f1bfba0→FUN_6f76ecd0；常规图支＝装载核 FUN_6f1c60a0＋速度分类复钉。**FUN_6f1bfba0 存档名安装体**＝cmp [ecx+0x400],0 门→lea eax,[ecx+0x424]+FUN_6f0512e0 安装／FUN_6f051310(0) 清→FUN_6f050d00（=jmp FUN_6f0516f0 thunk，Ghidra 伪码名闭合）；callers 恰四含世界启动编排 FUN_6f1c5bb0。FUN_6f2821f0 callers 恰八横贯装载链五主体＋LMJoin Join。
- **面⑥（return_screen=10 来源消费）**：来源＝LMLoad case3 FUN_6f2d4120（callers 恰一=0x6f2d22f0）kind==1 支＝键 0x40090073 注销 push{0,1}→FUN_6f30ecd0(1)→**mov dword [0x6fb69028],0xa（站 0x6f2d41dc）**→FUN_6f2e4410(0xb) 进屏 11；kind==7/0xb 错误支。消费＝FUN_6f2e2790 退房族（E-0126①）←chatroom case1 FUN_6f2c8c90=FUN_6f30d770＋FUN_6f2e4220 退房第一跳（FUN_6f09cca0 焦点＋离场旗清 bit0 [`83 25 e862b66ffe` 短形]＋FUN_6f7c0420×2＋FUN_6f7c0c20(0)＋FUN_6f2efa10（7d 注销）＋音频 0x10）→延迟切屏 case0x10→读 DAT_6fb69028。屏 1 通用切入臂注记核＝启动体 FUN_6f2848d0 SetScreen(1) 两态同体同入口（e0286 增补四），0x200 随请求 flags 走（非启动体参数）。
- **面⑦（产品差距清单，登记不落码）**＝①LAN 读档局装载承载（(10,0) OK 臂补 FUN_6f2cd2e0 直调形＋(11,0) 臂 return_screen==10 支接交接）；②单人 LoadSaved 屏 14 case0 链执行面；③存档局支产品承载（loadchain.rs 结构层已在档、名/路径安装与会话对象字段域未建模）；④CSaveGame/.w3z 世界相位耦合（既有沿留）；⑤新洞 FUN_6f2c5980＋五新站（0x6f2998f0/0x6f2d4740/0x6f2d68b0/0x6f28c6e0/0x6f392990）＋TeamSetup +0x34/+0x38 语义名。勘正候选③＝E-0125 摘要「FUN_6f2dc570 1475B」＝伪码字符数非体长。
- **验证**＝纯取证窗零测试面：探针 110/110＋--write/--check 双跑同哈希；全量未跑（多窗口令 2026-12-05）。零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **账目**＝docs/evidence/e0338.md 增补（LMLOAD-EV）节（纯 LF 追加守恒 513→675 loneLF）＋docs/tracks/tr-glue.md 前沿行（纯 CRLF 二进替换，11 行守恒）＋台账本节（纯 LF HEAD blob 外科，BLOBFILE 通道——盘面 EV17 在途偏离基点→SKIP-WORKTREE-SYNC 保护）＋任务记录 `.zcode/plans/lmload-ev-20261211.md`（新件纯 LF）＋evidence/jobs/raw/parsers/summaries 各一件。EVIDENCE.md/TRACKS.md 不在文件域（无新 E-ID、索引 token 归收班窗；R168/R174/R185 先例）；evidence_index_format 未跑＝索引表未动。
- **沿留移交**＝FUN_6f2c5980 体／StartGame 网络发送族收端（provider 通知后会话通道启动序＝E-0338 cb 域衔接）／FUN_6f283320 12 参形逐参语义名（E-0126 未决⑥沿）／续臂 edx 常量 {4,5,0xe} 业务名／五新站体级／TeamSetup +0x34/+0x38 语义名／0x6f83fa30·FUN_6f83fa50·FUN_6f84ed30 三址关系／E-0338 既有未决 2/3/4/6/7/8 原样。
- **文件域**＝e0338.md＋tr-glue.md＋台账＋任务记录＋evidence 四件（job/raw/probe/summary）；他窗在途件（menuflow cornerseq/maplist M、render editbox M＝外部窗）零触碰零卷入；零 dist/.local 入仓面（探索脚本 .local/lmload-ev/ 不入仓）。
## R189：2026-12-11，MENU-FOCUS6-W 菜单线纯消费写码窗——E-0325 增补十一（MENU-EV17 R187 `e7e4bd70`）三面定谳消费＝+0xb0 可见族位级模型（位0 自隐藏／位1 父隐藏继承＋三写方纯核）＋slot66 四态索引勘正（`0x67` 恰 bit2∧~bit9）＋0x64..0x67 名集/注册体序＋双端容器哨兵链模型＋域A/域B 位名精化；零 REA job 零新 E-ID 零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准身份 docs/EVIDENCE.md 基准表行 9/10 实读核符 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工 HEAD `800964c2`，号位实读台账末节 R188＝顺延实取 R189）

- **对账与取舍**：增补十一六面按「有产品或可机械承载」取三面（事实㊵ 位级名／㊶ 哨兵链／㊷ 状态索引与位名），事实㊸ d040 宿主屏名表（BN 屏族 P3 后置）、㊹ 四体机制面、㊺ 0x23c 池站族（分配器语义）登记不消费。产品现状核对＝可见性守卫 `flags & 3 != 0 → 跳过` **门值与定谳等价**（`&3!=0`＝自隐藏∨父隐藏继承）⇒ 契约升级＋位级断言、**零极性翻转**；`fdf/cframe.rs`「0x40 位父辈继承」属 E-0017 `+0xc` 域旧模型不是 `+0xb0` 位1（`fdf` 系＝用户窗在途 M 避让，零触碰）。
- **落码①（事实㊵）**：新 `render/frameui/visgate_e0325.rs`（位常量 8＋纯核 9＝`visible_family`/`self_hidden`/`parent_hidden`/`attach_inherit_bit1`〔`child.bit1=((parent&3!=0))*2`〕/`set_bit1_explicit`〔d3a0〕/`child_rewrite_arg`〔aa40 取反〕/`rewrite_child_bit1`〔099610 xor-trick〕/`hide_self`〔slot52 隐〕/`show_self`〔slot53 显·短路零写〕＋内部 5 测含 `&3` 全枚举等价）＋`frameui.rs` 工程选型 1 改写（「位极性未在档」→ 定谳；**E-0059「位0 可见」极性勘正候选采纳**＝位0 置即隐藏；`&0x20` 沿原档照录）。
- **落码②（事实㊷ 索引）**：`tabnav.rs` `button_state_index` **外态四象限勘正**（`0x67 ⇔ bit2∧~bit9`；bit2 清×bit9 清＝`0x66`＝增补十旧读法勘正点）＋`BUTTON_TEXTURE_STATE_NAMES`＝`{0x64 Hilighted, 0x65 Disabled, 0x66 Up, 0x67 Down}`＋`BUTTON_STATE_REGISTRATION_ORDER`（`FUN_6f0aad60`＝`bf210` `{Hilighted,Disabled}` 先→`0x6f95b2f0` `{Up,Down}`）＋`CHECKBOX_TEXTURE_STATE_ROWS`（`0x6f95b848`／`FUN_6f0ac630`；同索引空间按类分配，`0x68` 不入按钮集）＋`button_state_name`。**接线评估＝登记不接线**：产品按钮纹理态仅两态名绑定（`control_state_backdrop`）＋CheckBox 高亮子件，四态索引通道未建（纹理槽位名沿留）、名→FDF 属性名字面对应未取证不猜。
- **落码③（事实㊶）**：`ChainLink`＋`AnchoredChainModel`（空链 `{head=~锚, end=自指锚}`／`push_tail` 尾插 splice 逐条转录〔旧端＝锚自身⇒`head` 写〕／`walk` 首端＋`node+4` 步进＋`jle` 负锚终止）⇒ 承载对合＝12 屏逐屏声明序建链走查序＝声明序（产品 `TAB_RING_EDGES` 表承载等价，不建运行期链）。
- **落码④（事实㊷ 位名）**：域A/域B 位名常量 6（bit0 焦点资格位／bit1 激活·持焦显示位／bit2 按下位／bit4 高亮·悬停位／域B 位0 名沿留／bit9 装配链位）＋`auto_unfocus_on_disable` 参数正名（`enabled_now`→`eligible_now`）＋`runtime.rs` 三处文档精化（零行为）。
- **套件**：新 `tests/menu_focusvis_e0325.rs` 5 测（T1 摘要 39,366 B／sha256 `8b23db2f…90e54`／129 PASS／事实㊵–㊺ 标题＋勘正①② 原文；T2 守卫⇔可见族全枚举＋attach/setter/重写/短路/ctor 窗；T3 哨兵链形＋12 屏声明序对合；T4 外态四象限＋V1'/V4' 勘正向量＋名集/注册序/CheckBox 域；T5 位名常量＋自动失焦门＋索引值域收敛）＋`menu_tabring_e0325` T4 锚更新（V1/V3/V4 期望按定谳 `0x67`→`0x66`）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：menu_focusvis_e0325 **5/5**／menu_tabring_e0325 **6/6**／lib `render::frameui::visgate_e0325::` **5/5**／lib `menuflow::` fontraster **138/138**／lib `menuflow::mouse::` fontraster **42/42**／外部五套件 **37/37**（options_widgets_e0315 7／menu_chat_hist 13／menu_chat_scrollbar_e0325h 6／chatroom_teamsetup 6／menu_cull_e0303 5）／`cargo check -p war3 --features render,fontraster --lib --bin menu_preview` **EXIT=0**（1 告警＝HEAD 基线 `prmaps_patrol.rs:257 erefs`）。红转绿实证＝纯核临时改回旧读法→T4「bit2 清×bit9 清⇒0x66」红（left 103／right 102）→复原定谳式全绿；`menu_tabring_e0325` T4 首跑另暴露 V3 旧期望自相矛盾（`b=0x200` bit9 置却期望 `0x67`），按事实㊷ 修正。
- **行尾守恒**：tabnav 266→490／新套件 420／menu_tabring 534＝三件纯 LF（rustfmt 幂等 `--check` 干净）；`frameui.rs` 350→358、`runtime.rs` 5539→5543＝两 CRLF 件 CR=LF 全等守恒（**零 rustfmt 重写**，仅文档/声明行手改）。
- **账目**＝`docs/evidence/e0325.md` 消费注记十二（纯 LF 1032→1044 追加守恒）＋本节（纯 LF 追加）＋任务记录 `.zcode/plans/menu-focus6-w-20261211.md`（新件纯 LF）＋触及五件＋新件二。EVIDENCE.md/TRACKS.md/tr-glue.md 不在本窗文件域（索引 token 与轨道行归收班窗，R168/R174/R178/R180/R184/R186 先例）；`evidence_index_format` 未跑＝索引表未动。
- **沿留移交**：`+0xb0` 位1 产品帧体写方接线（待 `fdf` 域窗）；按钮纹理态索引通道与槽位名；名→FDF 属性名对应（未取证不猜）；域B 位0 名与 bit9↔`+0x18c` 映射闭环；增补十一沿留 1–5 原样（事实㊸ d040 屏名表＝BN 屏族 P3 后置）。
- **文件域**＝tabnav.rs／runtime.rs（文档）／frameui.rs（文档＋模块声明）／frameui/visgate_e0325.rs（新）／tests/menu_focusvis_e0325.rs（新）／tests/menu_tabring_e0325.rs（锚更新）／e0325.md（消费注记十二）／台账本节／任务记录；他窗在途件（cornerseq/maplist／render/frameui/editbox.rs M＝外部窗；evidence `probe_e0168b_residual.py`/`e0168b-residual.txt`＝他窗在途）零触碰零卷入；零 render/atlas、零 fdf/font fields、零 render/lightning、零 world_events/tick/world_sim_sub、零 glue/campaign、零 menu_resolution_*、零 dist/.local 入仓面。

## R190：2026-12-11，LMLOAD-W 菜单线纯消费写码窗——E-0338 增补 LMLOAD-EV（R188 `800964c2`）定谳面消费＝屏 11 StartGame 交接门**两源放宽**（读档源 `return_screen=10` 同交接）＋四址填充克隆族／续臂三体／LAN 读档局入口直调形／StartGame 臂收口转登记面（零 REA job 零新 E-ID 零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工 HEAD `bb81b57b`，台账末节实读 R189＝顺延实取 R190）

- **对账与取舍**：查库先行命中 E-0338 增补 LMLOAD-EV（S1–S8／①–③／未决①–⑧）＋E-0125 未决①／E-0126⑥⑦／E-0323④／E-0325②③④／E-0271②／e0287 消费注记二 item6——零重复取证。增补七面按「有产品或可机械承载」取三面落码：①四址填充克隆族＋续臂三体→**登记面常量**（产品唯一接线＝Skirmish Play 臂 `loading_request_chain`＝`FUN_6f2d8970` 形；LoadSaved/MM/ViewReplay 三姊妹形登记不接线）；②LAN 读档局入口直调形＋`return_screen=10` 来源→登记面＋交接门证据；③`StartGame` 臂收口→门序全转录登记（**零行为**：阵容合法性弹窗串号未取证，不造）。存档局支全支（S5）／屏 1 通用切入臂核留原登记面不重复落码。
- **落码①（行为面，唯一改动）**：`runtime.rs` 屏 11 `(11,0)` 臂交接门 `return_screen != 10`（R185）→ `lmload_e0338::start_handoff_allowed`（`{8,10}` 两源同交接）＋来源标签 `start_handoff_source`（`lan-chatroom-start`／`lan-chatroom-start-load`）。证据＝S6 定谳「`FUN_6f2dc570` 本臂 create/load **不分叉**（零装载请求填充／零会话生成／零通知）」——装载链经会话通道后继，读档源与新对局源同臂同交接；R185 的排除属产品工程声明而非原版形（**勘正候选①**：LAN 读档局装载链入口＝屏 10 case0 `FUN_6f2cd2e0` 直调 `FUN_6f283320(flags=0x200)`，**不经** `FUN_6f2d8880` 族）。`(10,0)` 臂补孪生直调形注记（零行为）。
- **落码②（登记面）**：新 `menuflow/lmload_e0338.rs`（382 行）＝S1 四址族（步进 `0xF0`／体 81 条 `ret@[20,29,80]`／`ret 0x24`／被调集 `n=8`／归一唯一分叉下标 69／尾通知键 `0x40090064`＋`'LOOP'` tag／四址钉值表 `{8790→3, 8880→0x14, 8970→0xd, 8a60→4}`）＋S2 续臂三体（骨架 202 条／`edx` 常量 `{4,5,0xe}`／存档支 `0x200`＝CSaveGame 构造＋联机注册＋会话装配＋双注册）＋S3 直调形（call 站 `0x6f2cd3df`／`flags=0x200`／第三实参 `0xc`／会话对象 `[edi+0x168]`／`[+0x400]` 在场门两站／字段域 `{0x3e4,0x379,0x37c,0x404}`／败支槽 `0x12c`）＋S4（`FUN_6f2d4120`→`DAT_6fb69028=0xa` 写站＋延迟切屏 `0xb`）＋S6（门序十步表／NONE 哨兵 `0x4e4f4e45`／stride `0x304`／阵容 9 字节步长 `[+2]==2`/`[+4]` 队伍/裁判 `0xc`／非法弹窗 `(0,0,0,4,0)`／合法支 `vt+0x10c`＋`+0x610` latch→`0x6f83fa30`＋TeamSetup `+0x34/+0x38` 清零）——全部按地址登记，语义名未取证处不猜。
- **套件**：新 `tests/menu_lmload_e0338.rs` **5 测**（T1 摘要身份 7,862 B／sha256 `226a1d8e…5658c`／110 PASS／S1–S8 节题＋三面定谳行；T2 四址族逐值＋`0xF0` 步进＋产品接线/未接线分列；T3 续臂三体骨架与 `edx` 常量＋`0x200` 存档支五被调；T4 直调形逐值＋孪生对表＋S4 来源＋`consume_return_screen` 10→哨兵 `0x11`；T5 门序十步＋零会话装配/零通知断言＋交接门两源/非可达态）。lib 侧 `menuflow/lan.rs` 新 `e2e_t8_lmload_source_start_game_hands_off`（真点击链 8 LoadButton→10 OK→11 StartGame 后 handoff 在案／`gate_bit()`／路径 `.w3z`）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`menu_lmload_e0338` **5/5**／lib `menuflow::` **141/141**（R189 基数 138＋3 本刀账合）／同域 `menu_lan_e0325` 8／`menu_lan_ingame_e0325` 5／`menu_lan_subscreen_e0331` 19／`menu_lmcreate_widgets_e0325` 7／`loadchain_e0338` 10 全绿／`cargo check -p war3 --features render,fontraster --lib --bin menu_preview` **EXIT=0**（1 告警＝HEAD 基线 `prmaps_patrol.rs:257 erefs`）。**红转绿实证**＝临时还原旧门 `return_screen != 10`→`e2e_t8` panic「读档源 StartGame 应登记世界交接」；恢复新门即绿（产品码零回改）。
- **行尾守恒**：新件二＋`lan.rs`＝纯 LF（rustfmt `--check` 幂等）；`runtime.rs` 5543→5565／`menuflow.rs` 2827→2830＝CRLF 件 CR=LF 全等守恒（**零 rustfmt 重写**，注释/声明行手改；LF 副本 `rustfmt --check` 零 diff）。
- **班中实录**（自检红先核自己钉值）：①`e2e_t8` 首跑用单存档条目→空选弹 `NETERROR_NOSAVEDGAMESELECTED`：屏 10 入场懒装载 `load_mode_root(…, true)` 只在 `count>1` 自动选下标 1（E-0320 C2），改两条目（同 `e2e_t4`）即绿；②套件首编 `error: invalid format string`＝断言文案含 `{4,5,0xe}`（python 分组语法）→ 改 `4/5/0xe`；③e2e 编号撞既有 `e2e_t7_lmjoin_caret_blinks…`→改 `t8`。
- **账目**＝`docs/evidence/e0338.md` 消费注记（纯 LF 675→703 追加守恒）＋本节（纯 LF 追加）＋任务记录 `.zcode/plans/menu-lmload-w-20261211.md`（新件纯 LF）＋源码三件（`runtime.rs`／`menuflow.rs`／`lan.rs`）＋新件二（`menuflow/lmload_e0338.rs`／`tests/menu_lmload_e0338.rs`）。EVIDENCE.md／TRACKS.md／tr-glue.md 不在本窗文件域（索引 token 与轨道前沿行归收班窗，R189 先例）；`evidence_index_format` 未跑＝索引表未动。
- **沿留移交**＝读档局装载全链（`.w3z` 存档→世界相位：存档会话对象字段域／存档名安装／路径安装×2 无产品承载）／`FUN_6f2c5980` 体（LMLoad 存档装载准备）／`FUN_6f283320` 12 参形逐参语义名／续臂 `edx` 常量 `{4,5,0xe}` 业务名／`TeamSetup +0x34/+0x38` 语义名／StartGame 阵容合法性门产品化（弹窗串号取证后）／客机（`joined` 非房主）StartGame 行为门（E-0325 域）／五新站体级与 `0x6f83fa30` 三址关系。
- **文件域**＝`crates/war3/src/menuflow/{runtime.rs,menuflow.rs,lan.rs,lmload_e0338.rs}`＋`crates/war3/tests/menu_lmload_e0338.rs`＋`docs/evidence/e0338.md`＋台账＋任务记录；他窗在途件（cornerseq/maplist/render editbox/fdf-font 系/e0339 系/两份 loadchain-accept/menu-lobby-textx）零触碰零卷入；零 render/atlas、零 fdf/font fields、零 render/lightning、零 world_events/tick/world_sim_sub、零 glue/campaign、零 menu_resolution_*、零 dist/.local 入仓面（红转绿临时门与 LF 副本工作区 `.local/lmload-w/` 不入仓）。


## R192：2026-12-11，存档读取交接验收窗（E-0338/LMLOAD-SAVEDGAME-W 正式入口 headless 验收）——六事实逐条验收＋测试补强（零 REA job、零新 E-ID、零产品码改动、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工 HEAD `142d85b1`，工作树 clean）

①号位说明＝实读台账 `## ` 末节 R190；R191（LMLOAD-SAVEDGAME-W）台账缺席（账目=其任务记录＋e0338.md 消费注记＋tr-glue ⓪）——按 tr-glue 前沿行轮号链顺延实取 R192 并在此登记缺口。②验收结论（详 e0338.md 验收注记三）：六事实全过＝正式入口整链（屏 10 case0→屏 11 StartGame 交接→组合根 root.join 解析→LoadSession 存档局路由→WaitWorld→begin_world=WorldInitialized）／0x200 双域保留＋泵 load_request/observer 布防／kind0·kind1 不混淆／CSaveGame 读面单源（sp_meta×会话路由 T6 对合）／失败面四面（+空存档/空嵌入名两新向量；S5 +0x430 门 UNPROVEN 不评不造）／UNPROVEN 不冒充。③测试面＝lan.rs 新增 e2e_t9/e2e_t10（真点击链不绕入口）＋集成套件 T6＋T4 (d)(e) 两向量；触及两件 rustfmt 幂等（含 lan.rs:2170 既有漂移区重排＝零语义）＋行尾守恒（LAN 纯 LF 2857→3154 blob 同基）。④验证（定向；全量未跑〔多窗口令〕）＝menu_lmload_savedgame_e0338 6/6＋loadchain_e0338 10/10＋lib menuflow:: 136/136＋lib lan e2e_t* 10/10＋savedgame 模块 2/2＋menu_lmload_e0338 5/5＋menu_lan_e0325 8/8＋cargo check -p war3 --lib EXIT=0（1 告警=prmaps_patrol erefs 既有）；--tests 编译红两件＝既有断裂登记不代修（game_session_e0212＝218ceacb Transition 两变体未更新穷尽 match，归属=本功能线窗修配；melee_stopmap_e0269＝TriggerJournalOp 三臂，对局线域 R183 段已记 HEAD 即红）。⑤登记面＝e0338.md 验收注记三（纯 LF 追加）＋tr-glue.md ⓪ 验收 clause（CRLF 1:1 替换）＋台账本节＋任务记录 .zcode/plans/lmload-savedgame-accept-20261211.md（新件纯 LF）；EVIDENCE.md/TRACKS.md 不在文件域（无新 E-ID 无勘误 token；验收注记一/二先例状态行口径不变）。⑥沿留移交＝capture_savegame map_name（container_name）vs 装载路由/sp_meta（嵌入地图路径）同字段双语义张力＝save/world_state 窗裁决〔world_state.rs:568 vs 装载链嵌入路径/sp_meta E-0329③〕／嵌入地图相对路径组合根解析沿留不变／屏 10 选中行回调 `_` 支（.w3z 元数据直读缺席）＝E-0325④ 证据洞登记不造／S5 +0x430 失配门值域 UNPROVEN 未决③原样。⑦他窗在途件零触碰零卷入（tests/tmp_dota_boot_probe_20261211.rs 未跟踪件／.zcode/plans/plan-sess_*.md 会话件；--tests 两编译红件）；零 dist/.local 入仓面。
## R193：2026-12-11，MENU-FOCUS7-W 菜单线对账核转窗——简报范围（MENU-EV17 R187 增补十一四项消费）经查库对账定谳＝已被 R189 MENU-FOCUS6-W 全量消费落库（`67bce204`＋`07ed9060`）＝零重复落码；本窗＝R189 落码现 HEAD 复核＋定向回归（零 REA job、零新 E-ID、零产品码改动、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工 HEAD `13c3a7d5`，台账末节实读 R192＝顺延实取 R193；简报 R187 时点错开注记）

①号位与对账＝简报写于台账 R187 时点（引用 MENU-FOCUS5 为最新焦点窗），开工查库对账发现 e0325.md 消费注记十二（MENU-FOCUS6-W R189）已全量覆盖简报四项（①+0xb0 位0 自隐藏/位1 父隐藏继承三写方＋E-0059 极性勘正采纳②slot66 四态四象限勘正＋名集/注册序/CheckBox 行③位名精化＋eligible_now 正名④ChainLink/AnchoredChainModel 哨兵链＋12 屏声明序）＝按「查库命中即引」纪律转对账核转窗，实取 R193（R191 缺席缺口＝R192 节登记在案）。②产品现状机械核验＝五件全对合：visgate_e0325.rs（位常量 8＋纯核 9＋内测 5）／tabnav.rs（button_state_index 四象限·名集·注册序·CheckBox 行·ChainLink·位名六件·eligible_now）／frameui.rs（守卫选型定谳注记＋visgate 声明 re-export）／runtime.rs（focus_frame/defocus_all/accept_ring_target 三处文档精化）／menu_focusvis_e0325.rs（T1–T5，摘要身份 39,366 B／sha256 `8b23db2f…90e54` 与套件钉值一致）。③验证（定向；全量未跑〔多窗口令〕）＝menu_focusvis_e0325 5/5＋menu_tabring_e0325 6/6＋menu_options_widgets_e0315 7/7＋chat 三套件 13/13·6/6·6/6＋lib menuflow:: fontraster 143/143（R189 时 138＋后续窗净增 5）＋lib visgate 5/5＋lib menuflow::mouse:: 42/42＋cargo check --features render,fontraster --lib --bin menu_preview EXIT=0（1 告警＝prmaps_patrol erefs 既有）；触及六件 rustfmt --check 幂等＋行尾守恒（visgate 236/tabnav 490/focusvis 420/tabring 535 纯 LF，frameui 358/runtime 5596 纯 CRLF〔较 R189 增行系后续窗落库〕，零重写事故）。④账目＝e0325.md 消费注记十三（纯 LF 追加）＋台账本节＋任务记录 `.zcode/plans/menu-focus7-w-20261211.md`（新件纯 LF）；EVIDENCE.md/TRACKS.md/tr-glue.md 不在文件域（索引 token 与轨道行归收班窗，R186/R189 先例）。⑤缺席面登记＝+0xb0 位1 产品帧体写方接线（待 fdf 域窗＝本窗避让域）／按钮四态索引通道与名→FDF 属性字对应（未取证不猜）／域B 位0 名与 bit9↔+0x18c 闭环（沿留6）／增补十一沿留 1–5 原样／事实㊸㊹㊺ 登记不消费维持。⑥他窗在途件零触碰零卷入（script_runtime/compiler 系·game_client/main.rs·game_session/load.rs·tests/tmp_dota_*probe_20261211.rs·plan-sess_*.md）；零 dist/.local 入仓面。
## R194：2026-12-11，MENU-EV18 菜单线纯取证窗——E-0325 增补十二：增补十一沿留 1–6 全清账（①slot52/53/d3a0/6f099610 消费全谱＝slot52 直接 E8 恰 1（0x6f2888aa∈CGlueToolTipWar3.cpp 单元 0x6f288840）＋E9 恰 1（0x6f0a3430 文本族覆写尾跳）·slot53 E9 恰 1·d3a0 零消费站死体·6f099610 纯内部恰 3＝其余 85 vtable 虚分派／②Storm!#401 alloc=(size,tag,line,flags) 定谳＝第三参源行号 9..8692（负哨兵 -2×107/-1×16）·第四参旗标 {0:753,8:120}·Storm.dll sha256 f8f519cf…63eb 首立＋七 thunk 序号表（#503/#504/#508 在用）／③95cb0「1334B」四函数连并勘正＝317+877+79+54＋间隙 7B·inventory 40 站重切 6+29+4+1／④BN 四类 slot55 边表全解（CustomJoinPanel 双链）／⑤0x6f975d40=CGlueButtonWar3·0x6f9922fc=CPortraitButton／⑥域B bit9=ControlStyle AUTODOWN 全链闭环＝名表 0x6f959b28 11 项→6f0804b0 解析→6f093e40 装配（PTR_LAB 0x6f95a4a0 槽14）→slot66 按下回落 0x66＝沿留6 位级闭环；零 REA job 零 crates/ 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读；新增分析件 Storm.dll（零桥静态读零执行）；基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；台账末节实读 R193＝顺延实取 R194；简报 R187 时点错开注记）

- **认领与基点**：清账增补十一（R187 MENU-EV17）沿留 1–6（简报范围逐项核=沿留原文 1–6 对应①–⑥）。开工哨兵 clean；台账末节实读 R193（MENU-FOCUS7-W），本窗顺延实取 **R194**（简报写于 R187 时点＝班中多窗落号错开注记）。通道＝零桥 capstone＋byte-scan＋全域普查（E8+E9 双码/全节 dword/非对齐 imm/站窗反向连续 push 形参还原/ret_end int3 真体界五原语新增）；**零 REA job**（查库命中即引：E-0053/E-0059/E-0169/E-0255/E-0334/E-0338/E-0313/E-0127/E-0163/e0334/e0297/e0325m/EV10 事实㉟）。`evidence_index_format` 未跑＝EVIDENCE.md 索引表未动（索引 token 归收班窗，R186/R189 先例）。
- **入档件**：`evidence/parsers/probe_e0325n_focusxref_ev.py`（复用 e0325e/j/l/m 五单源基建）→ `evidence/summaries/e0325n-focusxref-ev.txt`（**66 PASS / 0 FAIL / 0 SKIP**，11,478 B，sha256 `153756feec4bfec6afde1675b95786cbcaa930c9e532f448ac01ffc22ed0786b`，`--write`/`--check` 双跑逐字节同；Game.dll＋Storm.dll 双件零 MPQ 档）。
- **六面定谳**：详见 `docs/evidence/e0325.md` 增补十二事实㊻–㊿。要点＝①消费全谱强负结果（d3a0 零消费死体；slot52/53 唯一直调在 CGlueToolTipWar3 单元；文本族 6f0a3430/6f0a3ba0 覆写体尾跳基类）②alloc 第三参=源行号（EV17「0xae/0x272/0x3b3 对象族分配参数差异」读法作废＝174/626/947 行）＋第四参=旗标③95cb0 四函数连并勘正（3-CC 间隙＜4-CC 阈）④BN 四类边表（CustomJoinPanel 两独立环 0x240→0x208→0x204＋0x1e0→0x1e4→0x1f0）⑤两 vtable RTTI＝按钮族派生类（覆写槽集 7/10）⑥bit9=AUTODOWN@类位3 闭环＋同位异名（SHIFTDESELECT@15/EXCLUSIVE@14）与 bit10=ATLEASTONE@14 按 (1<<类位号)∧kind 分流＝序列化器 6f080600 类位号=移位量定谳。
- **勘正候选三件**（归属窗裁，详见增补十二「勘正候选汇总」）＝EV17 ㊹ extent/1334B 与 inventory 归属重划／EV17 ㊺ alloc 三参四参语义／E-0169 fact④ 6f093e40=PTR_LAB 槽14 派发表消费＋6f095170 零引用未接线。
- **沿留（带界）六件**＝函数级业务名（CGlueToolTipWar3 语境）/Storm!#401 flags 逐位与 Storm.dll 深层/6f095df0 属性链逐目标/BN 成员名↔FDF 帧名对应（bindtables BN 域）/kind 掩码参业务名（6f080dd0 上下游）/d3a0 死体处置。
- **班中实录（事故，如实登记）**：开窗基准哈希首跑命令首段误写为可执行形态（`testdata/.../War3.exe -c ...` 出现在命令位）＝违反本窗「零 War3.exe 启动」禁令的误启尝试；120s 超时转后台后立即 TaskStop 终止＋PowerShell Get-Process 核查＝**NO_WAR3_PROCESS（零 War3 进程存活，误启进程树已死）**；随后全程改用 certutil 安全形式（exe 路绝不出现在命令位）重跑核符。探针开发期四红（ret_end 内部 jmp 误停/名表 d2 位号笔误/D 站窗取窗偏一针/C6 钉址 efa→efd）机械修正后 66/0；Git Bash 引号 heredoc 反斜杠半化既知坑再证（补丁脚本改 Write 落盘执行）。
- **账目**：`docs/evidence/e0325.md` 增补十二（纯 LF 1052→1108 loneLF 追加守恒）＋本台账 R194 节（纯 LF 追加守恒）＋任务记录 `.zcode/plans/menu-ev18-20261211.md`（新件纯 LF）＋探针/摘要两新件。零产品码、零 EVIDENCE.md/TRACKS.md/tr-glue.md（索引 token 与轨道行归收班窗，R186/R189 先例）；全量未跑（多窗口令 2026-12-05）；验证口径＝探针自检 66/0＋双跑同哈希＋基准哈希 certutil 实跑（取证窗无产品码改动＝零套件触面）。

## R195：2026-12-11，SP-STATION-W 菜单线纯消费写码窗——第二站单人/自定义游戏屏族（消费 E-0287/E-0277）＝对账定谳（E-0277 事实② 与 E-0287 事实⑤–⑲ 早已全量消费＋Skirmish Play→世界交接在库→降级登记）＋唯一可落码闭合项落码（E-0287 事实② 屏 21 `CTeamColorMenu` 槽55 浮点域未消费＝产品弹窗几何偏离，按证据勘正条目高 0.020→0.013／内缩 0.006→0.008／间距 0）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工 HEAD `26e21a33`，班中前移（MENU-EV18 R194 `351d8467` 等落库）；台账末节实读 R194＝顺延实取 R195（任务书快照「R193 MENU-FOCUS7 已收」已过时——开窗时 R194 尚在 MENU-EV18 盘面在途，本窗未取号）

- **号位与基点**：开工实读台账盘面末节 R194（MENU-EV18 在途、HEAD 止于 R193）——按「现读为准顺延、与在途窗错开」预取 R195；班中 R194 落库（`351d8467`）后 HEAD 末节＝R194，实取 **R195** 无跳号。查库先行全命中（零 REA job）：E-0287 事实①–⑲／E-0277 事实①–⑦／E-0321 增补 Q3／E-0169 事实⑦／E-0338 G3-3＋在库 raw 两件零桥复读（`e0287c`＝`FUN_6f290fb0` 全体；`ev-p1-mousehit-i-bases`＝`FUN_6f29eac0` 全体）。
- **对账与取舍（任务书三步）**：①台账号位＝现读顺延（见上）。②消费记录核＝E-0287 事实⑤–⑲ 由 R149／R155／R156 全量消费；事实①–④（三屏 slot55 对表）已由 `eee4c907`（2026-11-19 D1 收口）消费但档内无注记（本窗补记＋新套件 T5 钉全）；E-0277 事实② 由 w26→M-MISC-W2→M20→R132 续消费，事实① QuickReplay 仅 glue 级显式门，事实③–⑦ 注记/模块级在库。③menuflow 现状＝屏 5 地图列表／地图信息／高级选项在库；Skirmish Play 臂 `play_handoff`＝世界交接首个生产调用点已在库（E-0229 消费注记二，2026-12-04）——**交接形无需补承**（R185 补的是屏 11 第二调用点）。**TeamSetup 行的发生点＝Play 时刻**（E-0338 G3-3：`FUN_6f2c3160` 内委托注册＋行创建＋`FUN_6f29d270` 逐槽填充），屏 5 浏览期无槽位面板不据此断言为缺口（`FUN_6f29a520` 全 caller 普查未做）。对账结论＝任务书预想的三块落码面里两块（handler 语义与装载序／QuickReplay 入场链）已消费或下游未取证；**唯一「证据闭合＋产品未消费」＝E-0287 事实② 浮点域**。
- **落码面（唯一行为面）**：屏 21 槽55 `FUN_6f290fb0` 尾段八条写站（`+0x230=0x3c54fdf4`／`+0x234=0`／四内缩域 `0x3c03126f`／`+0x210`·`+0x214`=1）正是 `FUN_6f29eac0`（PlayerSlot case4/5 懒建弹窗体）高度式 `[+0x208]+[+0x200]+[+0x230]·n+[+0x234]·n+0.0025` 所读字段 ⇒ 原版弹窗总高 `0.008+0.008+0.013·n+0.0025`。产品（R132 `b58a82ab`）条目高 `0.020`＝**基类** `CListBoxWar3` ctor 缺省行高（E-0169⑦）非派生类覆写、内边距 `0.006` 无出处、另有 `.max(16.0)` 行高下限——12 项队色弹窗 254px vs 原版 174px（@600p）。勘正＝`glue/teamsetup.rs` 新增 `FN_TEAMCOLOR_MENU_SLOT55`／写站表 `TEAMCOLOR_MENU_SLOT55_FLOAT_WRITES`／四常量（位型构造）／纯核 `teamcolor_menu_height_ui(n)`；`menuflow/lan/teamsetup_ui/popup.rs::build_popup` 纵向几何换接（总高＝纯核×`ui_scale.y`、条目高·间距·上内缩取证据常量、行高下限移除）；`teamsetup_ui.rs` 删两工程常量、横向内缩 `POPUP_PAD_X_UI=0.006` 维持工程值并标注 UNPROVEN（`+0x204/+0x20c` 消费站未取证）。**勘误候选**：E-0287 事实② 标签「（0.0128f）」与位型不符——`0x3c54fdf4`＝f32 0.013（0.0128＝`0x3c51b717`），位型为权威（归归属窗裁）。
- **套件**：新集成套件 `tests/menu_teamcolor_geom_e0287.rs` **6 测**——T0 raw 身份（LF 归一 sha256＋字节数＋Game.dll subject）／T1 槽55 写站 raw 机械提取↔产品写站表↔档内原文三方对合（含通道注册与主对象写站在场锚）／T2 位型解码（0.013f／0.008f＋勘误负钉＋基类缺省不等钉＋600p 像素面 13px/8px）／T3 高度式 raw 逐字＋六锚＋项序 `208/200/230/234`＋参照式由 raw 位型现场重算 n=0..64 逐位＋十进制锚＋旧承载负钉／T4 真语料点击链五组弹窗（Name 5·Race 5·Team 2·Color 12·Handicap 6：总高＝纯核×定标、条目 13px、首条目距顶 8px、底部余量 10.5px、行高下限负钉）／T5 三屏 slot55 对表全钉（事实①–④）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕；本机 Temp 通道——`cargo test --no-run` 编出→拷用户 Temp→项目根为 cwd 执行，实际输出在 `.local/sp-station-w/`）**：`menu_teamcolor_geom_e0287` **6/6**；**变异红证**＝条目高改回 0.020→T2/T3/T4 三红、弹窗内缩改回 0.006→T4 一红（「NameMenu 条目 0 纵向位置」），字节级复原（前后 sha256 一致）后全绿；同域回归 **17 套件全绿**（`menu_chatroom_teamsetup_e0321` 6／`menu_skirmish_deep_e0321` 4／`menu_lan_e0325` 8／`menu_lan_subscreen_e0331` 19／`menu_lmcreate_widgets_e0325` 7／`menu_lan_ingame_e0325` 5／`menu_lmload_e0338` 5／`menu_lmload_savedgame_e0338` 6／`loadchain_e0338` 10／`screenmgr_closure_e0008` 8／`menu_de_consume_e0277` 6／`slot55_loading_band_e0287b` 23／`slot55_loading_band_e0287d` 17／`slot55_loading_e0165` 11／`slot55_ext_e0243` 6／`glue_cases_skirmish_e0229` 16／`menu_maplist_ui_e0317` 5）；lib `glue::teamsetup::` 10/10、`menuflow::lan::` 26/26、`menuflow::tests::` 41/41、`glue::evtrt::` 28/28（`--features render,fontraster`）；`cargo check -p war3 --lib` EXIT=0（1 告警＝HEAD 基线 `prmaps_patrol.rs:257 erefs`，他窗域既有）。
- **行尾守恒**：触及 .rs 四件纯 LF（rustfmt `--check` 幂等；`glue/teamsetup.rs`／`teamsetup_ui.rs` 为 mod 根，用 `--config skip_children=true` 只格式化点名文件）；登记面共享档按 HEAD blob 行尾守恒（`tr-prefs.md` 盘面 CRLF 检出形）。
- **班中实录**（自检红先核自己钉值）：①十进制锚 n=13 笔误（0.185→应 0.1875）——python 镜像 raw 提取脚本先行抓出，未进编译；②测试首编 E0716（`PeImage::parse(&std::fs::read(..))` 临时值）→`let` 绑定；③批跑脚本漏 `import io` 致 18 件「已编未跑」（NO-EXE 假象，非产品红）→补执行环节重跑全绿；④变异红证两轮均字节级复原（sha256 前后一致）。
- **账目**：`docs/evidence/e0287.md` 消费注记三（纯 LF 追加）＋`docs/evidence/e0277.md` 消费注记二（纯 LF 追加）＋`docs/tracks/tr-prefs.md` 前沿行（1:1 替换）＋本节＋任务记录 `.zcode/plans/sp-station-w-20261211.md`（新件纯 LF）＋源码三件（`glue/teamsetup.rs`／`teamsetup_ui.rs`／`teamsetup_ui/popup.rs`）＋新套件一件。EVIDENCE.md／TRACKS.md／tr-glue.md 不在本窗文件域（索引 token 与勘误候选 token 归收班窗，R185/R186/R189 先例）；`evidence_index_format` 未跑＝索引表未动；零 `evidence/` 触碰。
- **沿留移交**：①Skirmish 槽带初值来源取证（`FUN_6f29d270`／`FUN_6f2c3160` 逐句／`FUN_6f22fb40`／`FUN_6f282b40`＋`FUN_6f29a520` 全 caller 普查）→解锁装载屏玩家槽带 `fill_band` 编排接线（E-0287 消费注记二未决⑤＝零生产调用点）；②QuickReplay 下游（MM 0x0a 观察者与回放观看会话启动体）＋菜单→回放观看世界相位交接；③`CTeamColorMenu` `+0x204/+0x20c` 消费站（横向内缩）与列表内逐条目排版体；④高度式 x87 中间精度（末位级）；⑤移交 glue/screenmgr 归属窗＝`screens.rs:171-173` 陈旧注释（「21/22/23 slot55 对表未证」与处置表矛盾）。
- **文件域**＝`crates/war3/src/glue/teamsetup.rs`、`crates/war3/src/menuflow/lan/teamsetup_ui.rs`、`crates/war3/src/menuflow/lan/teamsetup_ui/popup.rs`、`crates/war3/tests/menu_teamcolor_geom_e0287.rs`、`docs/evidence/e0287.md`、`docs/evidence/e0277.md`、`docs/tracks/tr-prefs.md`、台账本节、任务记录；他窗在途件（world_sim_sub 系／geom_region／battle_wsimsub＝WSIM 窗；audio/category 系＝AUDIO 窗；e0313u jobs/raw/parser＝SPLAT-STRIP-EV8 窗；glue/controls·ctrlrt·evtchain·hostface·tabnav 系与 tests/glue_dispatch_e0094 等＝焦点/控件窗在途）零触碰零卷入；零 runtime/mouse/tabnav（焦点/鼠标域避让）、零 world 系、零 render、零 dist/.local 入仓面（`.local/sp-station-w/` 脚本与日志不入仓）。
## R196：2026-12-11，MENU-FOCUS8-W 菜单线纯消费写码窗——E-0325 增补十二（MENU-EV18 R194 `351d8467`）首消费＝⑥域B bit9=ControlStyle AUTODOWN 全链落码（新 `glue::ctrlrt::style`：名表 11 行+解析 6f0804b0+序列化 6f080600 双门/类位号=移位量+装配步 6f093e40 置或清走 set_b/clear_b 单源；6f095170 登记不造）＋tabnav 闭环入口 `button_state_from_style`＋`DOMAIN_B_ASSEMBLY_BIT` 单源化＋domain_b 位类域名升级／①slot52/53 极性正名 `SLOT52_HIDE_VT/SLOT53_SHOW_VT`（值不变仅名，E-0059 旧极性误名勘正落码）＋tooltip 创建体骨架注记／②③alloc 四参与 95cb0 四函数连并注记升级＋④BN 边表⑤按钮族 vtable 登记面；装配站不接线（本窗语料普查：生效链 86 件 FDF/生效 ControlStyle 24 声明/值域恰三种子 0x1·0x41·0x51/零 AUTODOWN ⇒ 装配步对语料恒清位＝与 Control::new 零初值等价＝零行为差）；勘正候选三件（探针头注类位1 笔误@2 字节真值/E-0108③ 比较基精化=对 CControl 非 CButtonFrame〔68 槽域内真差分恰 5 槽〕/增补十二⑤ 扫描域越界 7·10 槽含次表 COL 与次表槽·CPortraitButton 实为 73 槽主表 slot72 在域外）；对账移交 Tab 环表 3 名 5 边目标帧在生效语料无 Frame 声明（屏 2 MultiPlayerButton/屏 5·9 CreateGameButton＝原版双查名门不挂边，归环域窗）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R194、收班复读 SP-STATION-W 已落 R195＝顺延实取 R196（错开注记）；开工 HEAD `351d8467`、收班基点 `0ca10451`（班中并行三提交零触碰本窗文件域）

- **消费取舍**：⑥全量落码（产品域B 位常量在库但零位来源＝真落码面）；①落码（极性正名）；②③注记升级（产品逐参承载在库、EV17 作废读法零污染）；④⑤登记面＋活档复现；装配站接线评估=不造。**零行为改动**（槽52/53 仅名；装配站不接线；环表零触碰）。
- **落码**：新二件＝`crates/war3/src/glue/ctrlrt/style.rs`（锚常量 14+名表 11 行+纯核三件 parse/serialize/transfer+内测 4，330 行 LF）＋`crates/war3/tests/menu_focus8_e0325.rs`（T0–T12 十三测，1746 行 LF）；改八件＝`glue/ctrlrt.rs`（+8 模块声明段·混合行尾字节级插入）／`glue/ctrlrt/domain_b.rs`（+5 位名升级）／`menuflow/tabnav.rs`（+48 闭环入口两件+单源派生+头注段）／`glue/controls.rs`（+11 tooltip 骨架+overrides 比较基精化注记）／`glue/evtchain.rs`（正名+极性文档）／`glue/hostface.rs`（正名）＋两测试件常量名跟随（glue_dispatch_e0094/glue_hostface_e0094 各 4 处）。
- **套件与验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：menu_focus8_e0325 **13/13**（T1 名表摘要+活档双源/T3 序列化双门+往返不增位/T6 语料普查 24 声明逐条+直方图/T7 环成员闭包 54 帧+3 未声明/T8 消费谱 E8·E9 站目标+极性字节锚/T10 四函数界+尾 ret+叶子体入口/T12 vtable 差分裁决；活档/语料段零 SKIP_ENV）＋集成回归 15 套 **183/183**（tabring 6/focusvis 5/glue_dispatch 7/glue_hostface 9/ctrlrt_texrows 15/ctrlrt_kbdnav 19/glue_evtchain 6/font_menusel 22/input_route 10/chat_scrollbar_ev12 7/game_input 23/window_dispatch 13/tail_win 17/fdf_factory 11，rc=0 全绿）＋lib `menuflow::` 143/143／`glue::ctrlrt` 13/13（含 style 内测 4）／visgate 5/5／mouse:: 42/42／glue::bnet 5/5＋两路 cargo check EXIT=0（各 1 告警＝HEAD 基线 erefs）；触及十件 rustfmt --check 幂等＋行尾守恒（新件纯 LF/evtchain·hostface·tabnav·两测试件 LF 增量/ctrlrt.rs 混合形增量 8 行 LF/domain_b·controls 纯 CRLF CR=LF 守恒）。测试执行通道=cargo --no-run→用户 Temp 拷贝（`.local` 树内 exe code 5 拒＝在档约束再证）。T10 首轮三处手算误（EXCLUSIVE 漏项/已置零变化/叶子体 55 假设）经机械对拍红→capstone 复核→按证据改期望＝实现零改动（手抄须对拍先例第四例）。
- **账目**：e0325.md 消费注记十四（纯 LF 1108→1122 追加守恒）＋本节＋任务记录 `.zcode/plans/menu-focus8-w-20261211.md`（新件纯 LF）；tr-glue.md 前沿行按任务书授权更新；EVIDENCE.md 不在文件域（索引 token 归收班窗，R186/R189 先例）；`evidence_index_format` 未跑＝索引表未动。他窗在途件零触碰零卷入（evidence/e0313u-*·plan-sess_*.md·teamsetup 系 SP-STATION 在途 M 零卷入）。

## R197：2026-12-11，ERRATA-W 登记面清窗（菜单线纯文档勘误窗）——R196（MENU-FOCUS8-W `7f8b12ad`/`7ef40877`）勘正候选三件裁定落档＋evidence_index_format 在库红 5/1 修复转绿；零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R196（任务书快照同号未过时）＝顺延实取 R197；开工 HEAD `63f2004b`

- **开工对账**：git log `7ef40877..HEAD` 核 e0325.md/e0108.md/docs/EVIDENCE.md 触及＝零他窗提交（仅 W9/EV8 动 e0313.md 详情档）＝三件候选未被裁定，本窗照裁；EVIDENCE.md 索引 token 零触碰维持（收班窗 prerogative，R186/R189/R224 先例）。
- **①勘误三件裁定**（勘误体例＝勘误条目＋勘误依据＋生效范围；不改原始观察只正名/改读法；候选归属 a/c→`docs/evidence/e0325.md` 勘误裁定一、b→`docs/evidence/e0108.md` 勘误节）：
  - **(a) 探针头注「类位1」笔误**：probe_e0325n 头注第 25 行六名（AUTOTRACK/CLICKONMOUSEDOWN/RELEASENOTIFY/DRAG/HIGHLIGHTONFOCUS/HIGHLIGHTONMOUSEOVER）注「（类位1）」＝注释面笔误，字节真值类位号＝**2**（事实㊿ 名表全表＋摘要 F1 钉值行权威不变）；生效范围＝仅探针头注注释文本（探针件不在本窗文件域，登记不回写）。
  - **(b) E-0108③ 比较基精化**：CGlueButtonWar3 行 {1,3,10,34,35,59,62,63,66}＝对 **CControl 基表 0x6f95cbf4** 差分（字节定谳）；对直接父表 CButtonFrame 0x6f95b318 主表 68 槽域内真差分恰 5 槽 {1,10,34,35,59}（slot 3/62/63/66＝CButtonFrame 自身覆写；与 (c) 主表内 5 槽同值互证）；各行覆写值集全部不变；TextButton/CheckBox 按产品注记（controls.rs，R196）同款精化读＝逐行复验沿留；PopupMenu/EditBox 比较基归属未复验＝沿留；ToolTip/SGF/CScreenFrame 原文显式基表不受影响。
  - **(c) 增补十二⑤ 扫描域越界**：扫描域 0..72 对 CGlueButtonWar3（主表 68 槽）越界＝index 68 次表 COL（offset 0xb4）/index 71 次表槽 2 两条伪项→主表内真覆写恰 5 槽 {1,10,34,35,59}；对 CPortraitButton（主表实 73 槽）漏计 slot72=0x6f3be500→覆写＝父表域 {1,3,11,12,27,46}＋扩展槽 68..72；字节读数不改，只改「扫描域＝主表全域」读法；沿留4 逐槽语义清单按此口径。
- **②红件修复（前后对照）**：修复前实跑 `cargo test -p war3 --test evidence_index_format`＝**5 passed; 1 failed**（红文＝E-0313 增补列单段 51 字超 50「SPLAT-STRIP-EV7 前驱体·安装体·42槽·slot3归属·407B·4CC（12-11）」＝WSIM-W5 R238 所记红件现态未变——W9 `fd84db69` 只动详情档未动索引行）；修复＝削该段 token 后一个空格（51→50 字，整格 160→159，事实零改动）；修复后复跑＝**test result: ok. 6 passed; 0 failed**。注＝红件真身在 `docs/EVIDENCE.md` E-0313 索引行（回归只读 EVIDENCE.md，任务书「e0313.md 索引段合规改写」按此执行并在此登记）。
- **③验证**：evidence_index_format 修复前 5/1→修复后 6/6（实际输出在档）；行尾守恒＝EVIDENCE.md 纯 CRLF 维持（HEAD blob 纯 CRLF＋盘面纯 CRLF，window_stage 守卫⑤直通保形）、e0325.md/台账/tr-glue.md 纯 LF 追加守恒、e0108.md 盘面纯 CRLF 追加（HEAD blob 纯 LF＝守卫②按入库形归一）；全量未跑（多窗口令 2026-12-05）。
- **账目**＝e0325.md 勘误裁定一（纯 LF 追加 289259→291586）＋e0108.md 勘误节（盘面 CRLF 追加、blob 归一 LF）＋EVIDENCE.md E-0313 行单段压缩（纯 CRLF 守恒）＋tr-glue.md 前沿行 ⓪ 条目置顶插入（纯 LF）＋本节＋任务记录 `.zcode/plans/errata-w-20261211.md`（新件纯 LF）。
- **他窗在途件零触碰零卷入**：WSIM-W6 域（crates/world_sim_sub·player_trig_geom/geom_region·e0231.md·e0250.md·battle 台账·tr-battle.md·evidence wsimev8/ws16 系）、splatstrip 系 crates M、glue/menuflow 系在途、plan-sess_*.md 会话件。

## R198：2026-12-12，MENU-EV19 菜单线第二站余量定谳取证窗——FUN_6f29a520 全 caller 普查（R195 SP-STATION 沿留移交①普查子项闭合）＋E-0287/E-0277 消费终核＋tr-prefs 下一刀方向裁决（屏 5 浏览期行发生点缺口判负）；零 REA job〔零桥 byte-scan 复用 R194 五原语单源基建〕、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R197（任务书快照同号未过时）＝顺延实取 R198；开工 HEAD `99151e74`

- **①普查（E-0277 增补事实⑧⑨）**：E8+E9 双码＋.rdata/.data dword＋全节 dword（含 .text 立即数形）四通道全域普查＝行创建体 `FUN_6f29a520` **E8 恰 3 站** `{0x6f296ce0, 0x6f2bd223, 0x6f2c32d4}`／E9 零/dword 零（无 vtable 槽/无 imm 数据形）——三站即全谱、虚分派不存在，且与在库三面对合全中：站1＝8B 独立薄壳真函数 `call 行创建; ret 4`（体 [0x6f296ce0,0x6f296ce8)，E-0273 case0 字节复钉；前置邻体 FUN_6f296cc0＝[+0x160]/[+0x15c] 双写+尾跳 0x6f0bea90 为独立函数非宿主＝host_of 55 8B EC 盲区实例）；站2∈屏11 GameChatroom 装载体 FUN_6f2bcd60 体 [0x6f2bcd60,0x6f2bd28a)（mov ecx,[edi+0x1f8]→call 行创建→call FUN_6f2e1400→and [0x6fb662e8],~1＝E-0331 尾步序逐指令对合）；站3∈FUN_6f2c3160 体 [0x6f2c3160,0x6f2c33f6)＝662B 与 E-0338 G3 extent 全等（委托注册站 0x6f2c32c9 相邻 11B、同 mov ecx,[ebx+0x2e4] 取 this）。**FUN_6f29a860 E8 恰 2 站** `{0x6f2910c0＝槽55 薄壳（call 委托; mov eax,1; ret 8，体 13B）, 0x6f2c32c9}`／E9 零＝委托注册仅屏装载与 Play 时刻两入口。
- **②定谳（屏 5 缺口判负）**：屏 5 Skirmish 装载体 FUN_6f2bfcd0 体 [0x6f2bfcd0,0x6f2bffc6) 零 6f29a520 站零 6f29a860 站——屏 5 浏览期不发生 TeamSetup 行创建/委托注册；行创建全谱＝屏11 装载序直调＋Skirmish Play＋房间内 case0 事件重建三处。R195 消费注记二「不据此断言为缺口」的沿留普查预证闭合（SP-STATION 对账注记「未做」项清账）。
- **③消费终核（两档逐条）**：E-0287 ①–④/⑤–⑪/⑫–⑲/沿留③④＝已消费面全数在库（eee4c907+T5／R149／R155／R156 链）；E-0277 ①–⑦＝已消费面全数在库（qrmodal+evtrt／listscroll／注记级收口／CTITLE_DRAW_ORDER）。**两档零「证据闭合＋产品未消费」余面**——唯一带此形态残余＝E-0277 ⑥屏乐 tag 8/7 接线＝音频域在档移交（非本轨缺口）。
- **④裁决（tr-prefs 下一刀方向）**：「Skirmish 槽带初值来源」余面四体（`FUN_6f29d270`／`FUN_6f2c3160` 逐句／`FUN_6f22fb40` 4962B／`FUN_6f282b40`）＝唯一真取证缺口（E-0287 消费注记二未决 5／消费注记三未决 4 解锁前置＝`fill_band` 零生产调用点）→归菜单线取证窗（中优）；E-0161 六项低优维持；弹窗面沿留三件（E-0287 消费注记三未决 1–3）低优；QR 下游观看链＝MM 域取证窗；其余沿留归向不变。
- **探针**：`evidence/parsers/probe_menu_ev19_a520_census.py`（复用 e0325e PE/Dis＋e0325n rel_callers＋e0325m data_refs＋e0325j host_of＋e0325l int3_end 五单源）→ `evidence/summaries/menu-ev19-a520-census.txt`（**10/10 PASS**，双跑同哈希 sha256 `0df680d7a24d1550bfa19aff9d2729614d2d7f5a3c29a0a61f1400e0cac1bdc4`，2118 B）；班中自检红 0（钉值先经 `.local/menu-ev19/` 两轮发现脚本取得真值后落钉，正式探针一次全绿）。
- **账目**：e0277.md 增补事实⑧⑨＋消费终核注记（纯 LF 追加）＋e0287.md 消费终核注记（纯 LF 追加）＋tr-prefs.md 前沿行（1:1 替换，盘面纯 CRLF 检出形）＋本节＋任务记录 `.zcode/plans/menu-ev19-20261212.md`（新件纯 LF）＋探针/摘要两新件。EVIDENCE.md/TRACKS.md 不在文件域（索引 token 归收班窗，R186/R189 先例）；`evidence_index_format` 未跑＝索引表未动；全量未跑（多窗口令 2026-12-05；纯取证窗零产品码改动＝零套件触面）。他窗在途件（WSIM-W7 域 world_sim_sub/**·e0231.md·e0247.md·battle 台账·tr-battle.md／WSIM-EV10 域 evidence ws16 系·e0250.md／EVIDENCE-INDEX-W2 域 docs/EVIDENCE.md·docs/TRACKS.md／AUDIO-EV6 域 e0279.md·audio 台账·tr-audio.md）零触碰零卷入。

## R199（2026-12-12）MENU-EV20 Skirmish 槽带初值来源取证窗（tr-prefs 纯取证窗；基线哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R198＝顺延实取 R199；开工 HEAD 1023bbee）

- **①四体逐句/普查/写链闭合（E-0287 增补 E 事实⑳㉑㉒）**：查库先行＝四体中三体＋`FUN_6f2eb0a0` 全在库
  零重证（6f2c3160 全伪码 2657 raw e0338a／6f282b40 全伪码 3381 raw e109c／6f22fb40 全伪码 4962 raw
  e76a／6f2eb0a0 全伪码 4365 raw e0165a）；唯一空洞 6f29d270→REA job menu-ev20a＋menu-ev20b（19 宿主体界
  ＋Play 面全汇编）。
  - 事实⑳＝`FUN_6f29d270` 体级翻面（42B）：界检查逐槽 SetText 分派壳（[+0x17c] 计数门→[+0x180] 8B 步长表
    entry[i]+4→`FUN_6f0aa130`＝CTextFrame::SetText E-0166）；direct caller 恰 1 站 0x6f2c3399∈Play 面＝
    「WEPlayerData 0x6c 步长→9B 槽记录」前置读法勘正（归 e0287 消费注记三未决 4／注记二未决 5）。
  - 事实㉑＝`FUN_6f2eb0a0`（fill_band 对应体）四通道全谱＝E8 恰 1 站 0x6f2bd92b∈`FUN_6f2bd430` CLoading
    ctor 近战路门臂（1448B＝E-0124 勘误② 同数）/E9 零/dword 零＝「fill_band 零生产调用点」成因定性＝
    **产品编排接线缺口**（非死代码/条件编译/间接形）。
  - 事实㉒＝Play 面（662B＝E-0338 G3 全等）成功支序逐站字节定谳＋out1/out2 域归属（out2[2]=AUWEForceData
    表 0x6c 步长→逐槽 `FUN_6f29d270(i, rec+8+i*0x6c)`→SetText 行 i←记录+8 串；out1[2]=AUWEPlayerData 表；
    循环 ECX＝[[ebp-0x39a8]+0x2e4]＝[this+0x2e4]，prologue 存 this 非出参域写）＋Ordinal_403 双 RTTI 标签
    释放字节；`FUN_6f282b40`＝9B 槽带记录重建体（三站全谱：Play (GS,0,1,0)＝0 槽复位＋fire/-loadfile
    `[ecx+0x264]`/下载初始化 gate；逐槽 {+3 team/+4/+5 色→6f286d70/+6/+8, +3==1→+8=2}/尾段缺省
    {0xff00,0x1600c0c,100}）；`FUN_6f22fb40`＝存档面 7B/8B→9B 归一（E-0109 对合）＋E8 恰 17 站/16 宿主
    （FUN_6f1c9bf0 双站）＋dword 恰 1＝0x6f965c9c＝CSaveGame vt 槽15 承载（E-0076 对合；REA callers 16＝
    byte-scan 宿主集全等）。
- **②成因定谳**：见事实㉑——产品 `fdf::slot55::loading_band_fill::fill_band` 生产接线解锁＝CLoading ctor
  近战路门臂建模（形状＝唯一生产站门臂）；E-0287 消费注记二未决 5／消费注记三未决 4 四体取证前置全清。
- **③沿留移交**：CGameState 槽对象域（team/race/handicap）写方＝会话/联机面体（不在四体内）；GS 单例
  +0x17c/+0x180 行文本帧表构造方未逐句；`FUN_6f2d8500`（E-0338 沿留）原样。
- **验证**：零桥探针 `evidence/parsers/probe_menu_ev20_slotband_census.py`（复用 e0325e/n/m/l 四单源＋全节
  dword 扫＋REA menu-ev20b 体界钉值）**9/9 PASS**，--write/--check 双跑同哈希 sha256
  `bcf71e474147bb1a37c9366fbfe1b94eebed823e18be9a40b1d1c230db6a9f28`；班中自检红 4 全为钉值/脚本笔误修正后绿；
  零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；全量未跑（多窗口令 2026-12-05）。
- **账目**：e0287.md 增补 E（LF 追加 598→659 行）＋e0277.md 增补三（LF 追加 387→394 行）＋tr-prefs.md
  前沿行 1:1 替换（CRLF 11 守恒 bare 0）＋本节（LF 追加）＋任务记录 `.zcode/plans/menu-ev20-20261212.md`
  （新件 LF）＋evidence/jobs 两新件＋evidence/raw 两新件＋evidence/parsers 探针＋evidence/summaries 摘要。
  EVIDENCE.md/TRACKS.md 不在文件域（索引 token 归收班窗，R186/R189 先例）；evidence_index_format 未跑＝
  索引表未动。他窗在途件（WSIM-W7 域 world_sim_sub/**·e0231.md·e0247.md·battle 台账·tr-battle.md／
  WSIM-EV10 域 evidence ws17 系／AUDIO-EV6 域 e0279 系·audio 台账·tr-audio.md／EVIDENCE-INDEX-W2 域
  docs/EVIDENCE.md·docs/TRACKS.md）零触碰零卷入。

## R200（2026-12-12）PREFS-BAND-W 装载屏玩家槽带生产接线写码窗（tr-prefs 纯消费窗；消费 E-0287 增补 E
事实⑳㉑㉒＝R199 四体取证；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零
unicorn；基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账
末节实读 R199＝任务书快照一致零转窗＝顺延实取 R200；开工 HEAD 7b88e99f，班中他窗推进 6f2e3abc（WSIM-W8
R245）/2059a382/1eb2fcc2（BRIDGE-FIX 系）零冲突零卷入）

- **①行名分派壳建模（事实⑳消费）**：`crates/war3/src/game_session/loadchain.rs` 新 G3-EV20 段＝
  `FN_ROW_NAME_DISPATCH=0x6f29d270`＋`GsRowNameBand` 接收者投影（+0x17c 计数/+0x180 表，8B 步长、条目
  +4=CTextFrame）＋`set_row_text` 门序逐站转录（count!=0∧index<count 无符号 JNC、门拒静默零写）＋
  `row_name_chain` 纯核＝Play 循环 0x6f2c3380..0x6f2c33a4 转录（文本源偏移单源 join
  `metadata_preload::slot_fills`=+8+i*0x6c）；同段钉 `ROW_NAME_PLAY_STATION=0x6f2c3399`/`PANE_GS_PTR_OFF=
  0x2e4`/RTTI 双标签 VA（out2=ForceData 0x6fb89068/out1=PlayerData 0x6fb8904c）＝out 域归属定谳随注；
  `PlayMetadataPreload` doc 补 out1/out2 归属。「0x6c→9B 槽记录」勘正形随增补 E 维持（分派壳域与 9B
  域分离承载）。
- **②fill_band 生产接线（事实㉑消费＝R199 成因定性闭账）**：`crates/war3/src/glue/loadingpump.rs`
  `LoadingScreenRt::attach_band_filled_gated`＝近战路门臂全序（`[stat+0xa0]` 显式输入→bit9 门
  〔BAND_GATE_READ 0x6f2bd879-88f；门拒 BandGateSavedGameSkipped 结构化返 None〕→生产站 BAND_CTOR_CALL
  0x6f2bd92b（站字节 e870d70200→0x6f2eb0a0 转移算术入套件钉）调 `fill_band`→就绪观察者注册
  OBSERVER_REG_CALL 0x6f2bd940（填装后序）→`LoadingEvent::BandFilled{flag,titles,rows}`）；R149 门形
  `attach_band_gated` 保留并存零改动。臂序站前 `call SetText` 实参域未逐句＝沿留不建模（doc 钉）。
- **③三链承载注记（事实㉒消费）**：`crates/war3/src/glue/netglue.rs` 新重建链段＝`SLOT_SETUP_REBUILD=
  0x6f282b40`＋带域 {+0x14/+0x1c/+0x20}＋注销 tag 串 `'.?AUSLOT_GAMESETUP_WAR3_0003_Net@@'`＋三站全谱
  {0x6f281441 -loadfile/0x6f28186f 下载初始化/0x6f2c32be Play＝loadchain 侧 SLOT_SETUP_PLAY_STATION 对合}
  ＋活跃支逐槽写方表（+3/+4/+5→6f286d70/+6/+8 五 VA）＋常量写 {+0..1=0xff00/+2=0/+7=1}＋条件写
  （rec+3==1→+8=2）＋尾段缺省 9B {0xff00,0x1600c0c,100}（+6=0x60 vs `SLOT_GS_LIVE_DEFAULT` 存档面 +6=
  0x20＝两面唯一异字节）＋存档面归一（0001@7B→9B/0002@8B→9B）doc join；显示面读源＝
  `fdf/slot55/loading_targets.rs` `GS_SLOT_GETTER=0x6f1c3330`/`GS_SLOT_TABLE_OFF=0x58`＋`BAND_CTOR` doc
  挂生产站接线注＋`loading_band_fill.rs` 模块头②增补 E 锚段。
- **沿留移交（增补 E 沿留原样维持）**：GS 单例 +0x17c/+0x180 行文本帧表构造方未逐句（`GsRowNameBand`
  表条目显式输入投影，不冒充构造方）；CGameState 槽对象域（team/race/handicap）写方＝会话/联机面；
  `FUN_6f2d8500` 原样。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：新套件 `crates/war3/tests/
  slot55_band_chain_e0287e.rs` **7/7**（摘要 sha256 `bcf71e47…f28` 对合＋C1–C7 钉值行＋分派壳门序/无符
  号越界/行名串链 join＋门臂三锚/站字节转移算术/门谓词真值＋生产流门拒/生产形〔2 人 1 队旗 1 标题 1
  「队伍1」〕/BandFilled＋9B 链全谱/两面唯一异字节/stride join＋显示面旗式输入驱动）；同域回归
  loadchain_e0338 10/10、slot55_loading_e0165 11/11、slot55_loading_band_e0287b 23/23、
  menu_lmload_savedgame_e0338 6/6、menu_misc_ev3_consume1 11/11、glue_netglue_e0109 5/5、
  glue_netglue_cases_e0109_e0200 3/3、glue_cases_skirmish_e0229 16/16、glue_bnet_e0118 4/4＋lib
  loadchain 23/netglue 8/loadingpump 7＋`cargo check -p war3 --lib` EXIT=0 零警；rustfmt 触及六件二跑收
  敛幂等＋行尾守恒（新套件纯 LF；netglue/loading_targets 纯 CRLF 盘面 blob LF 守恒；loadchain/
  loadingpump/loading_band_fill 纯 LF）。**继承红两件（非本窗域零触碰零卷入）**＝
  game_session_pause_play_e0213_e0229 编译红（218ceacb R191 PlayRequest 增 `game_type_flags` 未同步该
  套件＝移交欠账）＋mapload_e0212 8 红（`std::env::temp_dir()` 根写容器 code 5＝2026-12-10 环境护栏既
  知，WSIM-W8 R245 同报非本刀引入）。
- **班中自检红**：3 笔全自身笔误（Rust `~`→`!` 编译红／assert! 格式串 `{0xff00…}` 未转义／门谓词手抄
  「先取反后移位」与场景「2 人 1 队旗值」两处手抄错经机械对拍当场抓获按证据改——手抄公式须对拍纪律第
  五例），修正后全绿。
- **账目**：`docs/evidence/e0287.md` 消费注记四（纯 LF 追加 659→705 行）＋本节（纯 LF 追加）＋
  `docs/tracks/tr-prefs.md` 前沿行 1:1 替换（盘面纯 CRLF 12 行〔11 CRLF＋尾空〕守恒 bare 0）＋任务记录
  `.zcode/plans/prefs-band-w-20261212.md`（新件纯 LF）＋新套件一件。EVIDENCE.md/TRACKS.md 不在文件域
  （索引 token 归收班窗，R186/R189/R224/R242 先例）；`evidence_index_format` 未跑＝索引表未动。他窗在途
  件（render walk/mod、tick_exec/state.rs、audio.rs、audio_sm_console_e0279.rs、tests/common/
  native_ledger.rs、WSIM-EV11 ws18 系 evidence、plan-sess_30216a08）零触碰零卷入。

## R201（2026-12-12）MENU-EV21 prefs 线沿留取证窗（tr-prefs 纯取证窗；消费 E-0287 增补 E 沿留四项＋E-0338
未决 6；REA 七批 job menu-ev21a..g 共 32 调用；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn、
零 crates/ 触碰；基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账
末节实读 R200＝任务书快照一致零转窗＝顺延实取 R201；开工 HEAD f22ffcbd，班中并行窗（WSIM-EV11/audio-ev7 系）
零冲突零卷入）

- **①行文本帧表构造方定谳（E-0287 增补 F 事实㉓＝增补 E 沿留①闭合）**：构造链三级＝屏 5 `FUN_6f2bfcd0`
  `[pane+0x2e0]`/`[pane+0x2e4]`＋屏 11 `FUN_6f2bcd60` `[pane+0x1f8]` 三域全由工厂 `FUN_6f0909c0(0,0,0)` 产物
  （调用站接收者 ECX=0x6f979f80 工厂全局）→守卫→核 `FUN_6f090750`（mgr+0x100 回调）→**CTeamSetup ctor
  `FUN_6f2890a0`**（基 `FUN_6f0a0b80`＋双 vftable＋[+0x168..+0x190] 清零含 +0x17c/+0x180＝帧表空起）；**行文本帧表
  构造方=`FUN_6f2998f0`**（1612B，E8 恰 1 站 0x6f29a5b7∈`FUN_6f29a520`＝唯一生产站）：GS 9B 带 [GS+0x20] 按
  rec+4 team 字节分组→每新势力行 `FUN_6f0a9560(0)` 建帧→初始文本 `Ordinal_501(forceTable+8+idx*0x6c)`（与 Play 面
  行名串链同源）→SetText→**条目 {+0=行号,+4=CTextFrame*} 8B 双写＋[+0x17c]++**（容量 [+0x178]/块 [+0x184]/
  `FUN_6f29a360` 扩容）＝8B 条目结构补全（增补 E 事实⑳「条目+4」半形）。
- **②「GS 单例 +0x17c/+0x180」命名勘正（增补 F 事实㉔）**：GS ctor `FUN_6f27ed60` max dword 0x2c→对象 0xb4
  （E-0109 对合）＝GS 无 +0x17c 域；行名分派/行创建接收者=[pane+0x2e4]=**CTeamSetup 容器实例**非 GS 单例；
  R200 `PANE_GS_PTR_OFF=0x2e4`「GS 单例」语义名勘正候选归消费窗（VA 不变）。委托注册 `FUN_6f29a860` 体级＝
  接收者 ECX 未用、getter→GS vt+8 十对（E-0102 事实⑦ 体级坐实）。
- **③CGameState 槽对象域写方族定位（增补 F 事实㉕＝增补 E 沿留②闭合，两级）**：上行＝GS 带四施加包装
  `FUN_6f286030`(+5 色)/`FUN_6f286670`(+4 队)/`FUN_6f286260`(+6 种)/`FUN_6f286190`(+8 分)（keybodies 在库零重证，
  GS case 槽驱动＝E-0109 事实⑥/E-0200）；下行＝`FUN_6f282510`（E-0266 raw A 体级本窗提取）：E8 恰 1 站
  0x6f280b67∈`FUN_6f280690`（E-0266 未决②宿主），域写映射 +0x25c=XOR 保 bit6/+0x264=rec5 色/+0x268=rec3 状态/
  +0x26c=rec7 旗标/+0x270 活跃/team→`FUN_6f1bf6b0`（≠0xc）或 0xc→+0x270=2/handicap→+0x298 接口 setter＋12 dword
  缓存批写 DAT_6fbe4238+0x2c0。E-0266 两件读法勘误候选归其归属窗（6f1bf6b0 实参=team 非 handicap／+0x298=
  对象内接口指针非 vtable 槽）。
- **④9B 两面缺省 +6 字节差语义定谳（增补 F 事实㉖＝增补 E 沿留③闭合）**：+6=race mask{1,2,4,8}∪0x20 随机
  ＋bit6=0x40 锁位三重体级（写面 286260 `|=0x40` 粘滞／下行 282510 +0x25c XOR 保位／CPlayerSlot setter 29cd20
  +0x188 原值存＋`&~0x40` 刷新，e277r 在库）⇒**重建面 +6=0x60＝随机＋锁位／存档面 +6=0x20＝随机未锁**，两面
  唯一异字节=0x40 锁位；UNPROVEN 收窄＝锁位业务级 UI 门（哪一交互置/清 0x40）未逐句。CPlayerSlot ctor
  `FUN_6f288f00` 缺省 {+0x188=0x20/+0x194=100/+0x198=0xff}＝9B 缺省同构对合。
- **⑤FUN_6f2d8500 原样核体级闭合（增补 F 事实㉗＝增补 E 沿留④/E-0338 未决 6 闭合）**：E8 零/dword 恰 1=
  0x6f9843d0＝CSkirmish 主虚表 0x6f9843a4+0x2c 槽 11（E-0064 对合＋read_bytes 三覆写全对合）＝Play 钮 handler：
  `[+0x16c]` 地图路径门＋GetTickCount 300ms 防抖→`FUN_6f2c3160(this+0x16c)`→清标志→尾 `FUN_6f0a2300` 基类直通。
- **验证**：零桥探针 `evidence/parsers/probe_menu_ev21_rowband.py` **47/47 PASS**，`--write`/`--check` 双跑同哈希
  sha256 `732252f3a8cc64a622b2059c6d24a9f330b654604b95515cc571b61a9b3b953f`→摘要 `evidence/summaries/
  menu-ev21-rowband-ctor.txt`；班中自检红 6 全自身钉值/脚本笔误（探针锚形 4＋detail 非串 2）修正后绿；另班中
  事故一笔＝python -c 内联追加脚本含反引号被 bash 命令替换剥离（e0287.md 尾部一度损坏）→按原界字节截回 705 行
  后改 Write 工具落文本＋脚本文件追加重做，终态 705→779 行纯 LF 守恒（此坑补记记忆）。
- **账目**：`docs/evidence/e0287.md` 增补 F（纯 LF 追加 705→779 行）＋`docs/evidence/e0277.md` 增补注（纯 LF 追加
  394→406 行）＋本节（纯 LF 追加）＋`docs/tracks/tr-prefs.md` 前沿行 1:1 替换（盘面纯 CRLF 守恒）＋任务记录
  `.zcode/plans/menu-ev21-20261212.md`（新件纯 LF）＋evidence/jobs 七件＋evidence/raw 七件＋evidence/parsers 探针
  一件＋evidence/summaries 摘要一件。EVIDENCE.md/TRACKS.md 不在文件域（索引 token 归收班窗，R186/R189/R224/R242
  先例）；evidence_index_format 未跑＝索引表未动。他窗在途件（render walk·mod／tick_exec state.rs／
  game_session_pause_play 套件 M 件＋audio-ev7 系未跟踪件＋plan-sess_30216a08）零触碰零卷入。
- **沿留移交（R201 起）**：锁位 0x40 业务级 UI 门未逐句（置/清交互点）；CPlayerSlot 十帧绑定面（+0x19c..+0x1c0
  帧指针来源＝pagebind 面）未逐句；`FUN_6f29a690` 内 `FUN_6f282960`（接收者=[GS+0x2c] 通道对象）可编辑性查询
  语义未逐句；`FUN_6f280690` 11603B 逐支（E-0266 未决②原样）；`FUN_6f2bfcd0` 四容器域 [+0x2e0/+0x2ec/+0x2f8]
  对象类属（另三工厂产物身份）未逐体；FUN_6f2e1400 装载后置序（E-0338 G3 语境）未逐句。

## R202（2026-12-12）DOTA-START-W 用户报障定因修复窗——「点击 dota 的开始游戏，没有倒计时，倒计时结束没有出现
游戏界面的 loading 页，也没有进入游戏」（tr-glue 菜单→世界交接链＋game_client 组合根；纯消费写码窗零 REA job
零新 E-ID；本机发布包 `dist/game-client`〔源提交 afedef6d〕离屏驱动机械复现；零 War3.exe 启动/attach、零运行期
探针、零视觉判读、零 unicorn；基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll
`e04d1716…0c3a`；开工台账末节实读 R201＝顺延实取 R202；开工 HEAD afedef6d，班中并行窗（WSIM-W9／
AUDIO-W9·W10／E-0340EV2／对局线 world_runtime 在途件／docs 索引窗）零冲突零卷入；任务记录
`.zcode/plans/menu-dota-start-20261212.md`）

- **①复现与定因**：`.local/pkg-r171-20261210/drive_a.py` 配方对发布包走 主菜单→局域网→创建游戏→Play→大厅→
  StartGameButton（`.local/dota-start-20261212/lan-a.log`）：按钮命中、切屏 1、交接登记均正常，随后
  `GPU-FAILED stage=event-loop kind=RecreationAttempt`＝进程退出码 5。根因两条——(a) **世界相位二次建 winit
  `EventLoop`**（`menuflow/window.rs:307` 菜单相位已建；`bin/game_client/windowed.rs:742` 世界相位再建；winit
  0.30.13 每进程仅允许一个事件循环）＝纯工程缺陷：经菜单交接进世界的在窗链路在真机上此前从未跑通（R185／R190／
  LMLOAD 的 e2e 均为 lib 内断言、不建窗）；(b) **装载屏零停留**：装载帧泵（`pump_loading_tick`／
  `loading_complete`，E-0271④／E-0287 增补二 事实⑮ 模型）在库内零生产调用点，窗口层以 `play_handoff.is_some()`
  为菜单相位终止条件⇒切屏 1 同帧即交接（`REFRESH-FRAME epoch=105 quads=23`＝装载屏只提交 1 帧）。
  「倒计时」另查＝证据空洞（见⑤）。
- **②修复（消费 E-0338 G2/G3-4＋E-0271④＋E-0287 增补二 事实⑫⑬⑮＋E-0238⑦＋E-0012/E-0139，全部在库）**：
  库侧——`menuflow/loading_hold.rs`（新）`LoadingHold` 停留泵〔首帧 `+0x1ec` 写站（槽55 体首句）→case1 预算
  消费一次（GameStart `0x4009007e` 到达形＝启动体 `FUN_6f2848d0` 体内自送站 `0x6f28490e`）→每帧 tag2 定时到期
  检查→case2 完成体〕＋`runtime/loading.rs::loading_budget_timer_expired`；`window.rs` `MenuApp` 增托管形
  （`hosted`／`handoff_hold`／`world_ready`）＋`FrameExit`／`frame_exit_decision`〔非托管形逐位等价于改前
  `exit_now`；托管形交接在案＝装载屏停留不退出循环，停留期诊断预算不终止菜单相位〕；`window/frame.rs` 主帧尾
  Hold 分支每帧驱动停留泵；`window/phase.rs`（新）`MenuWindowPhase` 托管菜单相位〔事件臂原样转发、交接取走、
  放行门、窗口句柄交出、退出码输出面与 `run_windowed` 逐行等价〕；`menuflow.rs::assemble_window_phase`（不建
  事件循环）。组合根——`world_build.rs`（新 622 行）`launch_world`＝原 `real_main` 0b–5 段按行号机械搬出（函数体
  零手抄，仅三类机械改写：失败出口改 `Err(码)`、`Err(code) => return Err(code)`、窗口模式选择器实参
  `args.sw_window || hosted_window`）；`phase.rs`（新）`PhaseApp`＝本进程唯一 `ApplicationHandler`〔菜单相位→
  `about_to_wait` 取交接→同步世界装配→放行→复用菜单窗口切世界相位〕＋`run_windowed_menu`＝本进程唯一一次
  `EventLoop::builder().build()`；`windowed.rs` `WindowSource{Create,Reuse}`＋`client_app`／`finish_windowed`／
  `print_windowed_mode`／`window_gpu_failed` 抽出；`main.rs` 1176→672 行三入口分派（`--map` 直进／在窗菜单托管／
  无头菜单），后两者以外的装配序、结构化行与退出码不变。**不加人为最短停留**（装载屏拆除条件静态未证＝
  E-0238 未决⑤／E-0338 未决8）：世界装配完成即交接。在库 raw 直读一条（零新取证）：
  `out-20261116070630-e0238b-progresswriter-e7h7.json` 的 `0x6f2bd430` 伪码——预算 `+0x1f0` **只在 `+0x1e4!=0`
  （自定义装载屏）支内计算**（近战支不写＝ctor 清零），三段文本缓冲 2048／13007／97。
- **③验证（如实）**：`cargo check -j 2 -p war3 --lib --bin game_client --features render`＝`exit=0` 零 warning
  （改前基线同形零 warning）；rustfmt 十触及文件临时副本比对全 clean。**未做**：新增单测 5 个未执行且其
  `cfg(test)` 目标未经 cargo 编译覆盖（班中自审改回一处自身错断言：满标度直投计数 0→1）；触及域回归套件未跑；
  **修复后的「点开始游戏→进游戏」链路未实跑**（没有任何含本修复的 exe 在窗口上跑过）；全量未跑（多窗口令）。
  运行期未验证风险点：(a) 同一窗口句柄上重建 wgpu surface 无先例（回退＝`take_window` 返 `None` 走自建窗口支）；
  (b) `about_to_wait` 内同步世界装配阻塞事件循环（发布包复现读数 DotA 装载核 <1s）；(c) 停留时长＝产品世界装配
  耗时（原版＝原版世界初始化耗时，更久）。
- **④构建受阻与副作用（如实）**：release 构建（同发布包特性集）五次尝试均在 `freetype-sys` build script 重跑处
  失败——`cl … error D8050 无法执行 c1.dll`／手工复现 `c1: fatal error C1083 … "_CL_xxxx": Permission denied`；
  探针（`build_env_probe.py`）＝**同一** `build_script_build.exe` 在 `target\` 内原路径运行失败、拷到 `D:\Temp`
  下运行完全成功，TEMP 位置无关⇒拦截按可执行文件路径生效（本机环境现象，与在册「target 内禁执行测试 exe」
  同族，成因未定不归因）。**副作用**：首次失败尝试（经 `.local/split-w-20261211/msvc_cargo.cmd`，带
  VCINSTALLDIR）使 cargo 把 release 构建链 freetype-sys→freetype→war3 四个指纹文件置 dirty（0 字节 10:49，
  原因行 `the env variable VCINSTALLDIR changed`）——此前出包命中 12-03 缓存不触发 build script，**此后下一次
  release 出包（同特性集）会重跑 freetype-sys build script，在当前机器状态下会失败**；debug 侧未受影响。恢复
  路径＝出包同环境让该 build script 成功跑一次，或 `CARGO_TARGET_DIR` 指到 `target\` 之外冷编一次。**用户令
  （2026-12-12）「不要重复打包占内存了」**——已停、探针临时目录已删、未出包（`dist/game-client` 仍为旧包）。
- **⑤沿留移交（R202 起）**：**倒计时 UI 面＝证据空洞待取证**（在库仅网络层 E-0325 事实⑦：Router 倒计时对
  `0x6f8755a0`、0x0A→状态 5／0x0B→状态 6；缺 Router 倒计时对分支结构、`[client+0x80]&0x100000` 旗语义与
  `0x6f8649c0(5000ms)` 定时消费方、倒计时显示面〔所在屏／帧名／文本键／取消钮〕FDF/资源零证据、host 本机
  client 呈现路径）；`+0x1e4` 生产输入（值源＝地图元数据装载屏路径非空，w3i `+0x44c` 语料锚 DotA 实读
  `LoadingScreen.mdx`，引擎写方链 `FUN_6f76e060`→0x104 缓冲体级未逐）；预算文本源（三段装载文本取串链）与
  近战支预算=0；装载屏呈现内容（复现读数 `quads=23 textures=3`：自定义装载屏背景／标题／正文／进度条值→
  画面）；装载屏拆除条件与原版各站耗时（运行期，他机）；装载与世界装配串行化（原版＝内联泵门逐站重绘）；
  实跑验收待构建通道恢复（驱动 `.local/dota-start-20261212/drive_dota.py`）；**勘误候选**（归 E-0338 归属窗）：
  E-0338 G2 表把 `0x6f2bd9a3` 裁决「真发送」，与 E-0287 增补二 事实⑬／E-0271 事实①（`FUN_6f30eda0`＝观察者
  注册 thin）读法冲突，本窗按「槽55 尾＝注册、GameStart 由启动体自送」接线。EVIDENCE.md／TRACKS.md 索引 token
  归收班窗。
## R203（2026-12-12）MENU-EV22 对局开始倒计时 UI 面纯取证窗（tr-glue 待取证⑨＝R202 登记空洞清账；E-0341 新档；零 crates/ 触碰）——基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R202＝快照一致零转窗顺延实取 R203；开工 HEAD e18adccc 哨兵 clean；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台

- **查库先行**：E-0325 事实⑦（网络倒计时对/Client 0x0A·0x0B）/E-0325 ⑤（slot55 绑定）/E-0334 MENU-EV10·EV11 §D（CTimerTextFrame tick 链——`[0x6f950d8c]=1.0f` 同址 join）/e0340.md ⑤（0x6f29d380 条件 setter 组）/E-0209（TimerDialog 帧族 0x1a012d）/E-0253（Create·SetTitle 两体）/e0211-natives.txt（native 全表）/E-0100/E-0246/E-0130/E-0279——命中共 10 档全引用零重证。
- **REA 7+1 job（46 调用零 isError，raw 全入库）**：ev22a（15：倒计时对 0x6f8755a0/0x6f86e3f0/0x6f8649c0/0x6f864b80/收 0x0A·0x0B 全体＋callers＋TIMER_COUNTDOWN·ChatroomTimerTick xrefs＋TimerDialog 缺口 7 native＋CreateTimerDialog 绑定核 0x6f21a770＋SetTitle 写方 0x6f3b44c0）／ev22b（36：显示方法 0x6f2dd3d0＋Router 收包体 0x6f872da0＋大厅泵 0x6f875f30＋helper 6 体＋截止域写/清 caller 8 体＋旗 imm32 形 14 式普查全零）／ev22c（34：tick 体全量汇编＋分派器 0x6f2d1b70 case 全表＋helper 5 体＋+0x1bc 计数域写普查〔带外＝构造零基〕＋0x100000 imm 族普查〔句柄基噪声域标注〕）／ev22d（16：常量族 5 f32 直读＋`FUN_6f7c0480` caller 普查〔case6=武装站在列〕＋StartGame 臂 0x6f2dc570＋`FUN_6f09dd80/6f28eb00/6f2821e0/6f286d20`＋case 族 10 体＋旗 OR 形修正 ModRM 普查恰 2 站）／ev22e（3：`FUN_6f85cde0`〔旗置位主站/会话挂接装载体〕＋`FUN_6f28d4d0`＋case3 超时链＋`FUN_6f2e1400`＋provider getter）／ev22f（29：`FUN_6f30f960/6f28e9f0`＋观察者接口表 96B 直读〔CTeamSetup.h 邻接+首槽+分派器 slot4〕＋`+0x16c` cmp 形普查 28 式）／ev22g（2：netclient band disp32 `6c 01 00 00` 恰 5 站＋两 glue 站体排除）／ev22h（1：**看门狗 `FUN_6f85a9b0` 全形**＝+0x16c 唯一读对）。
- **定谳四件**：①倒计时对＝同体背靠背（0x0A→state3→时间戳→`vt+0x4c` 回调→FileInfo 列表清账→0x0B），网络层瞬时过场、可见倒计时在 glue 层；②旗 0x100000＝NetClient「持图/带地图校验」标记（全映像恰 2 置位站 `FUN_6f85c360/6f85cde0`，param_9→+0x278 map-check 记录；消费=0x41 发送门+看门狗 10ms 门），5000ms＝+0x16c 截止戳（非回调定时器），看门狗 `FUN_6f85a9b0` 到期+下载记录 +0x3c 未清+状态<4/供者亡→`FUN_6f1645b0` 拆除；③**显示面＝CTeamSetup（屏 11 团队面板）1 秒 tick**：分派器 0x6f2d1b70（观察者接口表 0x6f982f88 slot4，CTeamSetup.h 路径串邻接）case6 武装（1.0f tag2 自重臂＋6.0f tag3 保险）→tick `FUN_6f2dd3d0`（+0x1bc 计数，remaining=6−counter，trunc(+0.5f) 四舍五入秒）→`TIMER_COUNTDOWN` 取串格式化→CTextArea +0x1fc（ChatTextArea 同域）追加＋`ChatroomTimerTick` 播音；remaining==3 触发 `vt+0x10c(0)` on +0x218＋`0x400b0069` 事件＋观察者清扫环；remaining==2 对 +0x1f8 广播/清位；超时 case3→`FUN_6f852150`；④语料面：TIMER_COUNTDOWN=GlobalStrings.fdf（War3Patch/War3xLocal 行同 sha256 `c4cdd753…`＝`|Cffff0000游戏将在|R%d|Cffff0000秒后开始…`；war3.mpq 旧行 `60c33920…`）；ChatroomTimerTick=UISounds.slk SoundName（war3 Y8/War3x Y9，File=BattleNetTick.wav，Dir=Sound\Interface\，Vol=80）。「取消钮」＝显示面负观察（无独立取消帧；slot55 既有 CancelButton=退房族 case1）＝未决⑥。
- **TimerDialog native 体级收口（任务④）**：9 native 全表 VA 在档（e0211-natives）；本窗补 7 体＋CreateTimerDialog 绑定核 `FUN_6f21a770`（AGILE→`[dialog+0x28/0x2c]`）＋SetTitle 写方 `FUN_6f3b44c0`（度量对→折行 0.1f→`FUN_6f0aa130` SetText）——e0253 未决⑫ 收口；对局帧族 E-0209 在档复引零重证。
- **验证**：零桥探针 `evidence/parsers/probe_menu_ev22_countdown_face.py`（`1cad1034437c17a5…`）→`evidence/summaries/menu-ev22-countdown-face.txt`（`0ac8e21fe4c8a656…`）**53/53 PASS、--write/--check 双跑逐字节同哈希**（tick 体 14 字节锚＋7 call 站＋vt+0x10c 形＋常量族 5＋分派器表 3＋旗 OR 普查 2＋截止域 5 站＋MPQ 语料面 10）；全量未跑（多窗口令 2026-12-05；纯取证窗零 crates 触碰故 cargo 不适用）。
- **账目**：docs/evidence/e0341.md（新档）＋evidence/parsers/probe_menu_ev22_countdown_face.py＋evidence/summaries/menu-ev22-countdown-face.txt＋evidence/raw/ 8 份＋.zcode/plans/menu-parity-ledger.md（本节追加）＋docs/tracks/tr-glue.md（待取证⑨ 状态行＋前沿行）＋.zcode/plans/menu-ev22-20261212.md（任务记录新件）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗。
- **未决登记（E-0341 九件）**：①vt+0x4c 归属类/槽＋[router+0xe4] 前序写方＋FUN_6f154e00/6f154da0 语义差；②旗 0x100000 两级承载逐对象归属；③观察者接口表 0x6f982f78 接口类名与对象链；④FUN_6f852150 体级；⑤[+0x214]/[+0x218] 两对象身份；⑥倒计时专用取消站；⑦TimerDialogDisplay/SetSpeed/颜色对四体；⑧FUN_6f28d4d0/6f28eb00/6f28e9f0 广播域成员逐站；⑨Router 0x6f872820 内 +0x16c 站语境。
- **并行窗避雷对账**：WSIM-W10 域（attack_chain 系 M 在途、e0340/e0247、battle 台账、tr-battle）／AUDIO-EV9 域（e0279、audio 台账、tr-audio、evidence audio-ev9 系）／render walk·mod、tick_exec state M／menuflow/**（DOTA-START-W 已收班件形保持零触碰）——全程零触碰零卷入；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰。

## R204（2026-12-12）LOADCHAIN-EV5 装载会话执行链余项续取证窗（tr-glue 待取证⑧余项清账；E-0338 增补 EV5；零 crates/ 触碰；零 REA job〔空洞为字节级，零桥 capstone 覆盖＝EV2/EV3 先例〕）——基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R203＝快照一致零转窗顺延实取 R204；开工 HEAD 6b375c82 哨兵 clean；任务书同名坑＝R173 已有 LOADCHAIN-EV3〔先行落库〕按并行窗同号配方改号 EV5＋探针/摘要前缀 e0338ev5·loadchain-ev5 同步；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台

- **开工对账四件定级**：①MM case0x16 fire 站＝EV2 增补②＋EV3 增补①② 双窗已闭（零重证引证）；②FUN_6f281770＝E-0109 e109c 伪码 77 行在档但汇编字节面/caller 普查空洞＝真余项，FUN_6f2d8500＝MENU-EV21 事实㉗ 已闭（零重证）；③环内余体＝EV2 S2.1–S2.12 全谱在档＋FUN_6f056e00＝E-0141 指令级在档（零重证引证）；④FUN_6f1c2a90＝E-0177 体全录在档、FUN_6f2c6d60＝E-0126 case-d 流在档（字节钉补证＋勘补）。
- **定谳四件**（详 docs/evidence/e0338.md 增补 EV5）：②FUN_6f281770 体级 0x6f281770..0x6f281902（105 条 ret 4＝thiscall+单栈参）七级门链站序全钉＋+0x610 值经 EDX 进 FUN_6f30da70（EV2③ 13 站数据流补钉）＋错误支勘正 FUN_6f30e9c0(ecx=7,edx=0,[this+0x2c])（伪码 in_ECX[0xb] 读法勘误候选）＋旗标字 rec+0x34 双位提取 neg/sbb→FUN_6f282b40(bool{4,18,22},0,bit18)＋fire 事件栈 {vt=0x6f9754bc CEventChangeGameSetup,0,0,0}→[vt+0x10] 槽4（VA 首钉）＋caller 恰 1 站 0x6f284193∈FUN_6f284140（this=GS ECX 继承＝站前零 call 零 ECX 写；[GS+0xa4]=[evt+0x14] kind 门＋栈参=param_1+0x120）＝**未决6 闭**（6f2d8500 半＝MENU-EV21 事实㉗ 引证）；④FUN_6f1c2a90 双 caller 字节落位（E8 0x6f2ee615∈FUN_6f2ee590＋E9 尾跳 0x6f1c2a7f∈FUN_6f1c2a10）＋+0x324 门 0x6f1c2b0a→FUN_6f1c2330 站 0x6f1c2b15（E-0177 读法字节钉）＋FUN_6f2c6d60 体级全转录 0x6f2c6d60..0x6f2c6dcd（census E8 恰两站＝0x6f2d2a28∈FUN_6f2d2950 DISPATCH_SCORE_SCREEN＋0x6f2d79a0∈槽21 FUN_6f2d7970；**勘补＝FUN_6f1c2330 返 0 裸 ret 早退支 E-0126 未录**；旗 &=~1/|=1 字节形 `8325 e862b66f fe`）＋FUN_6f1c2330 E8 恰 3 caller {0x6f1c2b15, 0x6f284863∈FUN_6f2847f0 就绪门, 0x6f2c6d9d}＝**未决4 闭**＝G2 开战提交衔接三 caller 全字节落位。
- **验证**：零桥探针 `evidence/parsers/probe_e0338ev5_loadchain_ev5.py`（`840c131e…7fba21e`）→`evidence/summaries/e0338ev5-loadchain-ev5.txt`（`44f9845c…4bcbf51a94ca3`）**41/41 PASS、--write/--check 双跑逐字节同哈希**（G0 双 sha256＋S1 体级 25 检〔extent/15 直调站+1 间接 fire/门拓扑 0F84 rel32/错误支 8 字节/旗标字 13 窗/fire 事件栈 10 窗/post-fire 13 窗/this-arg/caller 继承窗/census/raw 域 11 标记〕＋S2 caller 字节 4 检＋S3 体级 7 检＋S4 census＋S5 引证对拍 2 检）；首跑 38/41 三笔全自身脚本笔误（jcc 0F84 rel32 误读 rel8/切片越位/head16 期望串多一 00）修正后全绿；全量未跑（多窗口令 2026-12-05；纯取证窗零 crates 触碰故 cargo 不适用）。
- **账目**：docs/evidence/e0338.md（增补 EV5 节＋未决更新，纯 LF 追加）＋docs/evidence/e0271.md（交界注记＝未决②销案互链，纯 CRLF 追加）＋evidence/parsers/probe_e0338ev5_loadchain_ev5.py＋evidence/summaries/e0338ev5-loadchain-ev5.txt＋.zcode/plans/menu-parity-ledger.md（本节追加）＋docs/tracks/tr-glue.md（⑧ 余项清账注＋前沿行前置）＋.zcode/plans/loadchain-ev5-20261212.md（任务记录新件 LF）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗（其 M 件＝索引窗在途域零触碰）。
- **并行窗避雷对账**：E-0340EV3 域（evidence e0340x/y/z jobs 在途未跟踪）／COUNTDOWN-W 域（menuflow/lan/countdown.rs 在途未跟踪）／render walk·mod、tick_exec state M 件／EVIDENCE.md、TRACKS.md M（索引窗域）——全程零触碰零卷入。
- **未决登记**：E-0338 未决7（速度分类业务语义名＝数据面）／未决8（跨线程＝运行期）原样；LMLOAD-EV ①–⑦；EV3 新增沿留低优（FUN_6f852150／FUN_6f09f000／7d 族其余送达码臂逐体）；新登记小项＝FUN_6f30da70/6f283400/6f282140/6f282b20/6f282b40 门链被调族体级沿留＋0x6f9754bc vftable 邻域与槽4 消费端；E-0109 伪码两处签名伪影勘误候选（void(void) 头／错误支 in_ECX[0xb]）归其归属窗裁定。

## R205（2026-12-12）COUNTDOWN-W 对局开始倒计时显示承载消费窗（消费 6b375c82 E-0341 事实③④＝R203 定谳面落产品承载；零新 REA job 零新 E-ID；菜单线纯消费写码窗）——基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R203＝快照一致零转窗顺延拟取 R204；班中收口对账＝并行窗 LOADCHAIN-EV5 已先落库取 R204（88ae39f8，其提交明注本窗 countdown.rs 在途件零触碰）＝按并行窗同号配方改号实取 R205＋取号错开注记；开工 HEAD 6b375c82 哨兵 clean；查库先行＝e0341.md 事实③④现文＋摘要 menu-ev22-countdown-face.txt（0ac8e21fe4c8a656… 53/53 双跑同哈希）＋menuflow 相位壳/LoadingHold/loadingpump/CaseTimer 域/chatroom 载体/click_stations 单源全在档零新证；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台

- **消费对账**：EV22 ④ 登记「相位壳跳过屏 11 tick 面（只登记不改码）」现读未消费＝保号补承；四 StartGame 驱动点既有断言「点击即切屏 1＋交接在案」＝本窗按事实④ host 呈现路径改形（武装保持屏 11→倒计时泵驱动→完成支切屏）；R202/R203 的交接两源同交接（E-0338 LMLOAD-EV S6）与带门语义原样保持零改动。
- **承载落点**：新 `menuflow::lan::countdown`＝①`ChatroomCountdownState`（`+0x1bc` 计数域 f32＋武装位；arm=case6 零基起步/tick=FUN_6f2dd3d0 转录/reset=退房回 ctor 形）＋②`CountdownTickOutcome`（remaining_rounded=trunc(remaining+0.5f)＝cvttss2si_i32〔E-0100 FUN_6f7712e0 形〕；at_three=3.0f/at_two=2.0f comiss 相等判；completed=jc fall-through 支 remaining≤0）＋③`PendingChatroomStart`（Host{game_type_flags}/Client 两载荷）＋④`format_countdown_line`（Ordinal_578 首 `%d` 替换；miss 空串＝引擎 dest 清空面）＋常量族五 f32（6.0/1.0/0.5/3.0/2.0——0x6f9654d8/0x6f950d8c/0x6f950d88/0x6f95fe7c/0x6f95ad98 位型对合）＋TIMER_COUNTDOWN_KEY/ChatroomTimerTick 名串——浮点全走 CONVENTIONS §1 单源（math::softfloat soft_add/soft_sub＋math::cvtt）。引擎定时器本体＝既有 CaseTimer `(screen=11, tag=2)` 域（arm_case_timer 布防/自重臂/拆防＝FUN_6f7c0480/6f7c0420 形；E-0170「tag 即 case 号」）。
- **接线四件**：①`(11,0)` 臂重写——点击→countdown.arm＋tag2 1.0f 布防＋COUNTDOWN-ARM 结构化行→**屏 11 保持不即切**；下游四段（loading_gate_pending 栅前登记→`switch_with_audio(1,"lan-chatroom-start")`→loading_request_chain→PLAY-REQUEST-REGISTERED 两源同交接）整体移挂完成支新 `finish_chatroom_start`；多人 `host_start_game()` 保持点击即时（事实① 0x0A/0x0B 同体背靠背瞬时过场＝网络面不等显示链）。②新增 `(11,2)` tick 臂＝armed 门（杂散派发＝拆防登记零显示）→countdown.tick()→完成支（COUNTDOWN-DONE＋finish_chatroom_start）／tick 支（TIMER_COUNTDOWN 格式化→chat_area.append〔FUN_6f0b5a40 形〕→`play_click_sound("ChatroomTimerTick")`〔FUN_6f33bc20 形〕→COUNTDOWN-TICK 行→at_three/at_two 登记行〔未决⑤/⑧〕→tag2 自重臂）；画面重走＝外层 pump_case_timers fired>0 门与 pump_batch 尾站既有 refresh 单源零新增。③客机 `GameStarting` 臂同形（屏 11 在场→武装＋pending Client→完成支 `switch_with_audio(1,"lan-client-start-0x0b")`；非屏 11 语境既有即切面保持）＝事实④ 全员同链。④`MenuRuntime::pump_case_timers` 补 LAN 屏（8..=11）到期派发消费窗——帧循环（window.rs 主帧头站）/headless 脚本（25ms 帧）/测试三驱动路直达该泵不经 pump_batch，泵内对 TimerExpired(8..=11) 窗补跑 `pump_lan_screens(timer_since)`；pump_batch 路自带消费窗，窗口序互斥零重复消费。退房族 `(11,1|4)` 臂加清防（tag2 拆防＋pending 撤销＋承载态 reset；**原版拆除站未逐＝未决④⑥，产品工程清防声明**）。
- **语料面注记（事实④）**：`TIMER_COUNTDOWN` assemble 期 `strings().resolve` 入 `LanChatroomState::countdown_format`（War3Patch/War3xLocal 生效行 `|Cffff0000游戏将在|R%d|Cffff0000秒后开始…`；miss＝空串＋COUNTDOWN-FORMAT-MISS 行）；`ChatroomTimerTick` 播音＝`AudioDirector::play_click_sound`（audio::click_stations 站 0x6f2d_d4e2 单源行）；UISounds.slk 读取走 `SoundInfoTable` 语料域单源（File=BattleNetTick.wav/Dir=Sound\Interface\/Vol=80 原文格在档）——**Volume 音量映射未逐＝沿留登记**。
- **case 表勘正**：glue/cases/lmjoin_chatroom.rs case2/6/3 三行语义按事实③ 改写（「确认族弹窗/聊天网络/注销族」旧读作废；VA 与 Confidence 不变零行为差）＋倒计时三体 FN_COUNTDOWN_ARM/TICK/TIMEOUT＋观察者接口表 slot4 引用 0x6f982f88/首槽 0x6f982f78 两 VA 常量入表（cases 根 pub use 再导出既有形；screenmgr_ext_e0008 形状门零波及实跑过）。「取消钮」负观察＝不造取消钮（未决⑥ 原样；slot55 既有 CancelButton=退房族 case1 既有承载不变）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：`cargo check -p war3 --lib` EXIT=0 零警＋lib `menuflow::` **148/148**＋lib `glue::` **222/222**（含 `menuflow::lan` **29/29**＝e2e_t11 新测＋countdown 模块 5 测＋24 原测零回归）＋新套件 `menu_chatroom_countdown_e0341` **5/5**（T1 tick 体字节锚五钉＋常量族 f32 直读位型对合/T2 注册表锚＋case join 六钉/T3 tick 链向量 5..1..完成＋站序/T4 语料面 GlobalStrings 行＋SoundInfoTable 单源 File/Dir/Volume/T5 格式化 miss 面）＋同域九套件零回归（menu_lan_e0325 8／screenmgr_ext_e0008 11／menu_tabring_e0325 6／menu_focusvis_e0325 5／menu_focus8_e0325 13／menu_lmload_savedgame_e0338 6／menu_lmload_e0338 5／menu_lan_ingame_e0325 5／menu_tabring 计入前——四 StartGame 驱动点改「武装保持屏 11＋drive_countdown_to_loading 12 步＝6.0f 全链」形）＋测试 exe 拷 `%TEMP%\countdown-w-20261212\` 通道执行（cwd=项目根）＋班中自检红三笔全自身修正（COUNTDOWN_TICK_CASE 常量落域错位〔glue→countdown〕/resolve 返回 &str 未 owned/`*cd` 误解引用；另 t4 两笔＝War3Patch 无 UISounds.slk〔改 war3.mpq〕＋slk 行查找改 SoundInfoTable entry 形）修正后全绿＋rustfmt 触及件落盘后 --check 幂等（runtime.rs 纯 CRLF 经 python CRLF-safe 落盘〔python -I 脚本二模替换〕保形后 --check 零 diff）＋行尾守恒（触及件 i/lf w/lf 保持、runtime.rs i/crlf w/crlf 保持；git diff --numstat 增量方向＝lmjoin_chatroom 24/6 替换形、runtime/lan 241/71 臂重写、lan/tests 182/0 纯追加、其余纯追加零异常删除）。
- **账目**：crates/war3/src/menuflow/lan/countdown.rs（新件）＋crates/war3/src/menuflow/lan.rs（mod 声明）＋crates/war3/src/menuflow/lan/chatroom.rs（countdown/countdown_format 两字段＋open_hosted/enter_joined 复位）＋crates/war3/src/menuflow/runtime/lan.rs（(11,0) 重写＋(11,2) 新臂＋(11,1|4) 清防＋GameStarting 客机臂＋finish_chatroom_start）＋crates/war3/src/menuflow/runtime/timers.rs（LAN 屏到期派发消费窗）＋crates/war3/src/menuflow/runtime.rs（pending_chatroom_start 字段＝python CRLF-safe 落盘）＋crates/war3/src/menuflow/assemble.rs（格式串解析＋pending 初始化）＋crates/war3/src/glue/cases/lmjoin_chatroom.rs（三行勘正＋五 VA 常量）＋crates/war3/src/menuflow/lan/tests.rs（drive_countdown_to_loading helper＋四驱动点改形＋e2e_t11 新测）＋crates/war3/tests/menu_chatroom_countdown_e0341.rs（新套件）＋docs/evidence/e0341.md（消费注记追加）＋.zcode/plans/menu-parity-ledger.md（本节追加）＋docs/tracks/tr-glue.md（前沿行前置 R205——在 LOADCHAIN-EV5 R204 前置后现态上重做）＋.zcode/plans/countdown-w-20261212.md（任务记录新件）＋班中基点前移两窗零卷入（88ae39f8 LOADCHAIN-EV5 R204／de03f1ac EVIDENCE-INDEX-W8 先后落库——后者已登记 E-0341 索引行＝本窗消费 token 仍归下一登记窗）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰。
- **未决/沿留移交**：E-0341 九件全谱原样归下一取证窗；产品侧新增沿留＝①UISounds Volume=80 音量映射未逐（播音满幅 1.0＝play_click_sound 既有形）②原版 chatroom→装载触发站（case3/`FUN_6f852150` 会话退出族体未逐＝未决④ 域）——产品完成支挂载为工程承载声明不冒充原版站③tag3 6.0f 保险定时器与 case3 超时支不承载（同未决④）④FUN_6f28d4d0 广播面与 FUN_6f30e890 条件臂登记不承载（未决⑧）⑤headless 脚本驱动进 StartGame 需 ≥240 帧（25ms×6s）方达交接（既有短脚本零波及——布防须先在屏 11 点击，脚本域沿留）。已知在途波及（他窗域零代修）＝tick_exec state.rs 在途件使 death_source_e0263／variable_events_e0242／battle_boolexpr_e0211 三测试目标编译红＝归 tick_exec 域窗（本窗定向面绕开零受涉）。
- **并行窗避雷对账**：用户 pkg-fix 窗域（bin/game_client 打包系＋pkg-fix-20261212.md）／E-0340EV2 域（e0340.md、battle 台账、tr-battle、evidence e0340 系）／WSIM-W10 已收班域／render walk·mod、tick_exec state M 件（他窗在途）——全程零触碰零卷入；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰。
## R206（2026-12-12）E-0341EV2 倒计时面九件未决续取证窗（tr-glue 待取证⑨余项清账；E-0341 增补 EV2；零 crates/ 触碰；与 COUNTDOWN-W 消费注记节节隔离）——基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R204（任务书快照 R203 已陈旧＝班中 COUNTDOWN-W 先落库取 R205 消费注记节落 e0341.md L78）＝按并行窗配方顺延实取 R206＋取号错开注记；开工 HEAD 88ae39f8 哨兵 clean；查库先行九件逐件（E-0325 事实⑦⑧/e0338 S3·S6/E-0334 L371/E-0169⑤/E-0122 勘误③/E-0278 面⑤/e0271 L162/e0321/e0287/E-0017/E-0059 命中即引零重证）

- **九件全闭映射**：①vt+0x4c 归属＝Net::NetPlayer（0xE0 连接记录类，vftable `0x6fa67830`，TD `.?AUNetPlayer@Net@@`，COL offset=0）slot19＝`0x6f859fb0` 尾跳 `FUN_6f78a400`＝+0x10 队列逐节点 vt+0x10 派发＋+0xc 队列 Ordinal_403 清账体（三实参不消费；虚调站 `FUN_6f8755a0`@`0x6f8755e5` FF 50 4C；排歧钉＝CNetClient slot19 `0x6f85b8f0`＝0x41 MAPCHECK 域）＋[router+0xe4] 写方带 8 站全钉（**前序 =2＝`FUN_6f872cc0`@`0x6f872d44`** 开局请求 handler 体级＝门 非观察者∧state≤1∧param_1==[router+0xd4]→=2＋FUN_6f869920 发 0x0A；=3＝8755a0；=6＝874220）＋FUN_6f8755a0 体 63B 全序钉＋FUN_6f154e00＝**_time64 墙钟 epoch 秒**（IAT `0x6f94e430`＝MSVCR120!_time64＋0x6fbdabf8 双字缓存 500ms 窗＋6f152c40/6f152a80 lock CAS 对）vs FUN_6f154da0＝GetTickCount 单调秒；④FUN_6f852150＝3 指令尾虚派发（[provider+0x2b4] 组件 vt 槽13）
- **②旗两级**＝0xE0 NetPlayer rec（+0x40 注册键＋0x80 旗域唯承载）↔0x290 会话记录（ctor `FUN_6f857f60` vtable 0x6fa67858→0x6fa67890；+0x130 state/+0x148=rec/+0x16c 截止/+0x278=0x47 rec）＝DAT_6fbf146c 走查元素；写站 `FUN_6f85cde0`@`0x6f85cf0a`（EBX:=新 rec 覆写后落旗；param_9 门）＋`FUN_6f85c360`@`0x6f85c3d8` 供者交接（+0x14c 新 rec＋+0x3c 过户＋旧 rec 旗清 0xffefffff）；读站对齐＝收 0x0A `test [param_1+0x80]`（param_1＝rec 非 session）＋FUN_6f860e50 in_ECX＝rec；FUN_6f85cde0＝CNetClient vt[12]（E8 零 caller＝纯虚派发）
- **③接口表勘正**＝`0x6f982f78`＝COL 指针（offset=0）→TD `.?AVCGameChatroom@@`（RTTI 铁证）→**0x6f982f7c＝CGameChatroom 主虚表**，分派器＝主表 slot3（E-0341 事实④「观察者接口表 slot4」读法勘正；E-0325 读法正确）；28 槽直读 slot9=0x6f099210/slot21=0x6f2d7740 join；nd-dtor `FUN_6f2ab4a0` 回写主表+0xb4 次表终证；「0x6f982f88 数据引用」.text 普查 0 站＝EV22 伪影候选
- **⑤+0x214=StartGameButton／+0x218=CancelButton**（slot55 字节钉＋名串文件字节定谳；班中勘误记档＝ev2f 解析曾误标 Backdrop，探针纠正；e0325 CancelButton(1) 对齐）＋`FUN_6f2c3700`＝按名查+FUN_6f7c0920+FUN_6f0bf020 evt 注册；vt+0x10c＝slot67 焦点位传播（E-0169⑤/E-0122 引证零重证）；e0338 S6「隐 AdvancedOptions 面板」勘正候选登记
- **⑥取消站定谳**＝无专用帧（负观察维持）＝case6 臂双持有钉死（tag2→`[屏+0x1c0]`@`0x6f2d3973`／tag3 6.0f→`[屏+0x1dc]`@`0x6f2d399a`）＋退房第一跳 `FUN_6f2e4220` 31 条全录＝**FUN_6f7c0420 双拆 @`0x6f2e4242/0x6f2e424d`**＋nd-dtor `FUN_6f7c02e0` 双析构兜底＝退房/销毁即清倒计时；tick 体零取消分支＝无中途取消语义
- **⑦TimerDialog 四体**＝SetSpeed 核 `FUN_6f3b3650`＝`movss [dialog+0x190]` 单存；颜色对 `FUN_6f3b49d0`（[dialog+0x170] 时间帧）/`FUN_6f3b44b0`（[dialog+0x16c] 标题帧）尾跳 `FUN_6f0aa210`（色域 +0x1f4 写＋+0x23c 脏标）；E8 callers 各恰 2＝{native 站, `FUN_6f227c30` 共享默认色 init}；FUN_6f22bea0＝e0278 面⑤引证零重证
- **⑧广播域全谱**＝FUN_6f28d4d0（[面板+0x190]=arg＋广播 0x1d=Name|Team|Color|Handicap 缺 Race）/FUN_6f28eb00（[面板+0x16c] 计数逐成员 [面板+0x170][i]）/FUN_6f28e9f0 体级（每成员 CPlayerSlot 条目 +0x1a0/1a4/1a8+1ac 显隐对+1b4+1bc+1c0 七偏移；vt+0x10c×5＋vt+d0/d4×2 普查全合；FUN_6f292270 门）/FUN_6f28eae0（广播 -1）/FUN_6f28c6a0（getter DAT_6fbe4fe0→FUN_6f286d20 [面板+0x30]=arg）；tick 内 ECX=[esi+0x1f8] 两站钉
- **⑨band 伪站销案**＝`FUN_6f872820` 全函数线性解码零 disp 0x16c；`0x6f872887` JZ rel32 位移恰 0x16c（目标 0x6f8729f9）——**真站修正为 4**；e0341 事实③「末站∈FUN_6f872820」勘正
- **验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo 不适用〕）**＝零桥探针 `evidence/parsers/probe_e0341ev2_countdown_followups.py`（sha256 `fed96807…3eb66`）92/92 PASS→摘要 `evidence/summaries/e0341ev2-countdown-followups.txt`（sha256 `14cc8034…83d33`，136 行）--write/--check 双跑逐字节同哈希（G0 十 raw subject＋S1 COL/TD/表槽＋S2 NetPlayer/CNetClient 双表/FUN_6f8755a0 全序/vt 调站＋S3 imm 八站逐解码＋容器 join＋S4 旗链七站＋S5 双拆双布防＋S6 三名串三绑定＋S7 广播域体级＋S8 JZ 伪站＋S9 四体＋S10 IAT 双钉；班中实录＝首跑 67/89 起，修 22 处自身期望串笔误后全绿）＝REA 共享 spool 11 job 85 调用（ev2a 一笔 search_bytes 半字节通配不合法重投 ev2g，余零 isError）raw 全入库
- **账目**＝docs/evidence/e0341.md（增补 EV2 节＝事实⑥–⑩＋未决项更新，纯 LF 追加 88→145）＋.zcode/plans/menu-parity-ledger.md（R206 节，纯 LF 追加）＋docs/tracks/tr-glue.md（前沿行前置 R206＋待取证⑨ 闭账注记，锚替换）＋evidence/jobs/e0341ev2[a-k]-*.json 11 件＋evidence/raw/out-20261212*e0341ev2*.json 11 件＋evidence/parsers/probe_e0341ev2_countdown_followups.py＋evidence/summaries/e0341ev2-countdown-followups.txt＋.zcode/plans/e0341ev2-20261212.md（任务记录新件 LF）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰
- **未决/沿留移交**＝本窗新六锚：(a) Router_cb 0x6f871f70 内 switch 的 W3GS op 索引（872cc0/872da0 两 handler op 号＝数据面命名）(b) [provider+0x2b4] 组件静态身份 (c) NetPlayer slot4 业务语义名 (d) FUN_6f7c0920 语义名 (e) FUN_6f28e9f0 slot67 per-control 语义（E-0169/E-0122 域）(f) e0338 S6「隐 AdvancedOptions」勘正候选裁定（归 e0338 归属窗）；COUNTDOWN-W R205 沿留（UISounds Volume 映射等）原样接转；他窗在途件零触碰零卷入

## R207（2026-12-12）MENU-W12 E-0341EV2 增补面消费对齐窗（tr-glue 纯消费写码窗；消费 23dc68a1＝E-0341 增补 EV2 事实⑥–⑩到倒计时/屏 11 承载注记；零新 REA job 零新 E-ID 零行为改动）——基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R206＝任务书快照一致零转窗顺延实取 R207；开工 HEAD 23dc68a1 哨兵 clean；五面落注全对齐＝①接口表勘正（0x6f982f7c=CGameChatroom 主虚表、分派器 0x6f2d1b70=主表 slot3）＝常量正名 COUNTDOWN_DISPATCH_SLOT4_REF→COUNTDOWN_EV22_REF_CANDIDATE（0x6f982f88=EV22 普查伪影候选留锚勘正）＋COUNTDOWN_OBSERVER_TABLE_HEAD→CCHATROOM_VT_COL_PTR（0x6f982f78=COL 指针非表首槽）＋新增 CCHATROOM_MAIN_VT＋countdown.rs 档头勘正＝COUNTDOWN-W R205 承载形零改；②Net::NetPlayer 落注＝vt+0x4c slot19/0xe4 写方带 8 站（前序=2=FUN_6f872cc0 开局请求 handler）/state 链 0/1→2→3→6/旗两级 0xE0 rec↔0x290 会话入 GameStarting 客机臂注记＝产品无网络栈承载纯注记；③秒源差定谳落档＝_time64 墙钟 epoch 秒 vs GetTickCount×0.001f 单调机龄秒、[router+0xf8] 开局墙钟秒跨机同步承载＝产品倒计时承载零时钟源零对齐项；④三名串三绑定 CCHATROOM_NAME_FIELD_BINDINGS（+0x214=StartGameButton/+0x218=CancelButton/+0x210=StartGameBackdrop 字节定谳）＋取消站定谳＝无专用帧维持（退房 FUN_6f2e4220 双拆 [+0x1c0]/[+0x1dc]＋nd-dtor 双析构兜底、tick 体零取消分支）＝产品取消路径零造维持、退房臂 (11,1|4) 清防注记改「原版双拆、产品单布防 tag2 故清防只拆 tag2」（「拆除站未逐=未决④⑥」旧读作废）＋e0338 S6「隐 AdvancedOptions」勘正候选只登记归其窗；⑤广播域全谱（FUN_6f28d4d0(0) ECX=[屏+0x1f8] 面板→FUN_6f28eb00 逐成员位掩码显隐、e0321 位语义、0x1d 缺 Race）＋FUN_6f852150 尾虚派发（事实⑦）＋band 伪站销案（0x6f872889=JZ rel32 位移恰 0x16c）入 COUNTDOWN-ARM/EVENT-AT-3/BROADCAST-AT-2 三结构化行与 case2/3/6 行勘正＝新套件 T6 t6_e0341ev2_addendum_byte_anchors（Game.dll 直读机械锚：COL/TD 名 .?AVCGameChatroom@@/主表 slot0/NetPlayer 双表排歧〔slot19=0x6f859fb0＋TD 名 .?AUNetPlayer@Net@@＋CNetClient slot19=0x6f85b8f0〕/三名串/退房双拆 E8 解码=0x6f7c0420×2/双持有域 disp32=0x1c0·0x1dc＋imm32 1.0f@0x6f2d396f·6.0f@0x6f2d3996/JZ rel32=0x16c→0x6f8729f9；③秒源差 IAT 运行期面与⑤位语义=注记面不设锚）＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0＋lib menuflow:: 148/148＋glue:: 222/222＋menu_chatroom_countdown_e0341 6/6（T1–T5 零回归＋T6 新测；T6 班中一笔 lea 前导探针假设错〔lea 在 call 前 13B 非 6B、中间隔 mov dword [esp],imm32〕＝实字节转储后改 20B 窗机械回搜 8D 8E 后全绿＝手抄须机械对拍再证）＋同域四套件零回归（menu_lan_e0325 8/menu_lan_ingame_e0325 5/menu_lmload_e0338 5/menu_lmload_savedgame_e0338 6）＋rustfmt 触及件 --check 幂等＋行尾守恒（五触及件纯 LF 保持＋git diff --numstat 零异常删除）＝账目＝crates/war3/src/menuflow/lan/countdown.rs（档头注记对齐）＋crates/war3/src/menuflow/runtime/lan.rs（四结构化行＋注记）＋crates/war3/src/menuflow/lan/tests.rs（注释 R204→R205 台账号勘正＋未决引用更新）＋crates/war3/src/glue/cases/lmjoin_chatroom.rs（常量改名/新增＋case 行勘正）＋crates/war3/tests/menu_chatroom_countdown_e0341.rs（T2 对齐＋T6 新增）＋docs/evidence/e0341.md（消费注记二）＋docs/tracks/tr-glue.md（前沿行前置＋待取证⑨消费行）＋.zcode/plans/menu-parity-ledger.md（R207 节）＋.zcode/plans/menu-w12-20261212.md（任务记录新件）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台＝未决/沿留＝EV2 新沿留六锚（(a) Router_cb W3GS op 索引 (b) [provider+0x2b4] 组件身份 (c) NetPlayer slot4 语义名 (d) FUN_6f7c0920 语义名 (e) FUN_6f28e9f0 slot67 per-control (f) e0338 S6 勘正候选裁定）原样接转＋产品侧沿留维持（UISounds Volume 映射/原版 chatroom→装载触发站=case3 域工程承载声明/tag3 保险与 case3 超时不承载）＝他窗在途件（render walk·mod/tick_exec state/world_runtime×4/battle 台账/pkg-fix·plan-sess 未跟踪件）零触碰零卷入

## R208（2026-12-12）MENU-EV23 倒计时面 EV2 新沿留六锚取证窗（E-0341EV3；tr-glue 菜单线纯取证窗，零 crates/ 触碰；本机禁启动 War3.exe／禁 attach／禁视觉判读全程遵守）——基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R207＝任务书快照一致零转窗顺延实取 R208；开工 HEAD fe2ab9f4 哨兵 clean；查库先行六锚逐件（E-0325 事实⑦⑧＋增补二／e0338 S3·S6／E-0209 s3／E-0169⑤＋E-0122 勘误③／E-0333／E-0321／E-0101①／E-0102②／E-0271 增补／E-0017／E-0059 命中即引零重证）

- **①REA 与探针**：共享热桥 10 job 54 调用零 isError（`e0341ev23a`..`e0341ev23j`，raw 全入库）；零桥探针
  `evidence/parsers/probe_e0341ev3_six_anchors.py`（sha256 `7e73903e0a07a416ec84d9d595b74a244d7c262b58105dde923387e026668200`）
  → `evidence/summaries/e0341ev3-six-anchors.txt`（sha256 `053d4cf5362f388051a3ffba1de415b8c9f5893daeefa381617c5d3ff2678427`）
  **81/81 PASS**、`--write`/`--check` 双跑逐字节同哈希；班中实录＝首跑 35/71（36 处自身期望串/切片窗笔误）＋补加 10 项
  机械锚后 71/81＋再修 10 处点错位（JA rel32 起算点／臂桩 9B 前导／ja 终点差一／base-ctor 漏尾 C3／walk 切片差一／
  teardown 站址差 3／tag imm 站址差 4／slot67 前导实为 3B `57 8B 01`／门切片差一／S6 rel 偏移差一）后全绿——手抄须机械对拍再证。
- **②(a) op 索引全表（0x6f871f70）**：`8B 45 0C`＋`B9 01 00 00 00`＋`movzx/add -0x1d/cmp 0x2f/ja 0x6f8722a8`→
  `jmp [eax*4+0x6f8722b0]`；跳表**48 槽（op 0x1d–0x4c）**、默认臂 13 槽（`0x2f–0x33/0x3d–0x40/0x47–0x4a`，体
  `5F 8B C1 5E 5D C2`＝pop edi/mov eax,ecx/pop esi/pop ebp/ret＝返 ECX＝1）、实 handler **35 槽**（e0325 增补二
  「Router_cb 35 包」对合）；臂桩统一 14B（`push [ebp+0x14]`/`mov ecx,edi`/`push [ebp+0x10]`/`push esi`/`call`）；
  全表入 e0341 事实⑪（`0x1f→0x6f872cc0` 开局请求／`0x20→0x6f872da0` 倒计时对／`0x2e`·`0x3a` 空桩／`0x41–0x45`
  分片族／`0x4b`·`0x4c`→`0x6f8738b0`·`0x6f8738c0`）。
- **③(b) [provider+0x2b4]＝Net::NetClient 薄对象**：`FUN_6f852150` 三指令 `jmp [eax+0x34]`（vt 槽13）→`0x6f864a50`
  （互斥 `0x6fbf1458` walk `0x6fbf146c`、`[sess+0x130]∈[4,6)∧[+0x244]!=0`→`[sess+0x148]`→`[rec+0x3c]`→`0x6f855f30`）；
  组件 vtable `0x6fa678d8`／COL `0x6facf61c`／TD `.?AUNetClient@Net@@`／18 槽（槽18 位置即 `"NetClient.cpp"` 串）；
  基构 `FUN_6f858290` 只写 vtable＋`[ecx+4]`；生产站 `FUN_6f845970` @`0x6f845a1e`（NetProviderLOOP.cpp:8）／
  `FUN_6f84a360` @`0x6f84a449`（NetProviderLTCP.cpp:8）＝`push 0/size/tag/8`→`call 0x6f120628`→基构→`mov [esi+0x2b4],eax`，
  两极尾另有 teardown 置零（`C7 86 B4 02 00 00 …`）；单例装配 `FUN_6f840080` 魔数 `'BNET'/'LOOP'/'TCPN'`→ctor
  `{0x6f847440/0x6f845d60/0x6f84ab40}`→`call [eax+0x4]`。
- **④(c) NetPlayer slot4 非业务槽**＝`0x6f78a3c0`＝CDataRecycler.cpp:0x7a 分配包装（`B8 7A 00 00 00`＋默认 tag
  `0x6fa5d100`＋`call 0x6f120628`＋`*param_2=param_1`＋`retn 0x10`），**E8 caller 零＝纯表槽**；业务派发在
  slot19→`0x6f78a400`（EV2 事实⑦ 在档）；表簇九位 COL/vtable 交错逐名复位（首批按单表 27 槽直读的误读销案）——
  **旧读「slot4 业务语义名待定」作废**。
- **⑤(d) FUN_6f7c0920＝CControlSet 集加挂**：Ordinal tag `CControlSet.cpp`:0x17／size 0x14→节点 0x14B 四域
  （`[0]/[1]` 双链域清零、`[+8]=FUN_6f0be360(ctrl,1)`、`[+0xc]` 可见门 `(ctrl+0xb0)&3`、`[+0x10]`＝控件）＋
  `INC [ctrl+4]`＋双链插 `[screen+4]` 链头（`[edx+4]=eax/[ecx+4]=esi/[ebx+4]=edx`）；caller＝**REA 46 函数 ↔ 字节面
  174 E8 站**括区机械 join（每函数≥1 站、零落空）——旧记「E8 caller 45 站」＝函数数/站数混记，本窗勘误定谳。
- **⑥(e) FUN_6f28e9f0 slot67 per-control**：五处 `call [eax+0x10c]`（前导 `mov ecx,[esi+off]`＋`push edi`＋
  `mov eax,[ecx]`；off＝`{+0x1a0,+0x1a4,+0x1a8,+0x1b4,+0x1c0}`）＋五掩码门 `F6 C3 1/2/4/8/0x10`＋两组显隐对
  （`[+0x1ac]`/`[+0x1bc]` 各 EDI≠0→`vt+0xd4` 显、＝0→`vt+0xd0` 隐）＋两刷新门 `CALL 0x6f292270`
  （`[+0x23c]==0/==1` ∧ `[+0x1c4]!=0` ∧ `[+0xb0]&3==0`）；slot67 基体 `FUN_6f0a95f0` 35B＝双分支立即数恒 1、
  param≠0→`0x6f0be2d0(1)` 置位／param=0→`0x6f0bf2f0(1)` 清位（E-0169⑤／E-0122 勘误③ 对合）；EV2 事实⑨ 广播域
  （`FUN_6f28eb00` 按 `[面板+0x16c]` 逐成员调本函数）即其上游。
- **⑦(f) e0338 S6 勘正裁定**：S6「合法支 `call [vt+0x10c](0)` 隐 AdvancedOptions 面板」**勘正为 StartGameButton
  焦点位清**——站 `0x6f2dc6b4` 33B＝`mov esi,[ebp-0x218]`／`push 0`／`mov ecx,[esi+0x214]`／`call [eax+0x10c]`；
  受众 `[this+0x214]`＝StartGameButton（名串 `0x6f983280` 字节钉），`vt+0x10c`＝slot67 焦点位传播器，实参 0＝清焦点位；
  站内 33B **零 AdvancedOptions 物证**；同臂 `FUN_6f30d5c0`／`FUN_6f286d40(0)`／`FUN_6f286d60(0)` 原样保留——归
  e0338 档落「S6 勘正注记（R208）」＋句内勘正括注，e0341 事实⑯ 同记。
- **⑧未决/沿留**：EV2 六锚 `(a)–(f)` **全闭**；新沿留低优四件＝(g) 其余 24 条 op 的 W3GS 包名逐条映射（现 11 条有域归属）
  (h) 分配器 `0x6f120628` 序数名（四参 tag/line/size 形已钉，序数面未逐）(i) `0x6f292270` 体级未逐（仅门字节＋6 站 caller）
  (j) `[sess+0x130]` state 枚举名与 `[+0x244]` 标志域语义名（`0x6f855f30` 收 `[rec+0x3c]` 体未逐）。
- **⑨账目与验证**：`docs/evidence/e0341.md`（增补 EV3 事实⑪–⑯，纯 LF 156→227 行）＋`docs/evidence/e0338.md`
  （S6 句内勘正括注＋档末「S6 勘正注记（R208）」，纯 LF 900→919 行）＋本台账 R208＋`docs/tracks/tr-glue.md` 前沿行前置＋
  任务记录 `.zcode/plans/menu-ev23-20261212.md`＋`evidence/jobs` 十件＋`evidence/raw` 十件＋`evidence/parsers` 探针一件＋
  `evidence/summaries` 摘要一件；`crates/` **零触碰**；EVIDENCE.md/TRACKS.md 索引 token 归收班窗（不在本窗文件域）；
  验证＝探针 81/81 双跑同哈希＋纯取证零 crates 故 cargo check/test 不适用（**全量未跑**，多窗口令 2026-12-05）＋
  行尾守恒（四档纯 LF）＋他窗在途件（WSIM-EV13 `bsev13` 系 jobs/raw、render walk·mod、tick_exec state、world_runtime×4、
  battle 台账）零触碰零卷入。

## R209（2026-12-12）MENU-W13 E-0341EV3 六锚定谳面消费对齐窗（tr-glue 菜单线纯消费写码窗；消费 a09be2bb＝E-0341 增补 EV3 事实⑪–⑯到倒计时/屏 11 承载注记；零新 REA job 零新 E-ID 零行为改动）——基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R208＝任务书快照一致零转窗顺延实取 R209；开工 HEAD 6fb2ccf4 哨兵 clean（他窗 TICK-HOOK-W 已收班）；查库先行命中即引零重证（e0341 增补 EV2/EV3 现文＋EV3 摘要 `e0341ev3-six-anchors.txt` 053d4cf5…＋E-0325 ⑤/e0338 S3·S6/E-0169⑤＋E-0122 勘误③）；五面落注对齐＝①主虚表 slot3 槽址收口＝`0x6f982f88`=`0x6f982f7c`+0xc＝slot3 槽址＝`0x6f2d1b70` 存放位（EV22「注册数据引用/观察者接口表 slot4」与 EV2「伪影候选」两读均收；.text 零代码站维持＝虚表槽无需代码引用）＝常量正名 COUNTDOWN_EV22_REF_CANDIDATE→CCHATROOM_MAIN_VT_SLOT3_ADDR＋②NetClient/NetPlayer/op 索引落注＝FUN_6f852150 组件定谳 Net::NetClient 薄对象（vtable `0x6fa678d8`/slot13=`0x6f864a50`/基构两域/生产站 `0x6f845a1e`·`0x6f84a449` 有置有清）升级 case3 超时支全谱注记＋Router_cb op 索引（0x1f→`0x6f872cc0` 写 2+0x0A、0x20→`0x6f872da0`→`FUN_6f8755a0` 写 3+0x0B、ma 形 48 槽、默认臂静默返 1）＋NetPlayer slot4=分配包装旧读作废入 GameStarting 客机臂注记＝产品无网络栈承载纯注记＋③秒源差 R207 注记维持零对齐项零改动＋④S6 勘正裁定落注＝焦点位清（case0 行补裁定 token；slot67 per-control 全谱入档头/EVENT-AT-3 行）＋移交登记 lmload_e0338.rs `START_GAME_HIDE_PANEL_VT_SLOT` 旧注记「隐 AdvancedOptions 面板」＝其域零触碰移交归属窗＋⑤EV3 新沿留 (g)–(j) 登记不取证归下一取证窗＋产品沿留维持＝新套件 T7 `t7_e0341ev3_six_anchor_verdicts`（Game.dll 直读机械锚：函数头 8B/分派形@`0x6f871f8e`/ma 形门/ja rel32 解码→0x6f8722a8/JMP 7B/跳表槽三读/臂桩 9B+E8 解码/默认臂体/空桩 B8/FUN_6f852150 11B/COL+TD 名 pTD 机械走链/slot13 体头/生产站+teardown/基构 16B/NetPlayer slot4+包装 53B/CControlSet tag+三 pattern 回搜+INC 双站/slot67 五站 15B 窗偏移机械抽取+基体 35B/S6 站 28B 分段+E8 解码=0x6f30d5c0；期望值全机械摘自摘要）；班中实录＝T7 首锚手抄错位一笔（分派形钉在函数入口，实际前有 30B 函数头前导含早退臂、真位 `0x6f871f8e`、ja@`0x6f871f9f`）＝实字节转储改锚全绿＋测试件三条 `usize>=0` 恒真 warning 当场修清＝手抄须机械对拍再证＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0＋lib menuflow:: 148/148＋glue:: 222/222＋menu_chatroom_countdown_e0341 7/7（T1–T6 零回归＋T7 新测）＋同域四套件零回归（menu_lan_e0325 8/menu_lan_ingame_e0325 5/menu_lmload_e0338 5/menu_lmload_savedgame_e0338 6）＋rustfmt 触及五件 --check 幂等＋行尾守恒（触及件纯 LF 保持/runtime.rs 纯 CRLF 585 保持；git diff --numstat 增量方向零异常删除）＝账目＝crates/war3/src/menuflow/lan/countdown.rs＋crates/war3/src/menuflow/runtime.rs（CRLF 保形）＋crates/war3/src/menuflow/runtime/lan.rs＋crates/war3/src/glue/cases/lmjoin_chatroom.rs＋crates/war3/tests/menu_chatroom_countdown_e0341.rs＋docs/evidence/e0341.md（消费注记三）＋docs/tracks/tr-glue.md（前沿行前置＋待取证⑨消费行）＋本台账 R209＋.zcode/plans/menu-w13-20261212.md（任务记录新件）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台＝未决/沿留移交＝EV3 新沿留 (g) 24 条 op 包名映射 (h) 分配器 `0x6f120628` 序数名 (i) `0x6f292270` 体级 (j) `[sess+0x130]` state 枚举名与 `[+0x244]` 语义名原样归下一取证窗＋lmload_e0338.rs S6 旧注记对齐移交其归属窗＋产品沿留维持（UISounds Volume 映射/case3 域工程承载声明/tag3 保险不承载）＝他窗在途件（game_hud×6 M 件＋battle_hud_e0333f/game_hud_e0209·e0255 系＋bsev13 系 evidence 未跟踪件）零触碰零卷入
## R210（2026-12-12）MENU-EV24 E-0341EV4 倒计时面 EV3 新沿留四锚续取证窗（tr-glue 菜单线纯取证窗；E-0341 增补 EV4＝EV3 沿留 (g)–(j) 四锚全闭；零 crates/ 触碰）——基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R209＝任务书快照一致零转窗顺延实取 R210；开工 HEAD 77428d61（班中并行窗 WSIM-W12 3793a768/CAM-W 系落库＝本窗域 diff 零交集）；查库先行命中即引零重证＝(h) E-0053 事实⑧＋E-0302＋E-0231＋E-0279（0x6f120628＝Storm.dll!#401 alloc thunk 在档四点 join，零新证只补机械复钉）＋(g) e0325 增补一（线包名 0x1E REQJOIN/0x21 LEAVEGAME/0x46 PONG/0x09 body 0x6f866e50）＋增补二事实⑦⑧⑨⑩＋EV3 事实⑪＋E-0231 事实F（CNetSession GAME_STATE 另一状态机不混读）＋(i) E-0325 事实㊻（slot52＝vt+0xD0 隐）＋e0341 事实④（FUN_6f09dd80 清扫环名）＋(j) EV2 事实⑧＋e0325 事实⑦＝四锚中 (h) 纯 join 零重证、余三锚投 REA 补体级＝〔①(g) Router_cb 35 槽 op→handler→语义全表〕跳表 `0x6f8722b0` 48 槽机械重解（REA read_bytes 192B＋零桥复读互证；臂桩 9B 前导 `FF 75 14 8B CF FF 75 10 56`＋E8 解码；13 默认槽＝`0x6f8722a8` 体 `5F 8B C1 5E 5D C2`）与 EV3 事实⑪ 35 项逐条对合零漂移；新域归属 20 条＝0x1d 建房提交（清单 DAT_6fbf1608 匹配→0x200 Game 装配→首位入列→`FUN_6f868e40` 广播＋vt+0x44＋`FUN_6f875540` 延迟定时器）/0x1e REQJOIN（在档名 join；DAT_6fbf1640 匹配＋空槽分配＋`FUN_6f86add0` 0x06 relay）/0x22 玩家 +0x44 值提交→`FUN_6f869750` 广播 H→C 0x1C（与 e0325 fact⑩ 收 0x1C 写 `[client+0x44]` 同值域中继对）/0x24 延迟值钳制（`[entry+0xf4]`=min(旧,包,0x10,+0xc4)）/0x25 域块提交→`FUN_6f869b10` 逐他玩家 H→C 0x09 SLOTINFO（0x6f866e50 同名同址）/0x2b 装载完成类报告（state==4 门＋旗 bit0＋`FUN_6f86dc10` 全员装载检查）/0x2c 限频门→`FUN_6f868aa0` 广播 H→C 0x17/0x2d 下载槽推进（0x10 步长槽表＋`FUN_6f86fe00` 归集门）/0x34 长度门吸收桩/0x35·36·38·39 解析值比对桩×4（与 `[router+0x14]` 比对返 1/2）/0x2a·0x37 恒返 0 与 0x3c·4b·4c 恒返 1 桩/0x3b 玩家 +0x48 u16 写/0x46 PONG（在档名 join；`[entry+0x58]` 校验清零）＝**勘正两笔＝EV3 沿留「11 条有域归属」漏计 0x21 LEAVEGAME 实为 12、「其余 24 条」实数＝20**；H→C 发送体族＝FUN_6f869b10=0x09（0x6f866e50 在档）/FUN_6f869750=0x1C（0x6f866e20 新登记）/FUN_6f868aa0=0x17（0x6f866cf0 新登记）/FUN_6f855f30=0x20 文件信息帧（0x6f866b40＝slot13 推送链发送半边，ECX=`[rec+0x3c]` FileInfo）＝〔②(h) 分配器序数名〕Storm.dll!#401 alloc thunk＝在档 join＋零桥 PE 导入表五锚复钉（`FF 25` disp32→IAT 槽 #401/#403/#405/#263/#507 全对合）＝〔③(i) FUN_6f292270 体级〕12B 全录＝`call [eax+0xd0]`（**slot52＝vt+0xD0 隐**，E-0325 事实㊻/E-0059 join）＋`FUN_6f09ddf0`（全局 0x6fbb9d80 单例清）＋尾跳 `FUN_6f09dd80`（观察者清扫环）＝**伴生对象 `[slot+0x1c4]` 隐匿清扫体**（受体=FUN_6f29e650 双站门证 `[+0x1c4]!=0∧([+0x1c4]+0xb0)&3==0∧[+0x23c]==0/1`；CPlayerSlot ctor `FUN_6f288f00` 对域清零＋缺省三联对合）＝**EV3 ⑮「面板刷新」语义名勘正**（FUN_6f28e9f0/FUN_6f29e650 四站均在隐臂）＋caller join＝REA 4 函数↔字节 6 站闭合（`FUN_6f28e9f0`×2/`FUN_6f297930` 13B 包装/`FUN_6f297a70` 131B/`FUN_6f29e650` 247B＝第二 per-control 显隐体新登记）＝〔④(j) [sess+0x130] state 机全写谱＋[+0x244] 旗〕单写者 FUN_6f85c620（reg 形带内恰 1 站 `0x6f85c62d`；体级＝入 7→+0x1ac=now／旧<7∧新>6→+0x200=now／**新==7∧旧>7→批量泵＝e0325 fact⑦「自 7 下降沿」勘正候选**）；写值机谱（逐 caller `mov edx,imm32` 机械解码）＝1 会话建立×3builder（vt11 `0x6f85b2e0`/vt12 `0x6f85cde0`/vt17 `0x6f864630`）/2 供图发送期（FUN_6f860e50）/3 退出处理（FUN_6f860500）/4 入房装载（cb2 `0x02`→FUN_6f85f790、`0x04`→FUN_6f860610＝SLOTINFOJOIN 同载荷 join）/5 倒计时中/6 装载完成/7 全员就绪（FUN_6f8654f0 lag 归零）/8 lag 屏（FUN_6f861920）/9 lag 解算后（FUN_6f864ae0）/10＝FUN_6f860360（cb2 0x18）＝**语义角色衍生命名（search_strings「W3GS」0 命中＝零 PDB 名；E-0231 F1 属 +0x270 域另一状态机）**；`[sess+0x244]`＝**远端会话旗（需文件信息推送，候选语义名）**＝带内 C7 写站恰 4（vt11/vt17 写 1、vt12 缺省 0、翻转体 FUN_6f85bfc0 按「报文主体 slot==rec slot」写 1/0，callers={看门狗 FUN_6f85a9b0, FUN_6f862510}）＋slot13 `[4,6)∧≠0` 推 H→C 0x20 门＝事实⑰ FUN_6f855f30 同链；Client_cb1 13 包/Client_cb2 **37 包**全表机械解（byte 索引＋38 槽跳表；e0325 两计数对合；0x0c/0x48→thunk 0x6f861800/6f861820＝e0325 fact⑨ join；0x47/0x50/0x51→0x6f860840/0x6f8616b0/0x6f862060＝e0325 沿留⑤地址 join；0x17→FUN_6f85e250＝e0341 ③ `[+0x24c]` 域同体）；CNetClient vt slot11/17/18/20/21/22 新钉（slot22=0x6f864a50 与组件表 slot13 同体双表）＋EV2 ⑦「27 槽主表」跨内嵌副表 COL（vt[6]=0x6facf724/vt[8]=0x6facf61c）＝**槽号偏移混记勘正候选归其域窗（VA 事实不变）**；6 REA job 58 调用零 isError（ev24-a..f，raw 六件全入库）＋零桥探针 `probe_e0341ev4_sidemap.py`（sha256 `7d922f9e…c8e8d`）**40/40** `--write`/`--check` 双跑逐字节同哈希 `12295d2eb020b903d9edea7b305c6841b2828380a66fc6d9ee70a83571fa6a45`（G0 六 raw subject 钉＋S1 跳表重解＋S2 sender/发送体 join＋S3 体面＋S4 普查对拍/state 谱/cb2 全表/vt 槽＋S5 五锚）＋e0341 增补 EV4（事实⑰–⑳＋未决项更新，纯 LF 238→297 纯追加）＋新沿留 (k)–(q) 七件登记＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝纯取证零 crates/ 故 cargo check/test 不适用＋行尾守恒（e0341/tr-glue/台账三件 i/lf w/lf 保持；git diff --numstat e0341 +59/0 纯追加方向）＋班中实录＝探针首跑 35/40 四类自身笔误（func_range 返回文件偏移误当 VA 区间/read_bytes 结果解析键位/发送体 imm32 形误记——实为 `6A <op>` imm8 push/cb2 实包 33 截断误读＝机械重解 37 与 e0325 对合、勘正候选当场撤回）改后全绿＝手抄须机械对拍教训再证＝账目＝docs/evidence/e0341.md（增补 EV4）＋docs/tracks/tr-glue.md（前沿行 ⓪21 0 前置＋待取证⑨ MENU-EV24 闭账行）＋本台账 R210＋.zcode/plans/menu-ev24-20261212.md（任务记录新件 LF）＋evidence/jobs 六件＋evidence/raw 六件＋evidence/parsers 探针一件＋evidence/summaries 摘要一件；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台＝未决/沿留移交＝新沿留 (k) 态 0/尾值写站 (l) +0x244 per-side 归属与 FUN_6f862510 体 (m) vt18/20/21 三读者体 (n) 0x1C/0x17 发送体载荷字段级 (o) EV2 ⑦ 槽号混记勘正候选裁定 (p) cb2 0x06→0x6f860a80 收包体 (q) DAT_6fbf1608/6fbf1640 两表对象域归属＋EV3 沿留产品侧（UISounds Volume 映射/case3 域工程承载声明/tag3 保险不承载）原样接转＝他窗在途件（WSIM-EV14 系 evidence 未跟踪件＋headless/windowed/world_entry/camera_fog M 件＋camera_tween 测试件）零触碰零卷入
## R211（2026-12-12）MENU-W14 E-0341EV4 定谳面消费对齐窗（tr-glue 菜单线纯消费写码窗；消费 d57f9c56＝E-0341 增补 EV4 事实⑰–⑳到倒计时/屏 11 承载注记；零新 REA job 零新 E-ID 零行为改动）——基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`＋哨兵 clean＋开工台账末节实读 R210＝任务书快照一致零转窗顺延实取 R211＋开工 HEAD `ca64916b`（班中并行窗 WSIM-EV14/ORDER-CONST-W 已落库＝本窗域 diff 零交集）；查库先行命中即引零重证（e0341 增补 EV4 现文＋EV4 摘要 `e0341ev4-sidemap.txt` 40/40 双跑同哈希 `12295d2eb020b903d9edea7b305c6841b2828380a66fc6d9ee70a83571fa6a45`＋e0325 增补一/EV2 ⑥⑦⑧/EV3 ⑪⑫⑮ 现文）；五面落注对齐＝〔①op 全表（事实⑰）〕Router_cb 35 槽 op→handler→语义全表（48 槽机械重解、新域归属 20 条＝0x1d 建房提交/0x1e REQJOIN/0x22→广播 H→C 0x1C/0x24 延迟值钳制/0x25→逐他玩家 0x09 SLOTINFO/0x2b 装载完成类报告/0x2c 限频门→广播 0x17/0x2d 下载槽推进/0x34 长度门吸收桩/0x35·36·38·39 解析值比对桩/0x2a·0x37 恒返 0 与 0x3c·4b·4c 恒返 1 桩/0x3b +0x48 u16 写/0x46 PONG；勘正两笔＝EV3 沿留「11 条有域归属」漏计 0x21 LEAVEGAME 实为 12、「其余 24 条」实数 20）入 `runtime/lan.rs` GameStarting 客机臂注记＝产品无网络栈承载纯注记＋〔②分配器（事实⑱）＝登记面注记零落码〕`0x6f120628`＝Storm.dll!#401 alloc thunk（E-0053/E-0302/E-0231/E-0279 join＋五锚复钉；T8 PE 导入表 OriginalFirstThunk 序数→FirstThunk IAT 槽 VA 机械走链 #401/#403/#405/#263/#507 全对合）＋〔③(i) 对齐（事实⑲）〕EV3 ⑮「两刷新门（面板刷新）」按勘误体例对齐＝伴生对象 `[slot+0x1c4]` 隐匿清扫体（slot52=vt+0xD0 隐＋`FUN_6f09ddf0` 单例清＋尾跳 `FUN_6f09dd80` 清扫环；四站均在隐臂＝隐路专属；FUN_6f29e650＝第二 per-control 显隐体）＝countdown 档头 remaining==3 事件面块＋runtime/lan.rs case3 超时支注释对齐〔EVENT-AT-3/BROADCAST-AT-2 结构化 println 行零触碰〕＋〔④(j) 落注（事实⑳）〕slot13 走查门 `[sess+0x130]∈[4,6)`（4=入房装载/5=倒计时中/6=装载完成衍生命名）∧`[sess+0x244]`≠0（远端会旗候选语义名）→推 H→C 0x20 四处承载注记对齐（countdown 档头/runtime/lan.rs/runtime.rs pending 档注记 CRLF 保形/lmjoin case3 行；产品无网络栈承载＝登记面注记零造）＋EV2 ⑦「27 槽主表」槽号偏移混记勘正候选登记归 e0325/E-0341 域窗裁定（本窗不裁定；T8 dword 序 6/8 副 COL 两锚＝物证在钉）＋〔⑤〕EV4 新沿留 (k)–(q) 七件登记不取证归下一取证窗＋产品侧沿留维持原样接转＝班中勘误候选登记＝事实⑳ `[sess+0x130]` 单写站字节记 `89 91 30 01 00 00`——零桥机械复验 @`0x6f85c62d` 实字节＝`89 BE 30 01 00 00`（mov [esi+0x130],edx）＝ModRM 转录勘正候选（VA/disp32/单写语义不变；T8 按实字节钉）归下一取证窗裁定＝新套件 T8 `t8_e0341ev4_sidemap_verdicts`（真语料 Game.dll 直读，期望值机械摘自 EV4 节/摘要，rel32/E8/disp32/imm 机械解码不手抄：(a) 48 槽全重解 35 实臂 9B 前导＋E8 逐槽对合＋13 默认臂 tramp=0x6f8722a8＋默认臂体 6B；(b) 发送体四体 `6A <op>`＋E8→FUN_6f04dfa0 256B 窗扫描；(i) 体 26B（尾实形 `E8…8B CE 5E E9…`）＋双目标解码＋六站宿主界 join；(j) state 单写站（实字节 89 BE）＋[+0x244] 四站 disp32/imm 核＋state 5/6 写方 `BA imm→call FUN_6f85c620` 窗扫描＋cb2 37 包 byte 索引（op−1）机械走链＋缺省槽 0x25→`0x6f861367` 无直接 call/jmp＝缺席包不转发＋CNetClient vt 六新钉/slot19 排歧/副表 COL 两锚；(h) 导入表机械走链五锚；班中实录＝T8 班中两笔自身通道笔误（发送体 push 比较 u8/u32 类型；头区 `PeImage::read` 不映射→导入目录 RVA 改直读文件字节）当场修清＝手抄须机械对拍再证）＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝`cargo check -p war3 --lib` EXIT=0＋lib `menuflow::`＋`glue::` 合跑 370/370（R209 基线 148+222=370 零回归）＋套件 `menu_chatroom_countdown_e0341` 8/8（T1–T7 零回归＋T8 新测）＋同域四套件零回归（menu_lan_e0325 8/menu_lan_ingame_e0325 5/menu_lmload_e0338 5/menu_lmload_savedgame_e0338 6）＋rustfmt 触及五件 --check 幂等（测试件首跑 fmt 红 7 处当场归一）＋行尾守恒（触及件纯 LF 保持/runtime.rs 纯 CRLF 585→587 保持；`git diff --numstat` 增量方向 lmjoin 1/1·countdown 9/3·runtime.rs 3/1·lan.rs 10/2·套件 412/4 零异常删除）＝账目＝crates/war3/src/menuflow/lan/countdown.rs（档头 EV4 注记对齐）＋crates/war3/src/menuflow/runtime.rs（pending_chatroom_start 注记对齐；CRLF 保形）＋crates/war3/src/menuflow/runtime/lan.rs（case3 超时支/GameStarting 客机臂注记）＋crates/war3/src/glue/cases/lmjoin_chatroom.rs（case3 行注记）＋crates/war3/tests/menu_chatroom_countdown_e0341.rs（档头＋T8 新增）＋docs/evidence/e0341.md（消费注记四）＋docs/tracks/tr-glue.md（前沿行 ⓪21 R211 前置＋待取证⑨ 消费行）＋本台账 R211＋.zcode/plans/menu-w14-20261212.md（任务记录新件 LF）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台＝未决/沿留移交＝EV4 新沿留 (k) 态 0/尾值写站 (l) +0x244 per-side 归属与 FUN_6f862510 体 (m) vt18/20/21 三读者体 (n) 0x1C/0x17 发送体载荷字段级 (o) EV2 ⑦ 槽号混记勘正候选裁定（归 e0325/E-0341 域窗）(p) cb2 0x06→0x6f860a80 收包体 (q) DAT_6fbf1608/6fbf1640 两表对象域归属＋班中勘误候选（[sess+0x130] ModRM `89 BE`）裁定＋产品侧沿留维持（UISounds Volume 映射/case3 域工程承载声明/tag3 保险不承载）原样接转＝他窗在途件（CAM 系 headless/windowed/world_entry/camera_fog M 件＋camera_tween 测试件）零触碰零卷入
## R212（2026-12-12）MENU-EV25 E-0341EV5 倒计时面 EV4 新沿留 (k)–(q) 七件续取证窗（tr-glue 菜单线纯取证窗；E-0341 增补 EV5＝七锚全闭＋勘误裁定一落档；零 crates/ 触碰）——基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R211＝任务书快照一致零转窗顺延实取 R212；开工 HEAD `cf88db85` 哨兵 clean；查库先行七件逐件（e0340 摘要 6f85b740 写站行 join／EV2 事实⑧ 供者交接与 0x290 域／EV3 事实⑫ slot13 同族门形／e0325 增补一 u32 序列化原语与 0x06 PLAYERINFO body 表／EV2 事实⑥ COL offset=0 读法／EV4 事实⑰ 0x1d 清单走查 raw 复用——命中即引零重证）＝〔①(k) 拆除体全形〕FUN_6f85b740 体级（0x1AA 尾 near RET）：**尾段三站 `0x6f85b8cd: XOR EDX,EDX→0x6f85b8cf: MOV ECX,ESI→0x6f85b8d1: CALL 0x6f85c620`＝[sess+0x130] 拆除回落终值 0 机械钉**（EV4 事实⑳「0＝拆除回落（值未机械钉）」沿留闭）＋全形序＝[+0x148]==0 总门／state==1 释放 +0x278 map-check 记录（Storm!#403 0x6f1205ce）／word [esi+0x248] 清站 @0x6f85b7a8（e0340 join）／[+0x1b0]→provider 事件 0x2a（FUN_6f84d340）／state<3 分叉 [+0x244]≠0→FUN_6f8504b0（provider 事件 0x10）vs vt+0xa0+FUN_6f851500／state≥3 walk [+0x118] 逐项 FUN_6f8620e0／**==9∨==10→FUN_6f850a30（provider 事件 0x28 特支）**／FUN_6f85bc30 链清算／[+0x14c]/[+0x148] 经 **`MOV ECX,0x6fbf1470→CALL 0x6f862f20` 全局表摘除原语**（新登记 join）→终态写 0＋FUN_6f85a3e0/FUN_6f85c4f0＝〔②(l) 触发链＋翻转体两支全形〕FUN_6f862510＝FUN_6f85c360 供者交接（返 0→返 2）→FUN_6f864ae0 state 9→非本 slot→FUN_6f863c70 观察者通知族（[rec+0x5c]&2→FUN_6f8546b0＋[rec+0x5d]=0）→FUN_6f85bfc0；callers={0x6f8601c0=cb2 0x14 收包体（e0325 join）,0x6f861ce0（新登记＝state>6 玩家位掩码同步族，体级沿留）}；**FUN_6f85bfc0 全形 0x18C**＝自支（param==[rec+0xb4]）`[+0x244]=1`@0x6f85bfe5→FUN_6f852110 单飞门（`CMP [esi+0x2b8],0`；==0→FUN_6f8709e0(0)＋置 1）→FUN_6f874de0 9 参重发族→观察者位掩码 `1<<(pid−1)`→FUN_6f863940+FUN_6f85bf40／他支 `[+0x244]=0`@0x6f85c08c→walk [+0x11c] 找 rec：[+0x3c]≠0→[+0x25c] 链查→FUN_6f85a560＋**0x6fbf1470 表摘除**／[+0x3c]==0→FUN_6f864980(0xbb8=3000ms)／链查不中→[+0x260]=slot+[+0x261]=0→FUN_6f864980(0x2710=10000ms)；**FUN_6f864980=[sess+0x170]=GetTickCount ms 源(0x6f154d30)+in_EDX 截止装载体**（==0→1 cmove 形；EV2 ③ +0x170 截止族 join）＝**per-side 定谳：旗属会话单域、按 param slot 分自支（写 1＋重发单飞）/他支（写 0＋延迟重查），不另分 host/客机副本；builder 极性维持 EV4（vt11/17 写 1、vt12 缺省 0）**＝〔③(m) 三读者体＝旗门下上行发送体〕0x6f8644e0（slot9）/0x6f8643f0（slot11）/0x6f85a400（slot12）三体同构＝key=[this+4]→`MOV ECX,0x6fbf1458→CALL 0x6f157840` lock→walk DAT_6fbf146c 匹配 [sess+0xc]→门 [sess+0x130]∈(3,6)∧[+0x244]≠0（vt21 独有上界 5）→尾调 **H→C 发送族**（`push 0xf7` imm32＋`push <op>` imm8→FUN_6f04dfa0 帧头对＋载荷体→FUN_6f1648e0 下发）＝vt18→FUN_6f856b70 发 **0x24**＋载荷体 0x6f866c80／vt20→FUN_6f1bdec0+FUN_6f8569b0 发 **0x25**＋0x6f866c50／vt21→FUN_6f855bb0 发 **0x1f**＋0x6f866a70；E8 rel32 直调普查零命中×3＋REA callers 空×3＝纯虚表槽双通道闭＝〔④(n) 两发送体载荷字段级〕**0x1C body FUN_6f866e20＝单 u32**（14B `56 FF 32 8B F1 E8→0x6f04e1d0(u32 序列化原语 e0325 join) 8B C6 5E C3`）＝+0x44 值中继包三面对合／**0x17 body FUN_6f866cf0＝零载荷空体**（4B `8B C1 C3`）＝纯信号包；邻区 0x6f866e30 孪生 14B 登记＝〔⑤(o) vtable 布局裁定＝勘正落档〕0x6fa678b4..c8 六 dword（首 0x6f859523 奇地址）＝前表尾段（基锚 0x6fa67858 值 0x6f8597a0 .text 值域坐实）；[0x6fa678cc]=COL 0x6facf724（**offset=0**）→0x6fa678d0 **单槽表**（TD `.?AV?$TRefInstanceIdTable@UNetPlayer@Net@@$07@@`）；[0x6fa678d4]=COL 0x6facf61c（**offset=0**）→0x6fa678d8 **18 槽组件表**（Net::NetClient；两 COL offset==0＝各自 offset0 主表定位器⇒「跨内嵌副表」不成立）；**裁定＝EV2 ⑦「主表 0x6fa678b4 恰 27 槽」表基错位＋跨三段连读混记**（e0325 同裁）；在档 slot 号全为基 0x6fa678b4 的 dword 序号，真槽号=dword 序−9（探针 S6 slot-remap 六对机械对合：dword12→slot3/19→10/22→13/23→14/24→15/25→16/26→17）；**组件表真 18 槽布局正名钉**（slot0=0x6f863ef0…slot13=0x6f864a50…slot17=0x6f8640b0）；**VA 事实全不变**＝〔⑥(p) cb2 0x06 收包体〕FUN_6f860a80＝PLAYERINFO 装载：FUN_6f853a10 解析（u32 counter+u8 pid+PlayerIdent+sockaddr×2＝e0325 发送体 0x6f866fb0 同构）→[param_1+0x40]==0 直退→walk 匹配→门 (3,6)∧pid≤[sess+0x10c]→[sess+0x114] 数组按 [rec+0xb4] 查重→[sess+0x12c]<0x10 门→建 0xE0 NetPlayer rec（[rec+0x90..0xac]=双 sockaddr/[+0xb0]=counter/[+0xb4]=pid/[+0x5d]=0xff；ctor FUN_6f8582a0 join）→插 [sess+0x114] 链计数++→FUN_6f85d4d0 注册键→建 0x24B **StartPlayer_NetClient_Net** 记录（Ordinal_401(0x24,标签串 0x6fbb72b0)）插 [sess+0x124] 链→FUN_6f850930 通知→FUN_6f85a740＝〔⑦(q) 两表对象域归属〕**DAT_6fbf1608＝Game 模板/清单链只读**（全 .text imm32 站恰 1＝0x6f871c3f∈FUN_6f871bc0 读站 `8B 1D 08 16 BF 6F`；REA xrefs 恰 1 双通道对合；零写站；0x1d 走查形 node[3]=id 键/node[0x34]=键2/*node=vtable slot0 释放槽——ev24-a raw 复用）；**0x200 Game 对象类身份定谳＝ctor FUN_6f86c6e0 写 [this]=0x6fa67a04（PDB 名 Net::NetRouter::Game::vftable）＋前置 COL [0x6fa67a00]=0x6facfad4→TD 名 `.?AUGame@NetRouter@Net@@`**（ctor 三双端容器哨兵组 {+0x34 组/+0x1b4/+0x1c0}＝EV17 事实㊶ join＋[+0x1d0]=TExtraInstanceRecycler<Net::SyncEvent> 写站）；**DAT_6fbf1640＝Router 活动局表**（imm32 站 18＝Router handler 族走查读站；REA xrefs 18 对合）＋**配套互斥锁对象 0x6fbf162c**（`MOV ECX,0x6fbf162c→CALL 0x6f157840`；49 站 Router 域密布）＝元素 0x200 Game 活实例（EV4 事实⑰ 各条域 join；逐写站转录沿留）；0x6f86e60e/0x6f86e6f9 两站＝A1 形读站（walk 起点；6f9∈FUN_6f86e6d9、60e not_in_procedure 边界盲区登记）＝〔⑧勘误裁定一落档〕EV4 事实⑳ 班中勘误候选**成立**：REA read_bytes raw＋零桥 PE 直读双通道 @0x6f85c62d 实字节均＝`89 BE 30 01 00 00`＝capstone `mov dword ptr [esi+0x130],edi`（前置窗 `53 56 8B F1 57 8B FA 8B 9E 30 01 00 00`）＝档文 `89 91`（mov [ecx],edx）**ModRM 转录勘误（基址 ecx→esi、源 reg edx→edi 双字段；VA/disp32/单写语义不变）**；顺带 FUN_6f85c620 全形收口＝`CMP EBX,EDI;JLE` 旧>新 才泵＋now 源实调 **0x6f154d30**（GetTickCount ms 缓存源，EV4 档文「FUN_6f154e00」订正）＋[sess+0x200] 写站 @0x6f85c65d＋尾 `5F 5E 5B C3`＝4 REA job 25 调用零 isError（ev25-a/b/c/d，raw 四件全入库）＋零桥探针 `probe_e0341ev5_residues.py`（capstone 语义对拍＋PE 直读＋COL/TD 走链＋E8 rel32 直调普查）**54/54** `--write`/`--check` 双跑逐字节同哈希 `31d8d30032d2a981528e6bb9b1d9550c66f698cf68527ca12b9cb55a9c369177`（G0 四 raw subject 钉＋S1 勘误双通道＋S2–S8 七锚字节面）＋e0341 增补 EV5（事实㉑–㉗＋勘误裁定一＋未决更新＋新沿留 (a)–(h) 八件，纯 LF 309→380 纯追加）＝验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates/ 故 cargo 不适用〕）＝探针双跑同哈希＋行尾守恒（e0341.md 纯 LF 94317→113919B 追加零删除 CR=0／tr-glue.md LF 整行两处更新零翻动／台账 LF 追加／探针+摘要+任务记录纯 LF 新件）＋班中实录＝探针首跑 33/54 起（21 处自身钉值/窗假设笔误：capstone CsInsn 下标误用×6／`struct.unpack` 三参误写×4／S1 未先转储即钉寄存器〔实 reg=edi 非 edx＝勘误实质更精确〕／sender op 站 `68 imm32` 误记实为 `6A imm8`〔EV4 班中同坑再证〕／vt20 cookie prologue 窗差／E8 普查首版 imm32 通道对直调无效换 rel32 解码通道／lock 对窗起点差 1／game-td 少解一层引用／窗截断×2）逐轮改钉全绿＝手抄须机械对拍教训再证＝账目＝docs/evidence/e0341.md（增补 EV5 纯追加）＋docs/tracks/tr-glue.md（前沿行 ⓪212 前置＋待取证⑨ MENU-EV25 闭账行）＋本台账 R212＋.zcode/plans/menu-ev25-20261212.md（任务记录新件 LF）＋evidence/{jobs/ev25-*.json 四件,raw/out-2026121213043x..13084x-ev25-*.json 四件,parsers/probe_e0341ev5_residues.py,summaries/e0341ev5-residues.txt}；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台＝未决/沿留移交＝新沿留 (a) 0x24/0x25/0x1f 三载荷体字段级 (b) FUN_6f861ce0 全形 (c) FUN_6f85a560 链摘除支 (d) FUN_6f85bf40/6f863940 两尾调 (e) DAT_6fbf1608 模板构造体与装载写站 (f) DAT_6fbf1640 逐写站转录 (g) 0x6fa678d0 TRefInstanceIdTable 实例装配 (h) 0x6f154d30/154e00/154da0 三兄弟体谱＋产品侧沿留维持（UISounds Volume 映射/case3 域工程承载声明/tag3 保险不承载）原样接转＝e0325 域窗同裁注记（事实㉕ slot 号正名）归其档＝他窗在途件（battle EV17 消费窗 M 件系/CAM 窗/compiler 窗/audio 窗系 M 件与未跟踪件）零触碰零卷入
## R213（2026-12-12）MENU-EV26 E-0341EV5 新沿留 (a)–(h) 八件续取证窗（tr-glue 菜单线纯取证窗；E-0341 增补 EV6＝八锚全闭＋勘误裁定二落档＋e0325 同裁注记指针落其档只登记不越域；零 crates/ 触碰）——基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`＋哨兵 clean；开工台账末节实读 R212＝任务书快照一致零撞号顺延实取 R213；开工 HEAD `f6433f64`（班中并行窗 WSIM-EV18 在途件＝e18 系新件与本窗零交集零卷入）；查库先行八件逐件（EV5 事实㉓㉔ 三载荷体名面与先例／EV5 事实㉒ callers 链＋ev25-d raw 伪码在档／EV5 事实㉑ `MOV ECX,0x6fbf1470→CALL 0x6f862f20` 摘除原语 join／e0340 摘要 FUN_6f85bf40 `[esi+0x248]=0` 写站行 join／EV5 事实㉗ 0x1d 走查形 ev24-a raw 复用／EV2 ⑧ 三件套形／EV2 ③ epoch 秒域沿留——命中即引零重证）＝〔①(a) 三载荷体字段级〕0x6f866c80（op 0x24）14B＝push esi/push [edx]/mov esi,ecx/E8→0x6f04e1d0（u32 原语 e0325 join）/mov eax,esi/pop esi/ret＝单 u32 值包（0x1C body 同原语同构）；0x6f866c50（op 0x25）35B＝movzx word [esi]→E8→**0x6f04e050（u16 序列化原语·新登记）**→再读 len→lea eax,[esi+2]→E8→**0x6f04ea40（blob 序列化原语·新登记）**＝u16+定长 blob；0x6f866a70（op 0x1f）3B `8b c1 c3`＝零载荷空体（0x17 同形）；extent 14/35/3（REA procedure_info）＝〔②(b) FUN_6f861ce0 全形〕894B/0x37E·68 块·caller 唯一＝**FUN_6f860ff0＝cb2 op 分派器**（E8 @0x6f861165＋RCP 双证；switch 臂表 case 0xe→本体·case 0x14→0x6f8601c0·case 6→0x6f860a80 join；wire op 0xe 包名沿留）；体级＝FUN_6f853ee0 解析→入房门→lock→walk DAT_6fbf146c 匹配 [sess+0xc]→**state>6 门 `cmp [edi+0x130],7` @0x6f861da7**（≥7 同义形）→**`[sess+0x12c]>>1` 容量门** @0x6f861de2→重复 slot 检测→walk [+0x11c]：不在位掩码列表者→FUN_6f863890→位掩码 `1<<(pid−1)` 组装→popcount→[rec+0x48]&mask popcount→min→观察者 walk→FUN_6f8546b0 上行＋E8→FUN_6f862510（EV5 ㉒ join）＝〔③(c) FUN_6f85a560 离房拆除体全形〕470B/0x1D6·ret 0xc·callers={FUN_6f85bfc0 他支（EV5 ㉒ join），**FUN_6f85ed10（新登记＝cb2 侧 leave 编排骨·0x6f85eeea/0x6f85ef63 两臂）**}；门 `cmp edx,[edi+0x148]`（rec==host-rec 跳重挂）→FUN_6f865280 新文件信息→slot 位掩码组装→**`mov ecx,0x6fbf1470; push [edx]; call 0x6f862f20` @0x6f85a5b6＝TRefInstanceIdTable 摘除方法**（(g) join）→`[eax]=[edi+0x148]` 重指 host rec→FUN_6f152c10→[[rec]+0x3c]=新文件信息→FUN_6f164670→FUN_6f164590 sockaddr 16B→movdqu [rec+0xa0]/[sess+0x150] 双写→FUN_6f164620→**out [*param_3]=0x6f860ff0（cb2 分派器指针交接）**→**word [edi+0x260]=0 延迟 slot 清** @0x6f85a632→[sess+0x26c]≠0→`push 0/−2/0x6fb7a8b4→call 0x6f1205ce`（Storm!#403 E-0302 join）→+0x264/68/6c 三清→FUN_6f864b70/6f864b60→param_2 双端脱链→**[sess+0x274]=param_2 记录移交** @0x6f85a6af→[[rec]+0xb0]=[param_2+8]→**[rec+0x80]|=0x10000** @0x6f85a6c5→尾 E8 五连 {FUN_6f8562b0,6f863d50(pid byte),6f863940,6f85bf40(单 slot 位),6f850a70}＝〔④(d) 两尾调全形〕FUN_6f85bf40 124B＝门 mask≠0∧[sess+0x148]≠0∧[[host]+0x3c]≠0→walk **[sess+0x288] 链（next=[node+4]）**：kind `[node+0x240]∈{2,3,4}` 三 cmp＋`1<<([node+0x244]−1)&mask`→命中 [node+0x240]=1·[node+0x244] 字节清·**[node+0x248]=0 @0x6f85bfa2（e0340 join 复钉）**→FUN_6f85bec0；FUN_6f863940 77B＝host rec 门→`[ebp−8]=2`→**FUN_6f845120(ecx=[rec+0x50], edx=0x1f4=500, push 0, push &[ebp−8]) 500 门**（[rec+0x50]=PLAYERINFO GetTickCount 戳 EV5 ㉖ join）→word [rec+0x48]→ecx=[rec+0x3c]→FUN_6f855130＝**host slot-mask u16 上行**；caller E8 七站双通道（bf40←{0x6f85a70c∈(c),0x6f85c07e∈bfc0 自支,0x6f8622b8∈FUN_6f8620e0}；3940←{0x6f85a70c,0x6f85c075,0x6f85e6ad∈FUN_6f85e620 观察者退场臂,0x6f85f28b∈FUN_6f85efb0 身份比较族}）；FUN_6f8620e0＝EV5 ㉑ walk 项拆除体全形补录（文件信息释放/双端脱链/FUN_6f862f20 摘除/[sess+0x12c]−−/state<6 walk [sess+0x128] StartPlayer 记录查 pid 释放/[sess+0x25c] HandoffReady 记录释放〔Player_HandoffReady_NetClient/LeavePlayer_HandoffReady_Net 标签〕/[sess+0x260]==pid 清/FUN_6f8509a0/6f85bf40/state==6→FUN_6f859e60）＝〔⑤(e) 模板链普查裁定〕disp32 0x6fbf1608 恰 1 站读形 @0x6f871c3d（EV5 ㉗ join；零写站零 lea）＋构造体转录（node[0] vtable/+8 next/+0xc id/+0xd0 键2/+0xc4/+0xdc map 域/+0x14 起 0x2e dwords 设置块；0x1d 匹配后 0x200 Game ctor 拷设置块 [game+0x14..]）＋**装载写站＝静态零站定谳（值经寄存器流转；装载器=运行期面归他机）**＝〔⑥(f) 活动局表普查裁定〕disp32 0x6fbf1640 恰 18 站**全 mov 读形**（8B05/A1；站集与 EV5 18 站逐一对合；walk 惯用形 next@+8/id@+0xc；零写站零 lea 零值引用）；**Router_cb 分派器 FUN_6f871f70 全形**＝`jmp dword [eax*4+0x6f8722b0]` @0x6f871fa5·**op 0x1d→臂桩 0x6f871fc2（9B）→E8→FUN_6f871bc0**·**op 0x21 LEAVEGAME→臂桩 0x6f872072（同 9B）→E8→FUN_6f8734c0**（薄壳→FUN_6f86ac00）→**FUN_6f86ac00＝leave-notify H→C op 0x1b 发送体**（CDataStoreCache<1460>·push 0xf7 @0x6f86ac96→call 0x6f04dfa0·push 0x1b @0x6f86acad→call 0x6f04dfa0〔imm32 68 形；EV5 6A 形并例〕·push 0→call 0x6f04e050 u16 原语 join→FUN_6f866f90→FUN_6f04ecb0→FUN_6f04dc30→FUN_6f1648e0）；**插入原语 FUN_6f870ae0（新登记）**（callers={FUN_6f871bc0（0x1d 建房臂建 Game 后即插）,FUN_6f874de0（EV5 ㉒ 9 参重发族）}）＝id 分配 [ctx+0x18]++（回绕置 [ctx+0x1c]=1）→lock(0)→walk [ctx+0x34] 查 id 碰撞→[game+0xc]=id→双端脱链→[ctx+0x30] 尾插→unlock(1)→FUN_6f158440 信号——**写站全经 ECX 寄存器间接＝静态零 disp32 写的机制定谳**；ctx 基候选 0x6fbf160c 算术观察（+0x20=锁 0x6fbf162c·+0x34=0x6fbf1640 对合；候选登记非定谳）；摘除=FUN_6f862f20（(g)/(c) join）＝〔⑦(g) TRefInstanceIdTable 装配双站〕imm32 0x6fa678d0 恰 2 站＝REA xrefs 双通道对合：**0x6f018ed4**（10B c7 05…∈**FUN_6f018e60 全局静态初始化体**：FUN_6f157040(ecx=0x6fbf1474)→FUN_6f771ab4(&0x6fbf1494,0xc,8,ctor,dtor)→FUN_6f771ab4(&0x6fbf14f4,0xc,8,0x6f857ec0,FUN_6f858cb0)→vtable 站→尾 push 0x6f94da40+call FUN_6f77121f atexit 族）＋**0x6f857c20**（6B c7 07…∈**FUN_6f857bb0 实例 ctor**：lea esi,[edi+4]→FUN_6f157040→FUN_6f771ab4×2 {esi+0x20,esi+0x80}→mov [edi],0x6fa678d0）；**布局全同机械算术**＝全局 {0x6fbf1474=+4,0x6fbf1494=+0x24,0x6fbf14f4=+0x84}↔ctor {this+4,esi+0x20,esi+0x80}＝**全局单例 0x6fbf1470 即 TRefInstanceIdTable<Net::NetPlayer,8> 对象本体**（PDB 名 REA 伪码直证＋e0231 TD 名 join；e0231 s17–19 列＝flat-dump 邻表混读不混读）；**域归属勘正面＝EV2 ⑧「0x6fbf1474 注册键表」＝对象 +4 成员**（0x6fbf1458 锁/0x6fbf146c 链头＝对象前邻全局非本对象字段）；E8 普查 FUN_6f857bb0 零＋REA callers 空＝实例 ctor 零直调双通道闭（装配=全局静态初始化＋间接实例化运行期面沿留）；用途 join＝FUN_6f862f20 摘除方法＋FUN_6f85d4d0 注册侧＝按 id 键 NetPlayer rec 登记/摘除表＝〔⑧(h) 三时源谱收口〕**0x6f154d30＝KERNEL32!GetTickCount IAT thunk**（6B ff 25→0x6f94e1d8）＝**勘误裁定二：EV5「GetTickCount 毫秒缓存源」措辞勘正成立**（实为导入 thunk 直连 kernel32 无缓存语义；callers 101 站）；**FUN_6f154e00＝500ms 节流 epoch 秒源**（108B：call [0x6f94e1d8]→mov ecx,0x6fbdabf8×2→FUN_6f152c40 cache 读→high==0∨tick−cached≥0x1f4→call [0x6f94e430]（Ghidra 名 _time64）→FUN_6f152a80 cache 写）＝EV2 ③ epoch 域上游节流机制闭（cache 0x6fbdabf8 静态全零 read_bytes join）；**FUN_6f154da0＝ms→float 秒换算源**（54B：cvtdq2pd→addsd [0x6f9517c0+eax*8] {0.0,1.0} 舍入表→cvtpd2ps→mulss [0x6f956678]＝**0.001f 机械值断言**）＝EV2 ③「两时源语义差」沿留闭；callers 面登记（d30=101/6f154e00=9/6f154da0=16）＝3 REA job 40 调用（ev26-a 20 调用〔首项 open_binary 1 isError＝会话已开同目标拒绝重开，19 零 isError〕＋ev26-b 14 零 isError＋ev26-c 6 零 isError；raw 三件全入库）＋零桥探针 `probe_e0341ev6_residues.py`（capstone 语义对拍＋PE 直读＋disp32/imm32 普查＋E8 rel32 双通道＋分派表机械解码）**53/53** `--write`/`--check` 双跑逐字节同哈希 `124aa325cfecdbbe551ef8011b899640154c5ba67266c9835aa8827a55aee941`（G0 三 raw subject 钉＋S1–S8 八锚面）＋e0341 增补 EV6（事实㉘–㉟＋勘误裁定二＋未决更新＋新沿留 (i)–(q) 九件，纯 LF 113919→133092B 纯追加 CR=0）＋e0325.md 尾节同裁注记指针（1049B 纯 LF 追加；只登记不越域·落注权归 e0325 域窗）＝验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates/ 故 cargo 不适用〕）＝探针双跑同哈希＋行尾守恒（e0341.md/e0325.md/tr-glue.md/台账四件 CR=0 纯 LF 保持·追加前缀逐字节 assert）＋班中实录＝探针首跑 44/53 起（9 处自身钉值笔误：capstone 寄存器读法 edi/ecx 误记×2／state 门按伪码 `6<x` 钉 `,6` 实字节 `cmp 7` 同义形／尾窗偏移差 4B／发送段窗截短 0x30<0x40／ctor `lea esi,[edi+4]` 误记 mov／cache 常量双站按单站钉／双精度表 bytes 串长误写／op25 下标索引钉改地址键钉）逐轮改钉全绿＝手抄须机械对拍教训再证＝账目＝docs/evidence/e0341.md（增补 EV6 纯追加）＋docs/evidence/e0325.md（同裁注记指针纯追加）＋docs/tracks/tr-glue.md（前沿行 ⓪213 前置＋待取证⑨ MENU-EV26 闭账行）＋本台账 R213＋.zcode/plans/menu-ev26-20261212.md（任务记录新件 LF）＋evidence/{jobs/ev26-a-bodies.json,ev26-b-followups.json,ev26-c-tableload.json,raw/out-20261212133326-ev26-a-bodies-tevk.json,out-20261212134222-ev26-b-followups-xfy3.json,out-20261212134443-ev26-c-tableload-fpla.json,parsers/probe_e0341ev6_residues.py,summaries/e0341ev6-residues.txt}；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台＝未决/沿留移交＝新沿留 (i) cb2 op 0xe wire 包名 (j) FUN_6f85ed10 全形 (k) FUN_6f85e620/6f85efb0 全形 (l) FUN_6f8620e0 尾段两通知体 (m) [sess+0x288] 链 kind 语义名与记录布局 (n) FUN_6f845120 体级（500 门原语）(o) Router ctx 基 0x6fbf160c 候选定谳 (p) DAT_6fbf1608 装载器运行期面（归他机）(q) FUN_6f857bb0 间接实例化点＋产品侧沿留维持原样接转＝他窗在途件（WSIM-EV18 系 evidence 新件＋CAM/compiler/audio M 件）零触碰零卷入
## R214（2026-12-12）MENU-W15 E-0341EV5+EV6 定谳面消费对齐窗（tr-glue 菜单线纯消费写码窗；消费 30297768＝E-0341 增补 EV5 事实㉑–㉗＋勘误裁定一＋增补 EV6 事实㉘–㉟＋勘误裁定二到 menuflow/lan/glue 系承载注记与套件机械锚；零新 REA job 零新 E-ID 零行为改动）——基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`＋哨兵 clean；开工台账末节实读 R213＝任务书快照一致零转窗顺延实取 R214；开工 HEAD `30297768`（班中并行窗在途＝WSIM-EV19 系/CAM 窗系/compiler 系/AUDIO-EV12 系零交集零卷入）；查库先行＝产品侧全库 grep 旧读法定位（`0x6fa678b4`/「27 槽」仅本套件 T6②/T8(j) 命中〔余＝CInfoBar/CCommandBar/CSimpleFrame 他对象虚表域外不涉〕＋`0x6fbf1474` 注册键表产品零引用＝EV6 事实㉞ 域归属勘正面零对齐项＋「缓存源」措辞产品零引用＝勘误裁定二零对齐项＋e0325 系四套件与 w3gs/lansession/lan_net 零 vtable 基引用＝同裁注记产品侧零漂移——命中即引零重证）＝五面落注对齐＝〔①EV5 事实㉕ 三表布局裁定落注（触及面内勘正）〕套件 T6 ② 排歧钉注释/断言消息正名（0x6fa678b4 非任何 vtable 基、dword 序 19＝组件表 0x6fa678d8 slot10）＋T8 (j) 注释/常量名 CNETCLIENT_VT→CNETCLIENT_SEG/VT 断言消息 slot-remap −9 机械算术/两 COL 断言消息（「跨内嵌副表」读法销案＝offset=0 独立对象表定位器；VA 事实全不变）＋countdown.rs 档头 slot13 正名（dword 序 22−9）＝〔②EV5 ⑥⑦＋EV6 (b)(e)(f) cb2/两表面落注〕runtime/lan.rs GameStarting 客机臂 op 注记块收口（cb2 分派器 FUN_6f860ff0：0x06=PLAYERINFO 装载〔0xE0 rec 双 sockaddr＋0x24B StartPlayer_NetClient_Net 记录〕/0x0e=位掩码同步族 state>6 门≥7·[+0x12c]>>1 容量门/0x14→FUN_6f8601c0；0x21 臂→FUN_6f86ac00 leave-notify H→C 0x1b；DAT_6fbf1608=Game 模板链只读恰 1 读站/DAT_6fbf1640=Router 活动局表 18 读站＋写经寄存器间接＝插入原语 FUN_6f870ae0＋锁 0x6fbf162c＋元素 0x200=Net::NetRouter::Game）＝〔③EV5 ①②③④＋EV6 (a)(c)(d) 触发链/载荷面落注〕同注记块（[sess+0x244] per-side 定谳＝旗属会话单域按 param slot 分自支写 1＋[+0x2b8] 单飞重发/他支写 0＋3000/10000ms 延迟重查 builder 极性维持；[sess+0x130] 拆除终值 0 机械钉；组件表 slot9/11/12 三读者=上行发送体 0x24 单 u32/0x25 u16+定长 blob/0x1f 空体＋0x1C 单 u32（u32 原语 0x6f04e1d0）/0x17 空体）＋countdown.rs 档头 per-side 定谳＝〔④EV6 (g)(h) 装配/时源面〕登记面注记（T9 锚承载；产品 worldclock/fps_mem/lansession/tick_exec 既有 0x6f154d30 thunk 措辞与勘误裁定二相容零改动）＝〔⑤T9 新增〕EV5/EV6 定谳面机械锚（(g) 装配双站 imm32＋单槽表值 0x6f85b540＋TD 名/(o) 表段正名＋slot-remap 机械算术/(q) 1608 读站 6B＋Game RTTI COL/TD 走链/(a) 三载荷体原语站 E8 解码（0x6f04e1d0/0x6f04e050/0x6f04ea40）/(b) cb2 臂站 E8→FUN_6f861ce0＋state>6 门 7B＋容量门 6B/(c) 拆除体三站（B9 0x6fbf1470＋E8→FUN_6f862f20＋out c7 00→0x6f860ff0＋0x10000 旗 10B）/(d) 500 门 BA 0x1f4＋E8→FUN_6f845120/(f) leave-notify 双 push 站（68 f7 imm32 形/6a 1b imm8 形）/(h) 三时源谱（thunk 6B→IAT 0x6f94e1d8＋节流门 81 f9 0x1f4＋FUN_6f154da0 指令序机械面 movd/cvtdq2pd/shr 31/addsd [0x6f9517c0+eax*8]/mulss [0x6f956678]＝0.001f 位型＋修正表 {0.0,2^32}）＋勘误裁定一复钉 89 BE 6B；期望值经消费窗 PE 直读 12 组钉值组机械核对拍，脚本留 `.local/menu-w15/` 不入仓）＝消费侧直读勘误候选两件登记不裁定归下一取证窗＝① EV6 事实㉟「{0.0,1.0} 舍入表」：PE 直读 0x6f9517c0 16B＝{0.0,2^32（0x41f0000000000000）}＋FUN_6f154da0 54B 体指令序机械解码（shr eax,31 取符号位选表项）＝无符号 DWORD→double 修正表语义（GetTickCount ≥2^31 值 +2^32 修正），措辞与实值相抵；0.001f 钉值机械验证一致不受影响；T9 按实值钉＝② EV6 事实㉝「push 0x1b @0x6f86acad〔imm32 68 形〕」：PE 直读 @0x6f86acad＝`6a 1b`＝imm8 形（68 形是 0xf7 站 @0x6f86ac96＝`68 f7 00 00 00`；EV5 事实㉓「6A imm8」正是本形）；VA/op/发送链不变；T9 按实字节钉＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0＋lib 单测 1128/1128＋lib `menuflow::` 148/`glue::` 222（R209 基线零回归）＋套件 menu_chatroom_countdown_e0341 9/9（T1–T8 零回归＋T9 新增）＋同域四套件零回归（menu_lan_e0325 8/menu_lan_ingame_e0325 5/menu_lmload_e0338 5/menu_lmload_savedgame_e0338 6）＋rustfmt 触及三件幂等（套件首跑 fmt 红两行超宽当场归一）＋行尾守恒（触及件纯 LF 保持；git diff --numstat 增量方向 countdown 8/3·lan.rs 20/1·套件 417/15·e0341 7/0 纯追加）＋班中实录＝T9 首跑三笔自身钉值笔误（assert 消息 `{0.0,1.0}` 未转义＝在档两坑先例／op 0x25 movzx/lea 窗偏移手抄错 1／500ms 节流门把 imm32 命中位当站址实站 0x6f154e2f）当场改钉全绿＝手抄须机械对拍教训再证＋cargo test --workspace 跑法首三跑被 CAM 窗在途件 `bin/game_client/windowed.rs` 破编译挡路（unclosed delimiter→E0382 变化中＝他窗编辑态避雷清单域零触碰零代修；等价改 `-p war3` 跑法收数）＝账目＝crates/war3/tests/menu_chatroom_countdown_e0341.rs（档头/T6②/T8(j)/T9 新增）＋crates/war3/src/menuflow/runtime/lan.rs（GameStarting 客机臂注记块收口）＋crates/war3/src/menuflow/lan/countdown.rs（档头两处）＋docs/evidence/e0341.md（消费注记五纯追加）＋本台账 R214＋docs/tracks/tr-glue.md（前沿行前置＋待取证⑨消费行）＋.zcode/plans/menu-w15-20261212.md（任务记录新件 LF）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台＝未决/沿留移交＝EV6 新沿留 (i)–(q) 九件原样归下一取证窗＋消费侧直读勘误候选两件（{0.0,2^32} 修正表/0x1b 6A imm8 形）归下一取证窗 REA 复核裁定＋产品侧沿留维持（UISounds Volume 映射/case3 域工程承载声明/tag3 保险不承载）＝他窗在途件（CAM 窗 windowed.rs 系＋WSIM-EV19 系＋compiler 系＋AUDIO-EV12 系）零触碰零卷入
## R215（2026-12-13）MENU-EV27 E-0341EV6 新沿留 (i)–(q) 九件＋消费侧复核候选两件续取证窗（tr-glue 菜单线纯取证窗；E-0341 增补 EV7＝九锚全闭＋勘误裁定三/四落档；零 crates/ 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a＋哨兵 clean（开工 HEAD 7eeba42e）＋台账末节实读 R214＝任务书快照一致零撞号顺延实取 R215＋REA 桥热队列 0（班中在途件 WSIM-W19 objdb/unit_attrs/e0250/e0340＋INDEX-W16 EVIDENCE/TRACKS＋AUDIO-EV13 e0279 系＋CAM cam-finish-brief 零交集零触碰）＝查库先行（e0325 op 名表 15 包 0x0e 缺席确认＋ev4-sidemap S4 cb2 全表＋e0325 事实⑧ 下载记录 kind 状态机＋ev24-d FUN_6f859e60 伪码＋ev25/ev26 raw 七件＋EV6 S5 报告＝命中即引零重证）＝4 REA job 43 调用全零 isError（ev27-a 33＝bd 五体＋info 八＋callers 三＋RCP 十五＋rb 0x6f86acad＋xrefs 0x6fbf160c／ev27-b 6＝bd 三体＋info＋callers＋RCP 三／ev27-c 2＝RCP 两／ev27-d 2＝RCP 两；raw 四件入库）＋零桥探针 probe_e0341ev7_residues.py 54/54 双跑同哈希 12aa9297…60d＝〔①锚 (i)〕cb2 op 0x0e＝工程名 PLAYERLIST（非二进制名；e0325 名表缺席登记）：wrap FUN_6f86c1a0（vtable 形零直调；op 0x10 邻 wrap join）＋块写 FUN_6f867120＝{u32,u8 count,bytes[count],sockaddr16}＋栈缓存发送体 FUN_6f86b760（E8 caller 恰 1＝FUN_6f870250 Router 广播助手←0x6f874xxx 三站）＋handler FUN_6f861ce0 reconcile 语义（EV6 事实㉙ join）＋第二发送形 FUN_6f8501f0（provider 域 5 caller）＝〔②锚 (j)〕FUN_6f85ed10 全形（extent 668B；臂A host 重指＋Ordinal_401(0x2c,"NetClient.cpp",0x1cdf,0)+FUN_6f8581e0→FUN_6f85a560→返 2／臂B [rec+0x260] 门→返 2／返 1/0）＋**域勘正＝cb1 op 0x15**（EV6「cb2 侧」措辞勘正成立：cb2 case 表无 0x15，唯一入路＝第二分派器 FUN_6f85e440 case 0x15＝13 case switch 与 ev4 Client_cb1 跳表 0x6f85e594 14 槽对合）＝〔③锚 (k)〕FUN_6f85e620 全形（extent 211B；观察者退场臂）＋FUN_6f85efb0 全形（extent 795B；**cb1 op 0x37** handler＝身份/sockaddr 仿函数比对 rebind；REA callers {FUN_6f85e440} 唯一）＝〔④锚 (l)〕FUN_6f8620e0 尾段两通知体全录：FUN_6f8509a0 67B＝事件 kind 0x17 通知构造体（call 0x6f84cee0 @0x6f8509ce；REA callers+E8 双通道恰 1 站 0x6f8622a6）＋FUN_6f859e60 88B＝全员装载检查体（test [rec+0x80],1 walk＋FUN_6f850780(1) @0x6f859ea3＋jmp 0x6f85c620 state 7 @0x6f859eb1 尾跳；ev24-d 伪码 join）＝〔⑤锚 (m)〕[client+0x288] 链＝e0325 事实⑧ 客户端下载记录族对合定谳：链头 5 站（0x6f8581ae 哨兵初始化~&head∈FUN_6f857f60＋读站 FUN_6f85bc30/FUN_6f85bf10/FUN_6f85bf40/FUN_6f85c2b0 查找器）＋kind c7 写站恰 11 全谱 {0,1,2,3,4,5}（RCP 容器全落 cb2 分片族 handler＋成员；0x6f861bb1 add∈FUN_6f861920 lag 族＝他域同偏移排除）＋kind 语义名 0=MAPCHECK 初始/1=可调度/2=上传态·+0x244=供者 slot/3=分片接收中/4=下载态·+0x244=来源 slot/5=下载完成＋记录布局全转录（+8 key=file_idx·+0x214/218/21c/220/224-234/238/23c/240/244/248）＋FUN_6f85bf40 walk＝离场 slot 重置 {2,3,4}→1→FUN_6f85bec0（0x100000 持图标记清门）→FUN_6f855670＝C→H 0x42 MAPSIZE 重发（e0325 join）＝〔⑥锚 (n)〕FUN_6f845120 全录 96B＝截止窗延展原语定谳（GetTickCount thunk＋[slot]+=interval＋cmp 0x3a98(15000)/0xafc8(45000) 双门＋param_1==0 回滚/param_1!=0 超时旗 *param_2=1；ret 8）＋REA callers 7＝〔⑦锚 (o)〕ctx 基 0x6fbf160c 候选成立定谳：初始化站 FUN_6f018f20（mov ecx+call FUN_6f157040 @0x6f018f42/47＋锁 0x6fbf162c FUN_6f771ab4 @0x6f018f5a-66）＋访问器 thunk FUN_6f86fb40（b8+c3）＋imm32 普查恰 15 站（11 mov ecx＋1 mov eax＋2 栈拷贝）↔REA xrefs 14 站＝delta 恰 1 访问器（REA xrefs 假阴性实例登记）＋偏移对合 +0x18/+0x20/+0x2c/+0x30/+0x34（FUN_6f870ae0 伪码 join）＝〔⑧锚 (p)(q)〕运行期面只登记维持＝〔⑨裁定三〕消费注记五候选①成立：{0.0,2^32} 无符号 DWORD→double 修正表（REA ev26-b rb＋PE 直读双通道同值＋shr 31 符号位选表项机械解码）＝〔⑩裁定四〕候选②成立：0x1b 站＝6A imm8 形（ev27-a rb `6a1b…`＋PE 直读解码双通道；68 形属 0xf7 站）＝验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo 不适用〕）＝探针 54/54 PASS（--write/--check 双跑逐字节同哈希）＋行尾守恒（e0341 纯 LF 86/0 纯追加零删除／台账纯 LF 追加／tr-glue 纯 LF 前沿行整行替换）＝账目＝docs/evidence/e0341.md（增补 EV7：事实㊱–㊸＋勘误裁定三/四＋未决项更新，纯 LF 458→544）＋.zcode/plans/menu-parity-ledger.md（R215 节追加）＋docs/tracks/tr-glue.md（前沿行整行替换＝第 215 轮置顶）＋evidence/{jobs/ev27-a…d,raw/out-*ev27-×4,parsers/probe_e0341ev7_residues.py,summaries/e0341ev7-residues.txt}＋.zcode/plans/menu-ev27-20261212.md（任务记录新件 LF）＝补丁与探查脚本留 .local/menu-ev27/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归 INDEX 窗/收班窗零触碰（INDEX-W16 在途 M 面零卷入）＝沿留移交（R216 起）＝EV7 新沿留 (a)–(h) 八件原样归下一取证窗＋产品侧沿留维持（UISounds Volume 映射/case3 域工程承载声明/tag3 保险不承载）＝他窗在途件（WSIM-W19 objdb/unit_attrs 系＋INDEX-W16 EVIDENCE/TRACKS＋AUDIO-EV13 e0279 系＋CAM cam-finish-brief）零触碰零卷入
## R216（2026-12-13）MENU-W16 E-0341EV7 定谳面消费对齐窗（tr-glue 菜单线纯消费写码窗；消费 80dbe7f6＝E-0341 增补 EV7 事实㊱–㊸＋勘误裁定三/四到 menuflow/runtime 注记块与套件机械锚；零 REA job 零新 E-ID 零行为改动 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a＋哨兵 clean（开工 HEAD 80dbe7f6＝MENU-EV27 R215）＋台账末节实读 R215＝任务书快照一致零撞号顺延实取 R216＋盘面在途件（WSIM-W19 objdb/unit_attrs/e0250/e0340＋AUDIO-W15 splatkeys.rs＋CAM cam-finish-brief）零交集零触碰＝查库先行＝产品侧全库 grep EV7 关键地址/名（FUN_6f85ed10/6f85e440/6f85efb0/6f85e620/6f8620e0/6f8509a0/6f859e60/0x288/6f86c1a0/6f867120/6f86b760/6f8501f0/0x6fbf160c/PLAYERLIST 全零命中＝九锚新登记面零旧读法漂移；既有引用恰三处＝lan.rs 注记块 op 0x0e 行＋套件 cb2 全表 0x0e→0x6f861ce0（EV4 sidemap 同值零改）＋套件 (d) 500 门锚（事实㊶ 语义升级定谳锚值零改）；lmjoin_chatroom.rs case 0x0e＝LMJoin 屏 case 表「聊天孪生 370B」异域同名零涉域外只登记；裁定三/四 T9 已按实值钉零对齐项仅措辞收口）＝落注三面＝〔①lan.rs GameStarting 客机臂注记块收口〕op 0x0e 行正名「工程名 PLAYERLIST 非二进制名〔事实㊱〕」＋EV7 发送面登记（wrap 6f86c1a0 vtable 形/第二发送形 6f8501f0 provider 域 5 caller/栈缓存发送体 6f86b760←Router 广播助手 6f870250 触发语境沿留/载荷形 {u32,u8 count,bytes[count],sockaddr16}＝块写 6f867120）＋域勘正落注（6f85ed10＝cb1 op 0x15＝EV6「cb2 侧」勘正·cb2 case 表无 0x15＝唯一入路＝cb1 分派器 6f85e440 13 case 新登记/6f85efb0＝cb1 op 0x37 域正名/观察者退场臂 6f85e620）＋拆除尾段两通知体（kind 0x17 通知构造体 6f8509a0 唯一上行站 0x6f8622a6/全员装载检查体 6f859e60）＋[client+0x288] 链 kind 谱 {0=MAPCHECK 初始,1=可调度,2=上传态·+0x244=供者,3=分片接收中,4=下载态·+0x244=来源,5=完成}＋记录布局＋离场 walk 重置 {2,3,4}→1→C→H 0x42 MAPSIZE 重发＋截止窗延展原语 6f845120 定谳（15s/45s 双门＋回滚/超时旗；T10 (d) 调用形 join）＋ctx 基 0x6fbf160c 定谳成立（访问器 thunk 6f86fb40＝xrefs 假阴性实例/锁 0x6fbf162c=ctx+0x20）＋(p)(q) 运行期面维持登记＋裁定三/四落档引用＝〔②countdown.rs 档头〕注记对齐行接 MENU-W16 R216（EV7 登记面归 lan.rs 注记块本档零新增域）＝〔③套件〕T9 (f)(h)「勘误候选」→「裁定三/四成立落档〔EV7〕按实值/实字节钉」措辞收口锚值零改＝T10 新增＝EV7 定谳面机械锚五组（(p)(q) 运行期面无静态锚不涉）：(i) 发送面＝wrap 双 push（0xf7＝68 imm32/0xe＝6A imm8 形）＋发送体三站＋块写体四 E8（u32/u8/blob 三原语＋sockaddr 拷 0x6f78d080＝7B 模式 6A 10 8D 56 65 8B CF E8）＋第二发送形（6A imm8＋E8→6f84b9e0）/(j) 6f85ed10 双臂 E8→6f85a560（0x6f85eeea/0x6f85ef63）/(k) 双 E8→6f863940（6f85e620 @0x6f85e6ad/6f85efb0 @0x6f85f28b）/(l) 尾段三 call 站（0x6f8622a6/b8/cb）＋6f8509a0 全录锚（6A 17 @0x6f8509cc＋E8→6f84cee0 @0x6f8509ce＋C2 10 00 @0x6f8509e0）＋6f859e60 全录锚（F6 80 80 00 00 00 01 walk＋6A 01 8B CF @0x6f859e9f＋E8→6f850780 @0x6f859ea3＋E9→6f85c620 @0x6f859eb1）/(m) kind 写站三代表（0x6f85fad1=0/0x6f85fd43=4/0x6f85fe66=2 c7 /0 disp32 形）＋查找器体首 mov eax,[ecx+0x288]＋键域 39 50 08 @0x6f85c2c0＋walk 重置站 C7 86 48020000 00000000 @0x6f85bfa2/(n) 6f845120 双门（3D 983A0000 @0x6f845141/83 7D 08 00 @0x6f845148/3D C8AF0000 @0x6f84515b＋call thunk @0x6f84512a）/(o) ctx 基定谳锚（thunk B8 0C16BF6F C3 @0x6f86fb40＋邻站 @0x6f86fb50＋初始化站 B9 @0x6f018f42＋call 6f157040 @0x6f018f47＋68 2C16BF6F @0x6f018f5a＋call 6f771ab4 @0x6f018f66）；期望值经消费窗 PE 直读对拍脚本 42/42 逐组机械核（脚本留 .local/menu-w16/ 不入仓；班中脚本侧 8 笔红全数自身判定笔误非事实面＝push 0x17/1 站址偏移/modrm mod=10 reg=0 族集合算错/sockaddr 段 mov ecx,edi 中隔/序列断言字节数，逐笔改钉全绿）＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0＋套件 menu_chatroom_countdown_e0341 10/10（T1–T9 零回归＋T10 新增；班中实录＝首跑两笔编译红〔assert 消息 {u32, u16}/{FUN_6f85e440} 未转义＝在档「钉值测试 assert 两坑」先例〕＋二跑 T10 一笔自身钉值笔误〔sockaddr 拷站 E8 偏移 sa+7 非 sa+8〕当场改钉全绿＝手抄须机械对拍教训再证）＋lib menuflow:: 148/glue:: 222（R214 基线零回归）＋同域四套件零回归（menu_lan_e0325 8/menu_lan_ingame_e0325 5/menu_lmload_e0338 5/menu_lmload_savedgame_e0338 6）＋rustfmt 触及三件幂等 CLEAN＋行尾守恒（触及件纯 LF 保持 i/lf w/lf；git diff --numstat 增量方向 countdown 2/1·lan.rs 31/3·套件 332/7 零异常删除）＝账目＝crates/war3/tests/menu_chatroom_countdown_e0341.rs（档头/T9 (f)(h) 措辞收口/T10 新增）＋crates/war3/src/menuflow/runtime/lan.rs（op 0x0e 行正名＋EV7 定谳面登记段）＋crates/war3/src/menuflow/lan/countdown.rs（档头注记对齐行）＋docs/evidence/e0341.md（消费注记六纯追加）＋本台账 R216＋docs/tracks/tr-glue.md（前沿行整行替换）＋.zcode/plans/menu-w16-20261212.md（任务记录新件 LF）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R217 起）＝EV7 新沿留 (a)–(h) 八件原样归下一取证窗＋产品侧沿留维持（UISounds Volume 映射/case3 域工程承载声明/tag3 保险不承载）＝他窗在途件（WSIM-W19 系＋AUDIO-W15 splatkeys.rs＋CAM cam-finish-brief）零触碰零卷入
## R217（2026-12-13）MENU-EV28 E-0341EV8 EV7 新沿留 (a)–(h) 八件续取证窗（tr-glue 菜单线纯取证窗；E-0341 增补 EV8＝八锚全闭＋壳族 45 壳带新登记＋勘误裁定五落档；零 crates/ 触碰）——基准哈希动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R216＝任务书快照一致零撞号顺延实取 R217；开工 HEAD `912f2926`（CAM-PANO-W，比任务书快照 e624b551 新三笔 ac374a31/85533752/912f2926 均零域交集）哨兵 clean＋盘面在途件（CAM cam-finish-brief 未跟踪件）零触碰；查库先行＝八件地址全库 grep 仅 e0341.md 自身＝零既有体级证据＋在库 raw 离线消费三件（(b) ev27-a/ev27-b＋(f) ev27-a/ev25-d＋(g) ev27-b）＋**e0325 L157 直接命中 (c)＝FUN_6f873f70「Router 收 0x27 臂」在档＋e0325 未决①「0x6f870250 ACK 归并体逐句」即本窗 (c) 面（查库命中即引零重证）**＝〔事实E8-① 家族面新登记＋锚 a〕分派壳族＝45 壳带 [0x6f84b9e0,0x6f84df80]（E8 全 .text 普查 acquire 6f84f9f0 46 站/45 容器 ↔ deliver 6f850ab0 45 站/45 容器，delta 恰 1＝0x6f83f8e0 单 acquire 面；0x6f850df0 无打包器站＝族外查证点）＋壳(event_id,payload) 形 raw 钉（FUN_6f8501f0 28B 全录 push 0xe @0x6f850207）＋打包器族四体 {0x17={u32,u8,u32,u32}/0x22={u8,bytes}/0xe={u32,u16}/0x23={u32,u8,bytes,u8,bytes}}＋kind 字面六枚已知 39 壳沿留＝〔事实E8-② 锚 b〕cb2 op 0x0d 链＝FUN_6f861c30（解析 FUN_6f853e30 读体 FUN_6f8665d0 兄弟形→game id 门→walk）→FUN_6f850fb0 {u8 count,bytes[count]} 栈邻接→push 0x22→FUN_6f84dea0＝事件 0x22 byte-list blob 通知（REA callers {6f850fb0}↔E8 恰 1 站双通道闭）＝〔事实E8-③ 锚 c＋e0325 未决① 消费〕FUN_6f870250＝ACK 归并体全形（extent 4 段；玩家链→pending 队列同载荷逐字节分组→Σ[player+0x70] 权重＋组员 pid 拼合→FUN_6f86b760() 合并帧 @0x6f8707cc 字节钉 e88fafffff＋FUN_6f86ef80 2000ms 定时→逐组释放）；触发语境＝站 0x6f874197∈FUN_6f873f70 Router_cb 0x27 臂（体级补全：FUN_6f866610 解析 count∈[2,0x61] 门/state6 门/预算门/环节点头插/即队头触发）＋站 0x6f87436d/37b∈FUN_6f8742b0 离开清扫臂（state>5 循环排空＋pending 清算＋进度表逐 pid 清；callers＝下载调度族 {6f86ec40,6f86f220}＋观察者退场尾体 6f875510）；REA callers {6f873f70,6f8742b0}↔E8 3 站 RCP 归容器同集（体非连续 chunk＝锚点容器法不适用 RCP 为准）＝〔事实E8-④ 锚 d〕FUN_6f85de40 ctor 全形（95B thiscall(ECX=box)+3 栈参 ret 0xC；Ordinal_401 thunk 0x6f120628 alloc **arg2+0x24c＝记录尺寸 0x24c** add eax,0x24c @0x6f85de58 raw 钉；池标签＝**RTTI 类型描述符名 .?AUFileInfo@NetClient@Net@@＝记录 RTTI 实名 FileInfo::NetClient::Net**；清零 {+0,+4,+0xc,+0x110}＝双 260B 路径串终止子对合）；callers 双臂体级＝FUN_6f85b8f0（vt slot19 本机已有图登记：kind:=1＋已收:=全长＋Maps\Download 路径＋FUN_6f8554b0 通知）＋FUN_6f85f970（cb2 0x3d MAPCHECK 远端登记：FUN_6f852e60 解析 size≤0x800000 门＋SHA1 20B＋FUN_6f85c2b0 查重→kind:=0→{game_id,file_idx} 8B 上报）；调用站 0x6f85ba3b/0x6f85fa5c＋lea ecx,[reg+0x280] 字节钉＝〔事实E8-⑤ 锚 e〕FUN_6f85bc30 walk 体（70B；[client+0x288] 起点负值终结 raw 钉；callers={6f85b740 拆除体,6f860100 cb2 0x0b}）＋FUN_6f85bb90 节点析构（kind≠5∧已收<总长→FUN_6f850280(0x37,…) 清理登记）＋**入链站定谳＝FUN_6f85d7b0**（REA callers {6f85de40}↔E8 恰 1 站双通道闭＝入链唯一入路＝ctor 内尾；[x+0x288] 零写站之谜解＝插站经 box 指针走 [reg+4] 编码）；box discipline 沿留＝ctor 侧 ECX=box=this+0x280 {+0x284 前插锚,+0x288 尾槽} vs 读侧 walk/查找器 [client+0x288] 两槽对合待互证＝〔事实E8-⑥ 锚 f 定谳〕FUN_6f853ee0 162B 全转录（栈帧流对象 vtable 0x6f95211c＋FUN_6f8665e0(ECX=&流对象,EDX=&缓冲) 读块＋期望值 [ebp-0x10]==[ebp-0x14] sete＋vtable[0x6f952120] 间接清理站 @0x6f853f68）＋caller 站窗 raw（mov edx,[ebp+0x10]＋lea eax,[ebp-0x84] push）＝**op 0x0e sockaddr16 接收侧零消费定谳**（sockaddr 随块读入栈缓冲尾部变长区 handler 全程零读取＝「host 地址候选」接收侧不可证；发送侧源 struct +0x65 载荷语义待验沿留）＝〔事实E8-⑦ 锚 g〕cb1 13 case 全表（ev27-b 伪码正则机械对拍 13/13）＋**0x43/0x44/0x45＝cb1 与 cb2 双表共用处理器**（ev4-sidemap S4 同值 join＝EV7「cb2」标签维持＋双宿新事实）＋语义名九枚（0x01=H→C 0x46 中继骨/0x07=HandoffReady 链 pid 摘除〔FUN_6f862340 尾换位＋FUN_6f85b610 释放＋RTTI 实名两枚 .?AUPlayer@HandoffReady@NetClient@Net@@＝链条目/.?AUHandoffReady@NetClient@Net@@＝节点〕/0x16=HandoffReady 条目文件信息装填〔[+0x30] 旗 0→1＋state9 lag 屏门〕/0x34=聊天通道〔FUN_6f862570(…,1)〕/0x35=玩家地址对更新〔[rec+0x48/0x4c] 写＋H→C 0x36 中继骨〕/0x36=句柄匹配清〔[rec+0x58]〕/0x38=观察者字节写〔[rec+0x5d]〕/0x39=供者槽清＋截止重装〔[game+0x260] 清＋FUN_6f8649c0 [ecx+0x16c]:=now+edx 截止戳 GetTickCount thunk 0x6f154d30＋H→C 0x2c 中继骨＋[game+0x168] once 旗〕）；**入口语境定谳＝零直调双通道**（E8 全 .text 0 站↔REA callers 空）＋**imm32 恰 1 站＝0x6f85a2d3 push 0x6f85e440∈FUN_6f85a21e**（站窗 raw＝经 FUN_6f8455d0 挂接原语注册＋邻站 FUN_6f85c730(0x6fbf1470) 全局表域；FUN_6f85a21e 体级沿留）＝〔事实E8-⑧ 锚 h＋域勘正五〕FUN_6f84b9e0 事件 0xe 抬升壳（220B）＋**FUN_6f8501f0＝RaiseEvent(0xe,{u32,u16}) 非 wire 发送**（五 caller 全容器体级：FUN_6f8472d0 state 清理分派器 switch [this+0x6e8] {1/4/5/**6=FUN_6f8501f0(2,0)**/7=FUN_6f850220(2)}＋FUN_6f847ff0 state6 退出带解析值＋FUN_6f848250 reason 0x29 双支＋FUN_6f848be0/6f8491f0 join 尝试臂〔成功=sockaddr16 存 +0x7b4 movdqu＋name≤8B +0x7c4/0x7c5＋state6；失败=RaiseEvent(0xe,{fail_code,0})〕）；**勘误裁定五成立落档＝「第二发送形」措辞勘正＝EngineNet 事件 0xe ≠ W3GS wire op 0x0e 异名空间偶合同值（壳形 raw 钉）；消费候选＝lan.rs 注记行归下一消费窗锚值零改**＋FUN_6f850220=RaiseEvent(0xf)/FUN_6f8503c0=RaiseEvent(0x2b,{flag,idx,path[260],size}) 新登记＝REA（3 job 50 调用全零 isError：ev28-a 23/ev28-b 23/ev28-c 4；raw 全入库）＝零桥探针 `probe_e0341ev8_residues.py` **57/57 PASS**（--write/--check 双跑同哈希 `890564b7…23f2`；班中实录＝首跑 42/56 起八红全数自身钉值/工具形笔误〔FF 25 disp32 绝对地址非 rip 相对／Ghidra 字符串标签实为 RTTI 类型描述符名 .?AU…@@／immediate 内 0xCC 假锚 0x6f849211＋体非连续 chunk 域 FUN_6f873f70＝anchor 体界法失效改 span/固定窗字节扫＋RCP 归容器／capstone 小立即数无 0x 前缀／rcp address 未转 int／0x24c 常量误放 caller 体〕逐笔改钉全绿）＝验证（纯取证零 crates 无 cargo 门；全量未跑〔多窗口令 2026-12-05〕）＝行尾守恒（e0341 纯 LF 追加 73/0 零删除 CR=0 165429→185193B；台账本行追加；tr-glue 前沿行整行替换；探针/摘要/任务记录纯 LF CR=0）＝账目＝docs/evidence/e0341.md（增补 EV8＝事实E8-①–⑧＋勘误裁定五＋未决项更新）＋本台账 R217＋docs/tracks/tr-glue.md（前沿行整行替换）＋evidence/{jobs/ev28-a·b·c×3,raw/out-*ev28-×3,parsers/probe_e0341ev8_residues.py,summaries/e0341ev8-residues.txt}＋.zcode/plans/menu-ev28-20261212.md（任务记录新件 LF）＝补丁/调试脚本留 .local/menu-ev28/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R218 起）＝EV8 新沿留 (i)–(viii) 八件原样归下一取证窗（壳族 39 壳 kind／0x6f850df0＋0x6f83f8e0 族外查证点／链 box discipline 两槽对合／FUN_6f86b760 源 struct 装载＋sockaddr16 发送侧／FUN_6f85a21e＋FUN_6f8455d0／cb1 解析族七体布局／FUN_6f850280(0x37) 语义名／EV7 (p)(q) 运行期维持）＋勘误裁定五消费候选（lan.rs「第二发送形」措辞行）归下一消费窗＝他窗在途件（CAM cam-finish-brief）零触碰零卷入
## R218（2026-12-13）MENU-W17 E-0341EV8 定谳面消费对齐窗（菜单线纯消费写码窗；消费 03282b29＝E-0341 增补 EV8 事实E8-①–⑧＋勘误裁定五到 menuflow/runtime 注记块与套件机械锚＝注记级零行为 零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R217＝任务书快照一致零撞号顺延实取 R218；开工 HEAD `03282b29`＝任务书快照一致；哨兵 clean＋盘面在途件（CAM terrain.rs M＋cam-finish-brief 未跟踪件）零触碰零卷入＝查库先行＝产品侧全库 grep EV8 关键词（第二发送形/6f8501f0/6f85e440/6f870250/6f86b760/6f84b9e0/RaiseEvent/6f85d7b0/6f85de40/FileInfo）＝消费候选正主恰两处＝lan.rs EV7 登记段「第二发送形 FUN_6f8501f0（provider 域 5 caller）」措辞行＋套件 T10 (i) doc 与两 assert 消息（锚值零改）＝其余 EV8 新地址产品侧零命中零旧读法漂移＝落注三面＝〔①lan.rs GameStarting 客机臂注记块收口〕勘误裁定五落注＝FUN_6f8501f0 正名 RaiseEvent(0xe,{u32,u16}) EngineNet 事件抬升形非 wire 发送（event_id 0xe 与 W3GS wire op 0x0e 异名空间偶合同值；壳形 raw 钉 push 0xe @0x6f850207→E8→0x6f84b9e0 @0x6f850209；provider 5 caller＝join/断开状态机五容器〔E8-⑧〕）＋FUN_6f870250 触发语境沿留→定谳〔E8-③〕＝ACK 归并体（Router_cb op 0x27 臂 FUN_6f873f70＋离开清扫臂 FUN_6f8742b0；callers＝下载调度族 {6f86ec40,6f86f220}＋观察者退场尾体 6f875510）＋op 0x0e sockaddr16 接收侧零消费定谳〔E8-⑥〕＝FUN_6f861ce0 读入即弃（host 地址候选接收侧不可证；发送侧源 struct +0x65 沿留）＋EV8 新登记面（45 壳带〔E8-①〕/cb2 op 0x0d 链→事件 0x22 byte-list blob〔E8-②〕/cb1 13 case 全表＋0x43-45 双表共用＋语义名九枚＋注册站 0x6f85a2d3∈FUN_6f85a21e 经 FUN_6f8455d0〔E8-⑦〕/ctor 0x24c＋RTTI 实名 FileInfo::NetClient::Net＋双 caller 臂＋入链站 FUN_6f85d7b0＝0x288 零写站之谜解＋box discipline 两槽对合沿留〔E8-④⑤〕/节点析构 FUN_6f85bb90）＝〔②countdown.rs 档头〕注记对齐行接 MENU-W17 R218（EV8 登记面归 lan.rs 注记块本档零新增域）＝〔③套件〕T10 (i) doc＋两 assert「第二发送形」→「RaiseEvent(0xe) 事件抬升形」措辞收口锚值零改＋T11 新增＝EV8 定谳面机械锚六组（(a) 合并帧发送站 0x6f8707cc 字节钉 e8 8f af ff ff→6f86b760/(b) ctor add eax,0x24c @0x6f85de58/(c) RTTI 实名三枚 PE 直读 {0x6fbb7328 FileInfo/0x6fbb739c Player@HandoffReady/0x6fbb72fc HandoffReady}/(d) op 0x0e 解析体 vtable 清理站 FF 15 2021956f @0x6f853f68/(e) walk 链头读站 8b 87 88020000 @0x6f85bc3b/(f) 注册站 push 0x6f85e440 @0x6f85a2d3∈FUN_6f85a21e）；期望值经消费窗 PE 直读对拍脚本 9/9 逐组机械核（脚本留 .local/menu-w17/ 不入仓）＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0（主树）＋套件/lib 定向隔离树实跑（主树 bin game_client 被 CAM 窗在途 terrain.rs 破编译〔E0599 cell_dims/E0271 本窗零涉〕＝他窗在途不代修→git archive HEAD 隔离树＋本窗三件叠加＋独立 target＋testdata Junction）：套件 menu_chatroom_countdown_e0341 **11/11**（T1–T10 零回归＋T11 新增；班中实录＝T11 首跑一笔红＝套件转录读长笔误 0x6fbb739c 38 应 39〔对拍脚本 len(name) 全对＝钉值本体无错〕当场改钉全绿＝自检红先核自己钉值先例再证）＋同域四套件零回归（menu_lan_e0325 8/menu_lan_ingame_e0325 5/menu_lmload_e0338 5/menu_lmload_savedgame_e0338 6）＋lib 过滤 menuflow:: **148/148**〔班中实录＝首跑 147+1 红＝e0338_entry_skirmish_play_loadchain_acceptance 并行碰撞环境红：本窗 169s lib 窗内他窗主树 lib 并发跑同名测试，共享目录名 e0338_entry_accept_{seq}＝seq 每进程自 0＋tests.rs:2063 成功路 remove_dir_all 清理共享目录→本窗 exists() 假＝MapNotFound；无 cargo 在跑窗口单测复跑 1/1 绿（5.99s）＋成功路清理实证＝碰撞定谳非本窗改动面〕＋glue:: 222/222（R216 基线零回归）＋rustfmt 触及三件 --check 幂等 CLEAN（原树直跑）＋行尾守恒（触及件纯 LF 保持 i/lf w/lf CR=0；git diff --numstat 增量方向 countdown 3/2·lan.rs 41/6·套件 119/7 零异常删除）＝账目＝crates/war3/src/menuflow/runtime/lan.rs（裁定五措辞勘正＋触发语境定谳升级＋EV8 定谳面登记段）＋crates/war3/src/menuflow/lan/countdown.rs（档头注记对齐行）＋crates/war3/tests/menu_chatroom_countdown_e0341.rs（档头/权威面/摘要清单＋T10 (i) 措辞收口＋T11 新增）＋docs/evidence/e0341.md（消费注记七纯追加）＋本台账 R218＋docs/tracks/tr-glue.md（前沿行整行替换滚动链 +1 档）＋.zcode/plans/menu-w17-20261212.md（任务记录新件 LF）＝对拍脚本/隔离树留 .local/menu-w17/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R219 起）＝EV8 新沿留 (i)–(viii) 八件原样归下一取证窗（壳族 39 壳 kind caller 面/0x6f850df0＋0x6f83f8e0 族外查证点/链 box discipline 两槽对合/FUN_6f86b760 源 struct 装载＋sockaddr16 发送侧/FUN_6f85a21e＋FUN_6f8455d0/cb1 解析族七体 wire 布局/FUN_6f850280(0x37) 语义名/EV7 (p)(q) 运行期维持）＝他窗在途件（CAM terrain.rs/cam-finish-brief）零触碰零卷入

## R219（2026-12-13）MENU-EV29 E-0341EV9 EV8 新沿留 (i)–(viii) 八件续取证窗（菜单线纯取证窗；1+1+1 REA job 60 调用〔59 取证全零 isError＋1 invalid open_binary 相对路径 schema 拒＝班中实录〕＋零桥探针 85/85 PASS；零 crates/ 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`＋哨兵 clean（开工 HEAD `0b7b0c41`＝MENU-W17 R218＝任务书快照一致）＋台账末节实读 R218＝零撞号顺延实取 R219＋盘面在途件（CAM cam-finish-brief；班中新增 CAM windowed.rs/render 系 M＋WSIM-EV22 e0340/e0250/ev22 job 系）零触碰零卷入＝查库先行＝八件地址全库 grep（6f850df0→e0325 L155／6f83f8e0→e0219 L84+e0319 L197/C30 record 构造域命中即引／6f86b760·6f850280→e0325 L157/L144 调用面 join／余仅 e0341 自身）＝八件清账＝〔(i) 事实E9-①〕壳族带 44 壳 kind 字面全谱＝全部单 wrapper（0x6f850xxx 薄壳族 FUN_6f8501f0..6f8510d0）↔ E8/E9 双码普查恰 1 站双通道闭＋kind 站前 push imm 机械提取 44/44＝{0x1..0x1c, 0x20..0x2f} 两两不重＋0x1d 无壳站＋wrapper 变体面（6f8505b0 thiscall＋6f850650 ECX=EDX 透传＋三 mini 壳）＝〔(ii) 事实E9-②〕0x6f850df0＝带外动态 kind 变体（acquire/deliver 双站族内＋deliver (param_1!=0)+0x1e∈{0x1e,0x1f}＝caller FUN_6f8628a0 站窗 param_1=(op==0x0C) 旗＋载荷原语 6f04e050/6f04ea40 直写＝无共享打包器之因）＋0x6f83f8e0 归属＝record 构造原语（E-0219/E-0319 引证＋单 acquire 面对合登记不扩面）＝〔(iii) 事实E9-③〕链 box discipline 定谳＝哨兵节点本体＝box+4（client+0x284）＝EV8「前插锚」正名＋[client+0x288]=哨兵.next=walk 头＝EV8「尾槽」正名头槽＋mode1=头插/mode2=尾插＋ctor 双站 arg1=2（尾插）＝下载链两臂尾插＝〔(iv) 事实E9-④〕FUN_6f86b760 全形＝体头 EDX→edi(8b fa)/ECX→ebx(8b d9)＋帧 {u8 0xf7(68 f7 00 00 00 @6f86b7f6)}{u8 op 0x0e(6a 0e @6f86b80d)}{u32 占位→6f04ecb0 回填}{块载荷}＋FUN_6f867120(ECX=&DataStore,EDX=源 struct)＝EV7 块写体 join＝sockaddr16 发送侧定谳（源 struct +0x65 逐帧原样携带；接收侧零消费维持）＋FUN_6f1648e0(ECX=ebx=发送目标) 发送站＋0x6f8707cc 站装载（组代表 [esi+0x3c]→ECX＋&组栈载荷 [ebp-0x84]→EDX；EV8 失步面收口）＝e0325 未决① 全闭（合并帧 wire op=0x0e；与 cb2 接收侧 0x0e 双语境并存登记不裁合）＝〔(v) 事实E9-⑤〕FUN_6f85a21e 内点→容器 FUN_6f85a1b0（539B case{0..3} 宿主；case1 挂接 FUN_6f8455d0(...,FUN_6f85e440,0)＝EV8 注册站面收口＋Ordinal_578 IP 串）＋FUN_6f8455d0＝wire 帧流接收泵（帧头 {u8}{u8}{u16le} 门 [4,0xfff]＋4B 部分头暂存 [slot+0x20]＋per-frame 回调分派＋四宿主 {cb1,6f863640,6f864be0,6f86f220}）＝〔(vi) 事实E9-⑥〕cb1 解析族七体全同形期望值谓词＋reader 原语谱（0x6f04d3b0=读u8/0x6f04d4f0=读u32/0x6f04d420=读u16 流读族定谳＋blob 未名 0x6f83ded0）＝〔(vii) 事实E9-⑦〕FUN_6f850280＝RaiseEvent(0x2d,{子码,idx,path1[260],path2[260],u32×5}) 薄壳（打包器 6f83ed90=u32×3+blob×2+收口尾）＋0x37=载荷子码非事件 kind＋四站子码 {b8f0=1,bb90=0x37,bc80=1,e700=esi 寄存器}＝〔(viii)〕EV7 (p)(q) 运行期面静态零推进维持＝勘误裁定六＝EV8 E8-① 带表五壳普查址 +8 漂移（c388/c468/c548/c628/c708→真入口 −8＝字节 93 6f 64 a1 vs 55 8b ec＋REA RCP/callers 双通道）＋0x6f850df0 带外非「带内」＋勘正候选六＝e0325 L155「6f850df0 发 0x27 ACK」措辞（本窗字节定谳 deliver={0x1e,0x1f}；kind 0x27 专用壳 0x6f84d260/wrapper 6f850a70 新登记；双路关系待验）＝验证（纯取证零 crates 无 cargo 门；全量未跑〔多窗口令 2026-12-05〕）＝probe_e0341ev9_residues.py 85/85 PASS（班中五红全自身钉值/工具形笔误：E8 单码漏 E9 尾跳＋检查窗过短＋打包器原语形先验＋push imm32/imm8 形＋8b/89 双形——当场改钉全绿＝自检红先核自己钉值先例再证）＋摘要 e0341ev9-residues.txt --write/--check 双跑同哈希 sha256=27216133…b72＋行尾守恒（e0341.md 纯 LF 追加 +64/0 行零删除 CR=0 191154→208714B；台账 R219 单节追加纯 LF；任务记录新件 LF）＝账目＝docs/evidence/e0341.md（增补 EV9＝事实E9-①–⑦＋裁定六＋未决项更新）＋本台账 R219＋docs/tracks/tr-glue.md（前沿行 ⓪219 前置整行替换滚动链 +1 档）＋evidence/{jobs/ev29-a·b·c×3,raw/out-*ev29-×3,parsers/probe_e0341ev9_residues.py,summaries/e0341ev9-residues.txt}＋.zcode/plans/menu-ev29-20261212.md（任务记录新件 LF）＝探针工作件留 .local/menu-ev29/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R220 起）＝EV9 新沿留 (a)–(g)＋(viii) 七+1 件（37 枚 kind 语义名逐 wrapper 上行 caller 面/0x1d 域空洞＋0x27 双路关系〔0x6f84d260 专用壳 vs 6f850df0 动态〕/reader blob 未名 0x6f83ded0＋多读体 local_14 对位/接收泵三他宿主挂接语境/FUN_6f85a1b0 上行 caller＋case1 6f85dc30＋case3 6f85e2e0/FUN_6f85bc80 体级＋e700 站子码 esi 源/0x6f850df0 param_4 尾参精化＋e0325 三参措辞对合/EV7 (p)(q) 运行期维持）＋裁定六/候选六消费锚归下一消费窗（锚值零改）＝他窗在途件（CAM windowed.rs/render 系＋WSIM-EV22 e0340/e0250/ev22 系＋cam-finish-brief）零触碰零卷入
## R220（2026-12-13）MENU-W18 E-0341EV9 定谳面消费对齐窗（菜单线纯消费写码窗；消费 e1828148＝E-0341 增补 EV9 事实E9-①–⑦＋勘误裁定六到 menuflow/lan 系注记块与套件机械锚＝注记级零行为 零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R219＝任务书快照一致零撞号顺延实取 R220；开工 HEAD `b6070e9d`（CAM-TILEWH2-W，比任务书快照 e1828148 新两笔 36510868〔WSIM-EV22〕/b6070e9d 均对局线零域交集）哨兵 clean＋盘面在途件（CAM cam-finish-brief 未跟踪件）零触碰零卷入＝查库先行＝产品侧全库 grep EV9 关键词（6f850df0/6f83f8e0/6f86b760/6f85a1b0/6f85a21e/6f8455d0/6f850280/6f85d7b0/6f85bc30/6f85c2b0/6f85de40/6f84d260/6f850a70/6f8628a0/哨兵/前插锚/尾槽/合并帧/0x27 ACK）＝消费候选正主三处（lan.rs EV8 登记段收口行＋lan_net.rs TurnMerged doc 未决①措辞行＋套件 T11 (e) 哨兵链措辞行钉值零改）＝裁定六五壳新旧普查址产品侧零命中＝落注四面＝〔①lan.rs GameStarting 客机臂注记块收口〕EV9 定谳面登记段（裁定六两面 EV8 原文不回改本节为准＋E9-① 44 壳 kind 全谱全部单 wrapper {0x1..0x1c,0x20..0x2f}＋0x1d 无壳站＋wrapper 变体面＋E9-② 0x6f850df0 带外动态 kind 变体 deliver {0x1e,0x1f}＝(op==0x0C) 旗＋0x6f83f8e0 record 构造原语归属＋E9-③ box discipline 定谳＝哨兵本体 box+4〔前插锚正名〕/[client+0x288] 哨兵.next〔尾槽正名头槽〕/mode1 头插 mode2 尾插/ctor 双站 arg1=2 两臂全尾插＋E9-④ FUN_6f86b760 全形＝帧 {u8 0xf7}{u8 op 0x0e}{u32 回填}{块载荷}＋发送站 6f1648e0＝e0325 未决① 全闭＋0x0e 发送/接收双语境并存＋0x6f8707cc 装载四钉＋sockaddr16 发送侧 +0x65 原样携带＋E9-⑤ FUN_6f85a1b0 宿主 case{0..3}＋FUN_6f8455d0 接收泵帧头门 [4,0xfff] 四宿主＋E9-⑥ cb1 七体同形谓词＋流读原语谱 读u8/u32/u16＋E9-⑦ FUN_6f850280=RaiseEvent(0x2d)＋0x37 载荷子码非事件 kind 四站子码表＋勘正候选六消费落注＝e0325 L155〔事实⑨〕「6f850df0 发 0x27 ACK」措辞勘正指针＝deliver 实为 {0x1e,0x1f}；0x27 wire ACK 真发送体=e0325 0x6f8640b0 维持；kind 0x27 专用壳 0x6f84d260/wrapper 6f850a70；双路关系待验沿留＝同裁注记指针落 e0325.md〔EV26 先例同形只登记不回改〕）＝〔②lan_net.rs TurnMerged doc 措辞收口〕「合并帧发送体未决①」→「e0325 未决① 已由 EV9-④ 全闭＝发送体 FUN_6f86b760，wire 帧 {u8 0xf7}{u8 op 0x0e}{u32 回填}{块载荷}〔0x0e 双语境并存〕」（仅到齐事件维持 C10 断言面零改）＝〔③countdown.rs 档头〕注记对齐行接 MENU-W18 R220＝〔④套件〕档头/权威面/摘要清单更新（EV9 段＋e0341ev9-residues 85/85 入列）＋T12 新增＝EV9 定谳面机械锚五组（(a) 裁定六五壳真入口 55 8b ec×5＋旧普查址 93 6f 64 a1×5＋0x6f850df0 带外数值面/(b) E9-④ 体头参形 8b fa/8b d9＋push 0xf7 68 f7 00 00 00＋发送站 E8→6f1648e0/(c) E9-④ 0x6f8707cc 装载序列四钉 8d 04 dd…/8b b4 05…/8d 95 7c…/8b 4e 3c/(d) E9-③ ctor 双站 E8→6f85de40＋站前序 arg1=2 十二/十字节钉/(e) E9-⑦ RaiseEvent(0x2d) 三站 E8→6f850280＋站前子码 6a 01/6a 37/6a 01）；期望值经消费窗 PE 直读对拍脚本 31/31 逐组机械核（脚本留 .local/menu-w18/ 不入仓；班中实录＝对拍首跑 26 项五红全自身钉法笔误＝站址语义误设〔候选把站址读成 push imm 地址；PE 直读定谳站址＝E8 call 本尊，push imm 在站前 −12/−10/−2B〕机械 dump 改钉全绿＋套件 T12 rustfmt 一笔真 DIFF＝12B vec 手折行应单行当场修＝自检红先核自己钉值先例再证）＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0（主树 9.23s）＋套件 menu_chatroom_countdown_e0341 **12/12**（T1–T11 零回归＋T12 新增首跑即绿）＋同域四套件零回归（menu_lan_e0325 8/menu_lan_ingame_e0325 5/menu_lmload_e0338 5/menu_lmload_savedgame_e0338 6）＋lib 过滤 menuflow:: **148/148**＋glue:: **222/222**（R218 基线同值零回归）＋rustfmt 触及四件 --check 幂等 CLEAN（原树直跑）＋行尾守恒（触及四件纯 LF 保持 i/lf w/lf CR=0；git diff --numstat 增量方向 countdown 3/2·lan_net 4/1·lan.rs 51/0·套件 184/4 零异常删除）＝账目＝crates/war3/src/menuflow/runtime/lan.rs（EV9 定谳面登记段）＋crates/war3/src/menuflow/lan_net.rs（TurnMerged doc 未决①收口）＋crates/war3/src/menuflow/lan/countdown.rs（档头注记对齐行）＋crates/war3/tests/menu_chatroom_countdown_e0341.rs（档头/权威面/摘要清单＋T12 新增）＋docs/evidence/e0341.md（消费注记八纯追加）＋docs/evidence/e0325.md（勘正候选六同裁注记指针纯追加＝EV26 先例同形）＋本台账 R220＋docs/tracks/tr-glue.md（前沿行 ⓪220 前置整行替换滚动链 +1 档）＋.zcode/plans/menu-w18-20261212.md（任务记录新件 LF）＝对拍脚本/追加文本/日志留 .local/menu-w18/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R221 起）＝EV9 新沿留 (a)–(g)+(viii) 七+1 件原样归下一取证窗（37 枚 kind 业务语义名逐 wrapper 上行 caller 面/0x1d 域空洞＋0x27 双路关系〔0x6f84d260 专用壳 vs 0x6f850df0 动态〕含 FUN_6f850a70 上行 caller/reader blob 未名 0x6f83ded0＋多读体 local_14 对位/接收泵三他宿主挂接语境/FUN_6f85a1b0 上行 caller＋case1 6f85dc30＋case3 6f85e2e0 体级/FUN_6f850280 第四站 FUN_6f85bc80 体级＋0x6f85e700 站子码 esi 源/0x6f850df0 param_4 尾参精化＋e0325 三参措辞对合/EV7 (p)(q) 运行期维持）＝他窗在途件（CAM cam-finish-brief）零触碰零卷入

## R221（2026-12-13）MENU-EV30 E-0341EV10 EV9 新沿留 (a)–(g) 七面续取证窗（菜单线纯取证窗；E-0341 增补 EV10＝七面全闭＋勘正候选七；3 REA job 51 调用全零 isError＋零桥探针 36/36 --write/--check 双跑同哈希 64d3795a…；零 crates/ 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a＋哨兵 clean（开工 HEAD 48947773＝WSIM-EV23，比任务书快照 fe31feba 新两笔 daf4bbf8/48947773 均对局线零域交集）＋台账末节实读 R220＝零撞号顺延实取 R221＋盘面在途件（CAM cam-finish-brief 未跟踪件）零触碰零卷入＝查库先行＝逐件地址全库 grep（6f863640→事实㉚/L27 join 零重证；6f86f220→e0325 L159＋ev8 S3；6f85bc80→e0313k＋E9-⑦；6f85e700→e0325 L144；6f850a70→事实㉚ 尾五连＋ev6 S3；6f84d260→ev8 packer；6f850df0→EV9-②＋e0325 L155/L1147；空洞确认＝6f864be0/6f85dc30/6f85e2e0/6f83ded0/6f8663c0/6f8664e0/6f04ea40/6f8640b0 体级＋37 wrapper 上行 callers 方向性＝ev30 补录）＋既有摘要 join＝ev4-sidemap S4（state 枚举＋cb2 全表）/e0231（RTTI vft 行）/e0325 L129·L131·L132·L444（wrapper 站直击）/e0319q8b（GameAd 链）＝REA 三 job（ev30-a 10 调用 batch_decompile 12 体＋callers 6f8640b0=[]＋info×9；ev30-b 37 调用 wrapper callers 全谱；ev30-c 15 体语义扩查）＝七面全闭＝〔d〕泵四宿主挂接语境（cb2 宿主 6f863640→回调 6f860ff0；三通道宿主 6f864be0→6f8616d0＋case2=6f861720 退场清理；NetRouter 宿主 6f86f220→6f871f70＋case2=6f8742b0；四宿主 .text 零直调＋imm32 注册面 {6f85cde0 vt+0x38 段/6f85a560 重指段/6f85b2e0/Router 域}）＝〔e〕a1b0 零直调双通道闭（REA 空↔E8+E9 0 站）＋6f85dc30=[ECX+0x34] 链查找体级＋6f85e2e0=全局会话链查命中清 [ECX+0x5c] bit0＝〔f〕6f85bc80=下载记录开档臂（会话链查→6f85c2b0 查重→kind 0x2b 事件→6f84f0f0 开档二支：返0→Ordinal_401 缓冲/非0→[rec+0x23c]=[rec+0x218] 续传＋FUN_6f850280(子码1)→[rec+0x240]=1→6f85bec0）＋6f85e700 esi 源=FUN_6f84f7a0 落盘体返回值（@0x6f85e98e mov esi,eax）＝〔c〕parser 槽形逐槽对位＋勘正候选七（比较槽[-0x10]=栈流对象游标域 obj+0x14＝谓词=游标==入口 EDX 严格消费长度门非「读值==期望值」；[-0x14]=入口 EDX；出参结构=caller 压栈；reader 原语出参栈传写原始地址；6f8663c0=25B 结构四原语组合/6f8664e0=u8+u32/6f83ded0=16B blob→6f04dc60(EDX,0x10)；6f8536a0 E8 恰2站 {0x6f85ec0b∈cb1 分派器,0x6f86046e∈cb2 op0x16 handler 6f860450}）＝〔g〕6f850df0 四参形全定谳（arg1=(op==0x0C) 旗/arg2=帧流首 u16 [ebp-0x41c]（6f866590→6f04d420 读包装 @0x6f86294b）/arg3=[-0x444]=载荷指针/arg4=[-0x438]=载荷长度；crc 门=第二 u16 [-0x418]==crc32(payload,len−2) 低16 @0x6f8629b5＝e0325 真核 join；GetTickCount 经 FUN_6f154d30 @0x6f862a4b→[-0x418]＝Ghidra 伪码 local_41c 槽名漂移注记；EMA [client+0x13c]=(7×[node+0x58]+首u16)>>3＝e0325 tick 累计 join；e0325 三参措辞 (len,is0x0C,tick) 位次全错位＋尾参缺）＝〔b〕kind 0x27 双路闭合＝三记号同值异域互不耦合（wire op 0x27 ACK=CNetClient::Game 虚方法 slot33〔vft 0x6FA67898+0x84，e0231 RTTI join；6f8640b0 零直调＋零 .text imm32＋全文件恰1 imm32 @.rdata 0x6FA6791C〕/EngineNet kind 0x27=离房拆除通知事件（唯一站 0x6f85a71e∈6f85a560 双通道闭；thiscall ECX=[ebp-0x4c]）/动态 {0x1e,0x1f}=0x0C/0x48 输入臂；6f8628a0 兼抛 kind 0x2a @0x6f862c70 [client+0x1b0] 门＝置位方沿留）＝〔a〕37 kind 上行 callers 全谱＋语义名衍生表（34/37 具名衍生：低段 0x1..0xd=NetProvider 层 {0x1 连接态/0x2 断开/0x3 搜索启动/0x5 状态5臂/0x6·0x7·0x8=GameAd 新增·更新·移除/0x9·0xa=枚举武装·完成/0xb·0xc=请求节点新建·更新/0xd 节点处理}；高段 0x10..0x2f=client 会话对局 {0x10 会话建立装载/0x11 provider 收尾/0x13 状态3→2/0x16 收0x06/0x18 玩家就绪位/0x19 SLOTINFO装载/0x1a 倒计时开始/0x1b 装载完成/0x1c 全员就绪/0x20 聊天/0x24 lag屏/0x25 lag归零/0x26 lag解算/0x28 移交记录/0x29 倒计时域/0x2a 冲账清/0x2c·0x2e=cb2 0x40·0x47/0x2f journal}；0x12/0x14/0x21 三枚零静态 raiser 双通道闭归他机；全部标注「衍生」非观察名）＝验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 无 cargo 门〕）＝probe_e0341ev10_residues.py 36/36 PASS（班中实录＝四跑收敛：首跑 23/32 五类自身钉值/设计笔误〔E8 普查验证窗 VA/文件偏移混用→弃用改 ev9 raw 先例形＋imm32 只扫 .text 漏 .rdata vtable＋站前 push 地址硬编码＋S7 raw 键内点地址 0x6f85a21e〕＋二跑补丁 heredoc 半化反斜杠 b"\xe8"→b"è" SyntaxError＝在档坑复发删件 Write 全量重写＋三跑 34/36 两红 §5 反汇编窗长度截断加宽全绿）＋摘要 64d3795aecc1961d 开头双跑逐字节同＋行尾守恒（e0341.md 纯 LF 追加 +103/0 CR=0 216091→240351B；台账/tr-glue LF 保持）＝账目＝docs/evidence/e0341.md（增补 EV10 纯 LF 追加）＋.zcode/plans/menu-parity-ledger.md（R221 节追加）＋docs/tracks/tr-glue.md（前沿行 ⓪221 前置整行替换滚动链 +1 档）＋evidence/{jobs/ev30-a-bodies.json,ev30-b-wrappercallers.json,ev30-c-kindcallers.json,raw/out-20261212192815-ev30-a-bodies-5my2.json,out-20261212192818-ev30-b-wrappercallers-defp.json,out-20261212193334-ev30-c-kindcallers-bq96.json,parsers/probe_e0341ev10_residues.py,summaries/e0341ev10-residues.txt}＋.zcode/plans/menu-ev30-20261213.md（任务记录新件 LF）＝探针工作件/伪码导出/追加文本留 .local/menu-ev30/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R222 起）＝EV10 新沿留 (i)–(vii)（kind 0x2a [client+0x1b0] 置位方＋0x12/0x14/0x21 运行期入路/6f85cde0 vt+0x38 四宿主注册语境全形/dc30 链 [ECX+0x34] 宿主对象＋6f84f7a0 返回值码表/帧流首 u16 业务名/三他宿主体内未名体 {6f861460,6f8616d0,6f871f70,6f874630,6f870bd0,6f8711e0,6f867540,6f86a690,6f85c2d0,6f862ec0}/cb2 op0x16 handler 6f860450 体级/衍生语义名精确业务名对合）＋勘正候选七消费归下一消费窗（E9-⑥ 措辞「期望值」→「游标==入口 EDX 严格消费长度门」，锚值零改）＋(viii) EV7 (p)(q) 运行期维持＝他窗在途件（CAM cam-finish-brief）零触碰零卷入

## R222（2026-12-13）MENU-W19 E-0341EV10 定谳面消费窗（菜单线纯消费写码窗；消费 ee1378e9＝E-0341 增补 EV10 事实E10-①–⑦＋勘正候选七到 menuflow/lan 系注记与套件机械锚＝注记级零行为 零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`＋哨兵 clean（开工 HEAD `8a61b44d`＝REPLKEY-FIX-W render 台账第 82 轮，比任务书快照 ee1378e9 新一笔＝对局/render 线零域交集班中并行窗先落库；任务书避雷清单所列 render_team_color_e0279.rs M＋.bak 已由该窗落库收口现树干净）＋台账末节实读 R221＝零撞号顺延实取 R222＋tr-glue 前沿行现读 ⓪221＋盘面在途件（CAM cam-finish-brief 未跟踪件＋班中新现 world_build.rs/terrain_overlay mesh.rs M 件）零触碰零卷入＝查库先行＝产品侧全库 grep EV10 关键词（16 地址＋期望值谓词＋0x27 ACK）＝消费候选正主恰两处（lan.rs EV9 登记段收口行＋其 E9-⑥ 转录措辞行「期望值谓词」＝候选七消费正主；w3gs.rs lag_accumulate=e0325 增补二另一累计面异域零涉；lan_net.rs TurnMerged=W18 已收口零新增域）＝落注四面＝〔①lan.rs GameStarting 客机臂注记块收口〕〔EV10 定谳面消费收口〔MENU-W19 R222〕〕七面全形登记段（E10-① 泵四宿主挂接语境全定谳＝四宿主全表 {cb1 6f85a1b0→6f85e440, cb2 6f863640→6f860ff0, 三通道 6f864be0→6f8616d0＋case2=6f861720 退场清理, NetRouter 6f86f220→6f871f70＋case2=6f8742b0}＋四宿主 .text 零直调＝fn 指针注册入路实锤＋imm32 注册面 {6f85cde0 vt+0x38/6f85a560 重指段/6f85b2e0/Router 域}／E10-② a1b0 零直调双通道闭＋dc30=[ECX+0x34] 链查找＋e2e0=全局会话链查清 bit0／E10-③ bc80=下载记录开档臂＋e700 esi 源=6f84f7a0 落盘体返回值／E10-④ parser 槽形逐槽对位＋reader 组合体 6f8663c0=25B 结构/6f8664e0/6f83ded0＋caller 双站 6f8536a0 E8 恰 2 站／E10-⑤ 6f850df0 四参形全定谳＝arg1 旗/arg2 帧流首 u16（EMA tick 累计样本源）/arg3·4 载荷指针·长度＋crc 门＝第二 u16==crc32 低16＋Ghidra local_41c 槽名漂移注记＋e0325 三参措辞位次全错位＋尾参缺勘正落注（EV10 节原文不回改本节为准）／E10-⑥ kind 0x27 双路闭合＝三记号同值异域互不耦合＝wire ACK=NetClient::Game 虚方法 slot33（vft 0x6FA67898+0x84＝全文件恰 1 imm32 @.rdata 0x6FA6791C；e0231 join）/EngineNet kind 0x27=离房拆除通知唯一站 0x6f85a71e∈6f85a560/动态 {0x1e,0x1f}=0x0C/0x48 输入臂＝候选六「双路关系待验」全闭＋新面 6f8628a0 兼抛 kind 0x2a @0x6f862c70／E10-⑦ 37 kind 上行 callers 全谱＋语义名衍生表 34/37（低段 0x1..0xd=NetProvider 层 13 枚/高段 0x10..0x2f=client 会话对局 21 枚/0x12·0x14·0x21 三枚零静态 raiser 双通道闭归他机）＋EV10 新沿留 (i)–(vii) 接转下一取证窗）＝〔②lan.rs E9-⑥ 措辞行勘正正名〕勘正候选七消费（W17 裁定五先例同形）＝「七体全同形期望值谓词」→「七体全同形谓词＝游标==入口 EDX＝严格消费长度门」（比较槽 [-0x10]=游标域 obj+0x14 读原语逐读递增/[-0x14]=入口 EDX=期望消费长度；E9-⑥ 原文不回改本节为准＝EV10 节为准；锚值零改）＝〔③countdown.rs 档头〕注记对齐行接 MENU-W19 R222（本档零新增域）＝〔④套件〕档头/权威面/摘要清单更新（EV10 段＋e0341ev10-residues 36/36 同哈希 64d3795a…8201 入列）＋T13 新增＝EV10 定谳面机械锚六组 41 钉（(a) wire ACK 0x27 虚方法 slot33＝vft 0x6FA67898+0x84 机械算术＋slot33 槽值 b0 40 86 6f @0x6FA6791C＋前四槽 16B {6f864a50,6f85c150,6f85c220,6f863cc0}＋kind 0x27 唯一站 E8→6f850a70 @0x6f85a71e＋站前 thiscall ECX 8b 4d b4/(b) parser compare 序列 18B @0x6f8536fa＝游标==入口 EDX 门·候选七锚面锚值零改＋parser 双站 E8→6f8536a0 {0x6f85ec0b,0x6f86046e}＋cb1/cb2 站前形/(c) 游标递增＋出参写四钉 88 08·ff 46 14·89 08·83 46 14 04/(d) esi 源五钉（6f85e962/986/98e/9a5/9a6）/(e) 6f850df0 站窗 18 钉＝push disp32 形两处＋movzx 首 u16＋EMA 序列五钉＋cmp bl,0xc＋push esi＋sete al＋EMA 写站 mov [edi+0x13c],edx＋push eax＋call→6f850df0＋装载双站＋crc call→6f841200＋crc 门 66 39 85 e8 fb ff ff/(f) 注册面四钉 push 6f863640·6f85a1b0·6f86f220＋mov edx 6f864be0＝ba 形）；期望值经消费窗 PE 直读对拍脚本 **41/41** 逐组机械核（班中实录＝首跑 8/34 三类自身笔误＝bytes/list 比较型＋push disp32 形两处＋站窗尾序地址误设，机械 dump 改钉后二跑 40/41 仅剩 crc 门 66 39 85 形笔误〔cmp r/m,r 非 cmp r,r/m〕改后全绿＝自检红先核自己钉值先例再证；脚本留 .local/menu-w19/ 不入仓）＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0（主树 9.34s）＋套件 menu_chatroom_countdown_e0341 **13/13**（T1–T12 零回归＋T13 新增；T13 班中一笔 assert 消息字面 {} 转义编译红〔在档坑〕＋rustfmt 三处手折行真 DIFF 当场归一；fmt 后复跑同值）＋同域四套件零回归（menu_lan_e0325 8/menu_lan_ingame_e0325 5/menu_lmload_e0338 5/menu_lmload_savedgame_e0338 6）＋lib 过滤 menuflow:: **148/148**＋glue:: **222/222**（R218 基线同值零回归）＋rustfmt 触及三件 --check 幂等 CLEAN（原树直跑）＋行尾守恒（触及三件 i/lf w/lf 纯 LF 保持 CR=0；git diff --numstat 增量方向 countdown 4/3·lan.rs 89/3·套件 290/4〔4 删＝档头措辞行换写＋T13 vec 展开归一〕零异常删除）＝账目＝crates/war3/src/menuflow/runtime/lan.rs（E9-⑥ 措辞行正名＋EV10 定谳面登记段）＋crates/war3/src/menuflow/lan/countdown.rs（档头注记对齐行）＋crates/war3/tests/menu_chatroom_countdown_e0341.rs（档头/权威面/摘要清单/模型来源＋T13 新增）＋docs/evidence/e0341.md（消费注记九纯 LF 追加 240351→247752B CR=0 前缀逐字节核）＋本台账 R222＋docs/tracks/tr-glue.md（前沿行 ⓪222 前置整行替换滚动链 +1 档）＋.zcode/plans/menu-w19-20261213.md（任务记录新件 LF）＝对拍脚本/追加文本/日志留 .local/menu-w19/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R223 起）＝EV10 新沿留 (i)–(vii)（kind 0x2a [client+0x1b0] 置位方＋0x12/0x14/0x21 运行期入路/6f85cde0 vt+0x38 四宿主注册语境全形/dc30 链 [ECX+0x34] 宿主对象＋6f84f7a0 返回值码表/帧流首 u16 业务名/三他宿主体内未名体十枚 {6f861460,6f8616d0,6f871f70,6f874630,6f870bd0,6f8711e0,6f867540,6f86a690,6f85c2d0,6f862ec0}/cb2 op0x16 handler 6f860450 体级/衍生语义名精确业务名对合归运行期）＋(viii) EV7 (p)(q) 运行期维持＝他窗在途件（CAM cam-finish-brief＋world_build.rs/terrain_overlay mesh.rs M 件）零触碰零卷入

## R223（2026-12-13）MENU-EV31 E-0341EV11 EV10 剩余沿留 (i)–(vii) 续取证窗（菜单线纯取证窗；E-0341 增补 EV11＝六件全闭＋勘误候选八/九；2 REA job 13 调用全零 isError＋零桥探针 131/131 --write/--check 双跑同哈希 6852dcc9…d9a8；零 crates/ 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a＋哨兵 clean（开工 HEAD 57d1b5ec＝WSIM-EV24 battle 台账 R291，比任务书快照 fa3b3dff 新一笔＝对局线零域交集班中并行窗先落库）＋台账末节实读 R222＝零撞号顺延实取 R223＋tr-glue 前沿行现读 ⓪222＋盘面在途件（CAM world_build.rs/terrain_overlay mesh.rs M 件＋cam-finish-brief/ev30-c-template 未跟踪件）零触碰零卷入＝查库先行＝13 地址 docs/evidence＋evidence/raw 全文 grep 全命中零重证基础＋raw 体级甄别（address+pseudocode 扫描）＝在库引闭三件 {6f85cde0→ev22e/ev24-d、6f8711e0/6f871f70→ev26-b}＋6f8628a0→ev30-a＋既有语义 join {6f862490=EV8 0x16/6f856d30=EV8 0x01/0x6fbf1438 表对象=EV3 L27/0x6fbf1458 会话表互斥=EV3 slot13/6f78a5c0=E92B 在库体/ClientTurnsSync RTTI=e0002+e0231}＝真空洞十体＋dc30 caller 全谱＋八 callee 臂→ev31 补录＝REA 两 job＝ev31-a 12 调用（batch_decompile 10 体 {6f860450,6f861460,6f8616d0,6f874630,6f870bd0,6f867540,6f86a690,6f85c2d0,6f862ec0,6f84f7a0} 全 resolved＋procedure_callers 6f85dc30={6f85a1b0,6f85a9b0,6f862570,6f863640} 四站＋info×10）/ev31-b 1 调用（batch_decompile 8 臂体 {6f8617b0,6f860810,6f840450,6f863da0,6f8638e0,6f875910,6f8673b0,6f866f00} 全 resolved）＝六件全闭＝〔E11-①〕(i) 前半 [client+0x1b0] 生命周期全定谳＝置位站恰 1＝FUN_6f85a9b0 看门狗 state-7 臂（@0x6f85ab69 写 1→call 6f8510d0 kind 0x29 wrapper @0x6f85ab73＝0x29 与置位成对、wrapper this=[client+0x58] 子对象；门链 state7 @ab08→GUID 门 node+0x90 vs DAT_6fa66bc8〔FUN_6f840450=16B memcmp 谓词新登记〕→4000ms 泵钟基双查 [+0x1ac] @ab34/ab51→未武装门 @ab5e）＋批量泵门 state7∧1b0==0∧210!=0→6f85c2d0（1b0==1 时泵停摆 60s 看门狗武装链）＋清零站恰 3＝{6f8628a0 @0x6f862c66 清→0x2a wrapper 6f850a10 @0x6f862c70〔E10-⑥ join〕＋journal 调 6f85dba0＋[client+0x1ac]=now 泵钟基重置；6f85b740 拆除体 @0x6f85b7ba 清→0x2a @0x6f85b7c4；新登记 6f86c6e0 Router 侧清场臂 @0x6f86c78e 无 0x2a〔callers {0x6f871cb0,0x6f874e70}〕}＋census 写 4 读 5 全谱＝0x29/0x2a 事件对与旗写清逐站成对＝〔E11-②〕(i) 后半 0x12/0x14/0x21 四通道＝E8/E9 三 wrapper 全零站维持＋imm32 全文件＝0x12/0x14 wrapper 各恰 4 站全落 .rdata 且成对相邻 dword {0x6FA6751C/20,0x6FA67618/1C,0x6FA676EC/F0,0x6FA677F8/FC}＋四表尾邻类名串 NetProviderLOOP.cpp/BNET.cpp/LTCP.cpp/.cpp（PE 直读）＝NetProvider 四类 vft 尾块各含 (0x12,0x14) 相邻双槽＝fn 指针虚表登记入路（0x27 .rdata 通道同形先例）＋0x21 三通道全负（E8/E9+imm32+vtable）＋勘误候选九＝E10-⑦「零静态 raiser」收窄为「零直调、有 .rdata vtable 登记站」＝〔E11-③〕(ii) cde0 注册语境全形＝pump 原语 call 6f164620 @0x6f85c440（EDX=6f864be0 T13 join）＋前站 call 6f164670 @0x6f85c431（0x164xxx 原语族两件新登记）＋分派器 fn 指针写 [param_1]=0x6f8616d0 @0x6f85c44a（唯一登记入路：E8/E9 零站+imm32 恰此 1 站）＋push 0x6f863640 @0x6f85d078→push edi→call [edx+0x38] @0x6f85d07f＝vt+0x38 虚调用实锚（E10-① 名称由来落位）＝〔E11-④〕(iii) dc30 宿主对象＝全局管理单例 0x6fbf1438（EV3 L27 join；+0x34=0x6fbf146c=全局会话链头存储位）四 caller 逐站 mov ecx,0x6fbf1438 {0x6f85a306,0x6f8637aa,0x6f85ac0c,0x6f862694}＋arg 形=[宿主+0x40] 会话键/锁号/&栈出参/0/1＋锁 0x6fbf1458（EV3 slot13 join；6f860450/6f861460 三站钉）＋6f84f7a0 落盘体码表 {1=成功 @0x6f84f903/0x2C=44 CreateFile 失败 @0x6f84f8c8/0x35=53 写失败→删档支 6f156530 @0x6f84f922/0x6f84f939} ret 0x14 五栈参+ECX this（下载记录 +0x2c2 锁 +0x4e2 根路径）＋CreateFile 站 '????'/0x8000000/CREATE_ALWAYS/GENERIC_WRITE＝〔E11-⑤〕(iv) 8628a0 帧流静态面＝[-0x434]=0x6f95211c（与 cb1 parser 同 vtable join）+游标 0 初始化+[-0x438]=len−2+超长门 0x5ae（1460 域）＝[u16 A][u16 B=crc][payload] 读序＋A 非 len 静态旁证（EMA 公式 join）＝业务名终判归运行期维持＝〔E11-⑥〕(v)+(vi) 十体体级全闭＝6f861460 断开臂（[this+0x3c]==EDX 事件码门→6f85c360 arg0 清向→三重门 {state<7∨[+0x24c]!=0∨[+0x144]==0}→6f85b740 拆除 vs lag 臂 {6f8638e0→6f864ae0(state→9 携 [+0x58])→6f863c70→6f864980(0xbb8=3000ms EV5 join)}；E8 2 站∈cb2 宿主）/6f8616d0 分派器（byte1→6f8617b0〔6f852c50 门→6f856d30=EV8 0x01 H→C 0x46 join〕/byte0x1b→6f860810 恒 0 桩/default 2；ret 0x14）/6f871f70 Router_cb 头门+switch 全臂＋6f8711e0 dc30 同构孪生（ev26-b 引闭零重证）/6f874630 Router 会话虚分发臂（[this+0x38] 链→[node+0x10]==0 门→6f875910 脱链→vtable slot0 虚调用携 node；E8 4 站）/6f870bd0 Router epoch 分配+入链（[+0x18]++ wrap→[+0x1c]=1→[+0x34] id census 查重→[+0x30] 头插；Router 域布局 {+0x18/+0x1c/+0x20/+0x24/+0x30/+0x34/+0x38}；E8 2 站）/新面 6f86a690=H→C 0x15 帧构造发送体（push 0xf7+push 0x15+u32 0+6f866f00 三 dword+0x10→6f1648e0；E8 1 站+E9 尾跳 thunk @0x6f86a850）/6f85c2d0 批量泵体级（门 [*([+0x148])+0x3c]≠0∧[+0x210]≠0→delay=max(0xc8,([node+0xc]×0x3e8) 倒数除 0xd1b71759→>>10)→6f845120(0,&delay) EV7 (n) join→6f863da0 逐节点→尽 [this+0x210]=0；caller 四站=e0325 join）＋6f863da0=wire 0x26 turn 帧发送臂（push 0xf7+push 0x26+u32 len+6f867170 tick u32 写体→6f1648e0）/6f862ec0=ClientTurnsSync unlink+recycler release（0x74B+RTTI .?AUClientTurnsSync@Net@@ @0x6fbb72d8+原语 6f78a5c0 三锚）＝勘误候选八＝E10-⑥「发送」语义名误标（真发送站=6f1648e0）/6f867540+6f8673b0=HandoffReady_PLAYER 槽 setter+0x11B/条 grow（shl 4+add＝param×17；Ordinal_405 thunk 0x6f12062e→401→403；新 RTTI 实名 .?AUHANDOFFREADY_PLAYER@Net@@ @0x6fbb7374＝HandoffReady 族第三实名；typed-free 0x6f1205ce）/6f860450 cb2 op0x16 handler 体级（parser 6f8536a0 门→[rec+0x40]→state9 门→[sess+0x274] HandoffReady 条目→6f862490＝EV8 0x16 语义 join→成功返 2；E8 1 站∈cb2 分派器）＋新面 wire 0x0C/0x48 输入臂 thunk 对 6f861800/6f861820（push op→call 8628a0＝E10-⑥ 输入臂实体化；8628a0 callers 3 站 {0x6f861810,0x6f861830,0x6f8615c6 跳表臂沿留}）＝验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 无 cargo 门〕）＝probe_e0341ev11_residues.py 131/131 PASS（班中实录＝三跑收敛：首跑 123/130 七红全自身钉值笔误＝census 地址约定差一位〔ModRM 字节址〕＋watchdog ECX 站距 call −9 非 −5＋push 0x6f863640 字节序笔误 4036/4063〔并因此发现后随 FF 52 38＝vt+0x38 虚调用实锚〕＋movzx 长度笔误＋FF 12 站址 −1＋S8 join 误用 ev31a＋搜串带错 0x 前缀；capstone 中点起解伪影一处＝ab5f 起解把 ab5e cmp 门误读 mov esi——字节 dump 对拍定谳＝自检红先核自己钉值先例再证）＋行尾守恒（e0341.md/台账/tr-glue i/lf w/lf 纯 LF 保持 CR=0）＝账目＝docs/evidence/e0341.md（增补 EV11 纯 LF 追加）＋本台账 R223＋docs/tracks/tr-glue.md（前沿行 ⓪223 前置整行替换滚动链 +1 档）＋evidence/{jobs/ev31-a-bodies.json,ev31-b-callees.json,raw/out-20261213021455-ev31-a-bodies-sr1t.json,out-20261213022302-ev31-b-callees-zj94.json,parsers/probe_e0341ev11_residues.py,summaries/e0341ev11-residues.txt}＋.zcode/plans/menu-ev31-20261213.md（任务记录新件 LF）＝探索脚本/伪码导出/追加文本留 .local/menu-ev31/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R224 起）＝EV11 新沿留 (a)–(f)（6f852c50 门体+DAT_6fa66bc8 GUID 块语义/8628a0 第三 caller 0x6f8615c6 宿主体+0x6f861840 臂族/6f164620·6f164670 pump 原语体级/6f86c6e0 清场臂体级/CDataStoreCache<1460> vft VA+6f866f00 三 dword 域业务名/批量泵倒数除法精确商域）＋(vii)(viii) 运行期维持（0x12/0x14 vft 槽宿主调用语境+精确业务名/EV7 (p)(q)）＝他窗在途件（CAM world_build.rs/terrain_overlay mesh.rs M 件＋cam-finish-brief/ev30-c-template 未跟踪件）零触碰零卷入

## R224（2026-12-13）MENU-W20 E-0341EV11 定谳面消费对齐窗（菜单线纯消费写码窗；消费 9433bd2c＝E-0341 增补 EV11 事实E11-①–⑥＋勘误候选八/九到 menuflow/lan 系注记与套件机械锚＝注记级零行为 零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；开工台账末节实读 R223＝任务书快照一致零撞号顺延实取 R224；开工 HEAD `9433bd2c`＝任务书快照一致（班中 HEAD 前移 `ad3c6e8e`＝INDEX-W18 索引补登窗＝EVIDENCE.md/TRACKS.md 面＝本窗三共享档 blob 基点零涉维持 9433bd2c 读法）；哨兵 clean＋盘面在途件（CAM cam-finish-brief＋ev30-c-template 未跟踪件；ev31-{a-class,b-asm,c-tables} job/raw 未跟踪件＝ad3c6e8e 注记定谳 CAM-CLASSARG-W 产物〔58d4dacc〕跨线撞前缀）零触碰零卷入＝查库先行＝产品侧全库 grep EV11 关键词（0x1b0/6f8628a0/6f863da0/6f86a690/6f85c2d0/6f1648e0/6f862ec0/6f8616d0/6f860450/0xD1B71759/真发送站/0x26/0x15/0x5ae/HANDOFFREADY/ClientTurnsSync）＝消费候选正主四处 {glue/w3gs.rs 常量 doc 族〔OP_TURN_EMPTY 0x0C/OP_TURN_PENDING 0x48/OP_ACTION 0x26/TURN_RECV_MAX_DATA 0x5ae/crc16_of「0x6f8628a0 真核」/batch_wait_ms「批量泵 emu E4」＝EV11 体级闭恰对合其既有式〕/lan_net/client_session.rs flush_actions 批泵 doc/runtime/lan.rs GameStarting EV10 段收口行/套件 T13 既有钉零冲突〔cb2 表 0x0c→6f861800·0x48→6f861820·0x16→6f860450 地址登记＝EV4 面，EV11 补体级语义〕}＝其余 EV11 新地址产品侧零命中零旧读法漂移＝落注六面＝〔①runtime/lan.rs GameStarting 客机臂注记块 EV11 段〕〔EV11 定谳面消费收口〔MENU-W20 R224〕〕E11-①–⑥ 全形（E11-① [client+0x1b0] 置位站恰 1＝watchdog state-7 臂 FUN_6f85a9b0 写 1 @0x6f85ab69→kind 0x29 wrapper FUN_6f8510d0 即抛＝事件与置位成对＋GUID 门 FUN_6f840450＝16B memcmp 谓词 mov edx,0x6fa66bc8 @0x6f840455＋清零站恰 3 {journal 6f8628a0→kind 0x2a wrapper 6f850a10＋泵钟基重置/拆除体 6f85b740/Router 侧清场臂 6f86c6e0 无 0x2a〔callers {0x6f871cb0,0x6f874e70}〕}＋批量泵门三查→6f85c2d0；E11-⑥ 批量泵体级＝delay 积高 dword>>10 全序（mov eax,0xD1B71759/imul ecx,[edi+0xc],0x3e8/mul ecx/mov edx,0xC8/shr eax,10/cmova＝max(0xc8,·)＝>>42）→6f845120(0,&delay)〔EV7 (n) join〕→6f863da0 逐节点→尽 [+0x210]=0＋caller 四站＝e0325 事实⑦ join；E11-② kind 0x12/0x14 wrapper 各恰 4 站全落 .rdata 成对相邻 dword＝NetProvider 四类 vft 尾块双槽＋勘误候选九消费＝E10-⑦「三枚零静态 raiser」收窄指针（「零直调、有 .rdata vtable 登记站」；0x21 三通道全负维持；E10-⑦ 原文不回改本节为准）；E11-③ cde0 注册语境＝pump 原语 6f164620/6f164670 新登记＋分派器 fn 指针写 [param_1]=0x6f8616d0＝唯一登记入路＋push edi→FF 52 38 @0x6f85d07f＝vt+0x38 虚调用实锚＝E10-①「vt+0x38 挂接段」名称由来落位；E11-④ dc30 宿主＝全局管理单例 0x6fbf1438（[单例+0x34]=0x6fbf146c 会话链头 EV3 L27 join；锁 0x6fbf1458 EV3 slot13 join）＋6f84f7a0 落盘码表 {1/0x2C/0x35→删档支}＝E10-③ esi 源闭；E11-⑤ 8628a0 帧流静态面＝[u16 A][u16 B=crc][payload] 读序＋超长门 cmp esi,0x5ae @0x6f8628f2＋A 非 len 旁证；E11-⑥ 十体体级全闭＝6f861460 断开臂/6f8616d0 三通道分派器/6f874630 Router 虚分发/6f870bd0 Router epoch+入链/新面 6f86a690＝H→C 0x15 帧构造发送体/6f863da0＝wire 0x26 turn 帧发送臂/6f862ec0＝ClientTurnsSync unlink＋recycler 释放＝勘误候选八消费＝E10-⑥「FUN_6f862ec0 发送」语义名误标指针（真发送站=FUN_6f1648e0 维持；E10-⑥ 原文不回改本节为准）/6f860450＝cb2 op 0x16 handler 体级/6f867540+6f8673b0＝HandoffReady_PLAYER setter＋0x11B/条 grow＋新 RTTI .?AUHANDOFFREADY_PLAYER@Net@@ @0x6fbb7374＝HandoffReady 族第三实名/新面 wire 0x0C/0x48 输入臂 thunk 对 6f861800/6f861820＝E10-⑥ ③实体化）＝〔②countdown.rs 档头〕对齐行接 R224＝〔③glue/w3gs.rs 五处 doc〕OP_TURN_EMPTY/OP_TURN_PENDING＝输入臂 thunk 对体级（6A 0C/6A 48→call 6f8628a0）/OP_ACTION＝发送臂 6f863da0 体级→真发送站 6f1648e0/TURN_RECV_MAX_DATA＋crc16_of＝E11-⑤ 0x5ae 门＋读序/batch_wait_ms＝体级对合（>>42 与既有式逐位对合＋caller 四站＋精确商域＝沿留 (f)；公式零改）＝〔④lan_net/client_session.rs〕flush_actions doc 行 EV11 对合指针＝〔⑤套件〕档头四处更新＋T14 新增＝EV11 定谳面机械锚四组 43 钉〔(a) 0x1b0 生命周期 11 钉＝置位窗三站＋批量泵门三站＋清零站对（journal @0x6f862c4b→6f850a10/拆除体 @0x6f85b7af→6f850a10）＋GUID 谓词 BA C8 6B A6 6F @0x6f840455＋(b) 四类 vft 尾块 4 钉＝{0x6FA6751C/18/EC/F8} 各 8B＝{20 0B 85 6F,50 05 85 6F}＋(c) cde0 语境 5 钉＝E8→6f164670/E8→6f164620/C7 00 D0 16 86 6F @0x6f85c44a/57 FF 52 38 @0x6f85d07e＋(d) 十体新面 23 钉＝8628a0 帧流 2/63da0 3（68 F7/6A 26/E8→6f1648e0）/6a690 3（68 F7/6A 15/E8→6f1648e0）/thunk 对 4（6A 0C→E8→6f8628a0/6A 48→同）/616d0 头全形 26B/批量泵 delay 序列 8（B8 59 17 B7 D1/69 4F 0C E8 03/F7 E1/BA C8/C1 E8 0A/0F 47 D0/E8→6f845120/E8→6f863da0）/RTTI 双实名 2＝期望值消费窗 PE 直读对拍脚本逐组机械核（基线双跑同哈希 6f87f776…a305；班中两笔证据措辞形差按实 dump 定形＝push 0x26/0x15 实为 6A imm8 形非 68 形、GUID 站 BA 实在 0x6f840455；脚本留 .local/menu-w20/ 不入仓）〕＝〔⑥勘误候选八/九消费指针〕落 ① EV11 段＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0（主树 8.34s 零 warning）＋套件 menu_chatroom_countdown_e0341 **14/14**（T1–T13 零回归＋T14 新增；fmt 后复跑 t14 同绿＝T14 首跑一次过零钉值笔误）＋lib 过滤 menuflow:: **148/148**＋glue:: **222/222**（R218/R222 基线同值零回归；裸词 glue 223 系多命中他处测试＝:: 形口径为准）＋rustfmt 触及五件 --check 幂等 CLEAN＋行尾守恒（触及五件纯 LF 保持 CR=0）＝账目＝crates/war3/src/menuflow/runtime/lan.rs（GameStarting 注记块 EV11 段 +83/-0）＋crates/war3/src/menuflow/lan/countdown.rs（档头对齐行 +4/-1）＋crates/war3/src/glue/w3gs.rs（五处 doc 对齐 +25/-6）＋crates/war3/src/menuflow/lan_net/client_session.rs（批泵 doc 行 +4/-0）＋crates/war3/tests/menu_chatroom_countdown_e0341.rs（档头四处＋T14 新增 +284/-3）＋docs/evidence/e0341.md（消费注记十纯 LF 追加）＋本台账（R224 节）＋docs/tracks/tr-glue.md（前沿行 ⓪224 前置整行替换滚动链）＋.zcode/plans/menu-w20-20261213.md（任务记录新件 LF）＝对拍脚本/基线/追加文本/提交消息留 .local/menu-w20/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R225 起）＝EV11 新沿留 (a)–(f)（6f852c50 门体＋DAT_6fa66bc8 GUID 块语义/8628a0 第三 caller 0x6f8615c6 宿主体＋0x6f861840 臂族/6f164620·6f164670 pump 原语体级/6f86c6e0 清场臂体级/CDataStoreCache<1460> vft VA＋6f866f00 三 dword 域业务名/批量泵倒数除法精确商域）＋(vii)(viii) 运行期维持（0x12/0x14 vft 槽宿主调用语境＋精确业务名/EV7 (p)(q)）归下一取证窗＝他窗在途件零触碰零卷入

## R225（2026-12-13）MENU-EV32 E-0341EV12 EV11 新沿留 (a)–(f) 续取证窗（菜单线纯取证窗；E-0341 增补 EV12＝六件全闭＋cb2 op 全表机械重解＋wire 0x15 第二构造站新面；6 REA job 20 调用全零 isError＋零桥探针 113/113 --write/--check 双跑同哈希 43507bcf…；零 crates/ 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a＋哨兵 clean（开工 HEAD ade23a69＝MENU-W20 任务书快照一致）＋台账末节实读 R224＝零撞号顺延实取 R225＋tr-glue 前沿行现读 ⓪224＋**前缀让号**＝任务书建议 ev32 已被并行窗在途件占用（evidence/jobs/ev32-{a,b,c} 未跟踪件）＝按撞号配方让号实取 ev33＋盘面在途件（WSIM-EV25 e0250/e0340 M＋ev25/ev30 件；CAM cam-finish-brief）零触碰零卷入＝查库先行＝在库引闭四件零重证 {6f852c50→ev29-a raw、6f86c6e0→ev25-a raw、6f866f00/6f86a690→ev31-a/b raw}＋**CDataStoreCache<1460> vft 在库引闭**＝e0319 事实⑦ G7 vt 0x6f973210（EV31 沿留登记漏检 e0319＝查库补账非勘误）＝REA 六 job＝ev33-a 9 调用（batch_decompile {6f164620,6f164670,6f853cd0,6f861840,0x6f8615c6 内点→容器} 5/5＋callers×3＋info×5）/ev33-b 3 调用（batch_decompile {6f165a10,6f165bf0,6f8661e0,6f8665b0,6f866540,6f862730,6f8627c0} 7/7＋callers {6f861520,6f861840}）/ev33-c 1 调用（batch_decompile {6f865b70,6f853ac0,6f853c20,6f862d90,6f8654f0} 5/5）/ev33-d 1 调用（batch_decompile {6f866550}）/ev33-e 2 调用（batch_decompile 0x6f86f46f→容器 FUN_6f86f220＋info）/ev33-f 4 调用（callers {6f852c50,6f866f00,6f861520}＋batch_decompile {0x6f85f750,0x6f86be5d}→容器 {FUN_6f85f730,FUN_6f86be30}）＝六件全闭＝〔E12-①〕(a) 严格消费长度门族四体＝144B 同模板（掩蔽 {SEH scope, reader E8} 后逐字节全等）{852c50=u32 门（6f8661e0→6f04d4f0 读u32）/853cd0=u8+u32 门（6f8665b0→6f865b70→{6f04d3b0,6f04d4f0@EDX+1}）/853ac0=u8+u32 门（6f8664e0 EV10-④ join）/853c20=u32+u32 门（6f866550→{6f04d4f0,6f04d4f0@EDX+4}）}＋dtor 全走 [0x6f952120]=CDataStore slot1 InternalDestroy（e0319 join）＋consumed==expected sete（候选七同族四例）＋852c50 callers E8 3 站 {6f85f750∈FUN_6f85f730,6f8609f1∈FUN_6f8609e0,6f8617c1∈6f8617b0}＝REA {6f85f730,6f8609e0,6f8617b0} 双通道对合＋FUN_6f85f730=cb1 族臂新登记（门→856d30 H→C 0x46 中继骨 EV8 join→返 2/1 形）＋GUID 块 DAT_6fa66bc8 16B=全零＝NULL-GUID 静态面＋imm32 全镜像恰 1 站 @0x6f840456＝〔E12-②〕(b) cb2 分派器索引基定谳＝dec eax（index=op−1）＋0x51 byte map＋38 槽→**op 全表机械重解 37 非默认 op＝e0325「37 包」对合**（在库 join 行 9/9 零漂移；slot18 四 push 桩形 E8@+0x0C→op 0x14→6f8601c0 join 维持；op 0x1b→6f860810 EV11 恒 0 桩 join／op 0x18→6f860360 EV4 state10 join）＋FUN_6f861520=cb2 op 0x1a handler＝wire-op 预分派宿主（读 1B op 6f866540→6f04d3b0→双级跳表 byte 表 0x6f86165c/dword 表 0x6f86164c={case7→862730@0x6f8615e2, case 0x0C/0x48→8628a0@0x6f8615c6＝EV11 第三 caller 站 join 六实参形实锚, case 0x50→8627c0@0x6f8615fe, default}→ret 0xc）＋臂族＝862730（门 853ac0→锁(1)→链查→862d90 委托＝state≠10 门/state9∨{10∧p3==0}→862340 EV8 0x07 join/state>7→journal 85dba0→逐节点 [node+0xb4]==*EDX→[node+0x44]=[EDX+1] 写→8620e0 尾通知）/8627c0（**0x100000 持图旗门 EV22 (b) join**＋门 853c20→锁(0)→state{7,8}|{10}→锁内 {1577e0,85dba0,158440,850dc0 未名}→返 2）＋FUN_6f861840=cb2 op 0x11 handler＝lag(state8) 截止延长臂（门 853cd0 ECX=[ebp+0xc]/out &[ebp-8]={u8 op byte,u32 新截止}→锁 0x6fbf1458→链 [0x6fbf146c]→state==8→[sess+0x11c] lag 域→[node+0xb4] byte 匹配→[node+0x88]=min(45000=0xAFC8,max(old,new))＝EV7 (n) 45s 同值 join→[node+0x80]&2→8654f0（bit1 清＋[sess+0x23c] dec＋归零→6f85c620(7) state setter EV4 (j) join＋864b80）→unlock→ret 0xc）＝〔E12-③〕(c) 6f164620/6f164670=pump 臂装载原语（薄壳 null 守卫→6A 57+E8→0x6f120622 Ordinal_465 断言 thunk→尾 push edx+call impl；impl 6f165a10/6f165bf0=IAT [0x6f94e1a4] InterlockedCompareExchange 自旋位锁 [host+0x38]→inc→**[host+0x3c]/[host+0x40]=arg** ret 4）＋**批量泵门写读对合**＝[[client+0x148]+0x3c] 恰为 6f165a10 安装域＋callers REA {6f164620←{6f85a560,6f85c360}; 6f164670←{6f85a560,6f85c360,6f85ed10 cb1 0x15,6f85efb0 cb1 0x37,6f86f220,6f874de0}}＋Router host 安装面 [rec+0x3c]=FUN_6f1645d0()＝0x164xxx 族第三件新登记＝〔E12-④〕(d) 6f86c6e0=NetRouter::Game 对象原位重置体（vft 恢复 [edi]=0x6fa67a04 EV5 (q) join＋byte 清 {+0x14,+0x34,+0x44}＋[edi+0xcc]=0x14＋list1 [+0xd0..d8] 自哨兵 MENU-EV17 join＋cookie 157040＋u16 [+0x100] 清＋list2 [+0x1b0..b8]（E11-① 站 join）＋list3 [+0x1bc..c4]＋TExtraInstanceRecycler<Net::SyncEvent> vft [+0x1d0]=0x6fa67838＋6f78a330(4,4)＋[+0x1e8]=-1＋list4 [+0x1f8..]；callers E8 {6f871cb0,6f874e70} join）＝〔E12-⑤〕(e) CDataStoreCache<1460> vft=0x6f973210 复钉三锚（COL 0x6fa7aebc/slot0 6f2522a0/slot1 6f2521a0）＋86a690 vft 写两站 @0x6f86a708/0x6f86a7b0＋slot0 虚调用 FF 15 @0x6f86a720＋6f866f00 体级（6f04e1d0×3@f08/f12/f1c＋push 0x10+lea edx,[esi+0xc]+E8→6f8659f0@f28）＋EDX 直通（8b fa@0x6f86a6be+8b d7@0x6f86a75d）＋**三 dword 源域＝Router host FUN_6f86f220 逐节点 17B 记录 {u8 [node+0xb4], u32×4 [node+0x90..0x9c]}＝节点 GUID 块**（[node+0x90]=E11-① GUID 门同域 join）→wire 0x15 帧载荷={u32 0}+GUID 前 3 dword+6f8659f0(&GUID[3],0x10)＝衍生命名「节点 GUID 携带帧」＋callers E8 2 站 {0x6f86a765,0x6f86be5d∈**FUN_6f86be30=wire 0x15 帧第二构造站新登记**（ECX 方法形＋backfill=[ECX+0x10]+param_2）}＝REA {6f86a690,6f86be30} 对合＝〔E12-⑥〕(f) **0xD1B71759=3518437209=ceil(2^42/1250)**（e=146）⇒hi32>>10 两形式等价=floor(0.8·v)；双步形式全 v∈[0,0xffff] 精确；首个分歧 x0=30,123,606,249（v≈30.1M 域外）；v=250→floor(0.8·250)=200=0xc8 恰为钳值→delay(v)=max(0xc8,floor(0.8·v)) 全式闭＝验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 无 cargo 门〕）＝probe_e0341ev12_residues.py 113/113 PASS（班中实录＝三跑收敛：首跑 37 红全自身钉值形误＝len 错配/stub E8 偏移 +0x0A 误（实 +0x0B，slot18 四 push 变体 +0x0C→改桩窗首 E8 扫描）/reader thunk 带前导 push/866f00 窗截断/0xD1B71759×1250 手算 21 误（机械值 146）/S9 阈值式多除 1250/852c50 callers 严等判过紧＝字节 census 3 站含 2 新站；heredoc 坑复发一次＝补丁改 Write 落文件执行；op 0x14→6f8601c0 假冲突＝slot18 四 push 桩形伪影→dump 定谳 join 成立＝自检红先核自己钉值先例再证）＋摘要 43507bcfca0ec7f6 开头双跑逐字节同＋行尾守恒（e0341.md 纯 LF +52/0；台账/tr-glue w/crlf 盘面 CRLF 保持 blob LF BLOBFILE 直造）＝账目＝docs/evidence/e0341.md（增补 EV12 纯 LF 追加 279147→297920B）＋本台账 R225 节（BLOBFILE）＋docs/tracks/tr-glue.md（前沿行 ⓪225 前置整行替换滚动链）＋evidence/{jobs/ev33-a-voids.json,ev33-b-readers-arms.json,ev33-c-gate-readers.json,ev33-d-reader550.json,ev33-e-router-src.json,ev33-f-caller-chan.json,raw/out-20261213033704-ev33-a-voids-vqal.json,out-20261213033901-ev33-b-readers-arms-ygr1.json,out-20261213034009-ev33-c-gate-readers-6da4.json,out-20261213034037-ev33-d-reader550-y2ea.json,out-20261213034705-ev33-e-router-src-qcyh.json,out-20261213035731-ev33-f-caller-chan-lidz.json,parsers/probe_e0341ev12_residues.py,summaries/e0341ev12-residues.txt}＋.zcode/plans/menu-ev32-20261213.md（任务记录新件 LF）＝探索/补丁/追加文本/blob 留 .local/menu-ev32/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R226 起）＝EV12 新沿留 (a)–(c)（cb2 未逐 handler 体级集 {6f8609e0,6f85f790,6f85f780,6f860610,6f860500,6f860d50,6f860d70,6f860030,6f860820,6f85ff30,6f8602e0,6f85fec0}（6f8609e0 含 852c50 门站 @0x6f8609f1）/四未名臂 {850dc0 case0x50 锁段尾 wrapper,850ef0 lag 收尾通知体,8659f0 +0x10 追加原语体,86be30 上行 caller}＋853ac0 第三站容器 {0x6f85f597,0x6f875624}）＋(vii)(viii) 运行期维持（0x12/0x14 vft 槽宿主调用语境+精确业务名/EV7 (p)(q)）＝他窗在途件零触碰零卷入

## R226（2026-12-13）MENU-W21 E-0341EV12 定谳面消费对齐窗（菜单线纯消费写码窗；消费 59214660＝E-0341 增补 EV12 事实E12-①–⑥（EV11 新沿留 (a)–(f) 全闭）到 menuflow/lan 系注记与套件机械锚＝注记级零行为 零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；开工台账末节实读 R225＝任务书快照一致零撞号顺延实取 R226；开工 HEAD 89cf9daa（battle R298 订正收班尾窗，比任务书快照 f17bb2b8 新一笔 battle 面零域交集）班中 HEAD 前移两笔＝acc176f9（EVIDENCE-INDEX-W19 索引窗＝EVIDENCE/TRACKS 两件＋其任务记录）＋ad7d4e21（RENDER-EV-84a E-0223 取证窗＝e0223/render 台账/tr-render/evidence 件）两笔均与本窗触及件零交集（后者提交语明记 crates 五件+e0341.md＝MENU-EV32 消费窗域零触碰零卷入）；共享档 blob 以落位前一刻 HEAD ad7d4e21 重造；盘面在途件（ev30-c-template＋cam-finish-brief 未跟踪件；ev34 系/e0223.md M 已由 ad7d4e21 落库）零触碰零卷入＝查库先行＝产品侧全库 grep EV12 关键词（6f852c50/853cd0/853ac0/853c20/DAT_6fa66bc8/861520/861840/8654f0/164620/164670/86c6e0/973210/866f00/86be30/0xD1B71759/精确商域/节点 GUID）＝消费候选正主四处 {lan.rs GameStarting 客机臂注记块 EV11 段（EV12 段接续落注）/glue/w3gs.rs 常量族（OP_LAG_VOTE_B 载荷未决④＝E12-② 实体化消费正主＋OP_STATE_PAIR_50/51＋batch_wait_ms 精确商域＋OP_TURN_EMPTY/PENDING）/lan_net/client_session.rs flush_actions doc/套件 T14 既有钉零冲突}；其余 EV12 新地址产品侧零命中零旧读法漂移＝落注五面＝〔①lan.rs GameStarting 客机臂注记块 EV12 段收口〕〔E12-①〕严格消费长度门族四体＝144B 同模板（852c50 序言 24B/vft 写双站 @0x6f852c76/0x6f852cbc/sete bl @0x6f852cb9＝consumed==expected 勘正候选七同族四例/dtor call [0x6f952120] @0x6f852cd8＝CDataStore slot1 e0319 G7 join/reader E8@+0x55→6f8661e0→E8@+4→6f04d4f0 读u32）＋852c50 callers E8 恰 3 站 {6f85f730＝cb1 族臂新登记（门→856d30 H→C 0x46 中继骨 EV8 join）,6f8609e0,6f8617b0}＝REA ev33-f 对合＋GUID 块 DAT_6fa66bc8 16B 全零＝NULL-GUID 静态面（E11-① GUID 门读域语义闭＝看门狗门实为 node+0x90==零块比较；运行期写值归他机）＋〔E12-②〕cb2 分派器 FUN_6f860ff0 索引基 dec eax（op−1）@0x6f860ff9＋byte map 0x6f861408（0x51 项）/dword 表 0x6f861370（38 槽；消费窗直读定形＝槽值系分派器内桩址非 handler 直址〔slot0=0x6f861017〕，证据表 handler 地址＝桩内转发解析后终点）＋op 全表 37 非默认机械重解＝e0325「37 包」对合（在库 join 9/9 零漂移）＋FUN_6f861520＝cb2 op 0x1a wire-op 预分派宿主双级跳表 {byte 表 0x6f86165c＝op7→slot0/0x0C·0x48→slot1/0x50→slot2/其余→slot3；dword 表 0x6f86164c 4 项；臂三站 E8 {0x6f8615e2→862730/0x6f8615c6→8628a0＝EV11 第三 caller 站 join/0x6f8615fe→8627c0}；ret 0xc @0x6f861649}＋FUN_6f861840＝cb2 op 0x11 lag(state8) 截止延长臂（state==8 门 @0x6f86189e→锁 0x6fbf1458 EV3 slot13 join→[node+0x88]=min(45000=0xAFC8,max(old,new))＝EV7 (n) 45s join @0x6f8618da..e4→bit1 测 @0x6f8618ea→FUN_6f8654f0 {bit1 清 @0x6f8654fc/会话计数 dec @0x6f865503/归零→mov edx,7 call 6f85c620 state setter EV4 (j) join＝lag 解算收尾回 state7}）＋臂族体级 {862730/862d90 委托（state≠10 门/862340 EV8 0x07 join/journal 85dba0 E10-⑦ join/[node+0xb4]==op byte→[node+0x44] u32 写/8620e0 尾通知）/8627c0（0x100000 持图旗门 EV22 (b) join @0x6f8627ca＋state 过滤 {p4==0→{7,8},else 10}→锁内四调用）}＋〔E12-③〕pump 臂装载原语体级＝6f164620/6f164670 薄壳 19B（85 C9 75 08/6A 57/E8→0x6f120622 Ordinal_465 断言 thunk/push edx/E8→impl/ret）＋impl 6f165a10/6f165bf0（IAT [0x6f94e1a4] InterlockedCompareExchange 自旋位锁 [host+0x38] 低位 acquire/安装域写 [ecx+0x3c] @0x6f165a42/[ecx+0x40] @0x6f165c22 ret 4）＋批量泵门写读对合 [[client+0x148]+0x3c]（8B 86 48 01 00 00 @0x6f85c2d7/83 78 3C 00 @0x6f85c2dd）＝E11-⑥ 泵门域闭合（泵门读的旗即本原语装的值）＋callers {6f164620←{6f85a560,6f85c360}; 6f164670←{6f85a560,6f85c360,6f85ed10,6f85efb0,6f86f220,6f874de0}}＋〔E12-④〕6f86c6e0＝Net::NetRouter::Game 对象原位重置体全形（vft 恢复 C7 07 04 7A A6 6F @0x6f86c71f EV5 (q) join/list1 自哨兵 89 00 F7 D0 @0x6f86c744＝{0,&自,~&自} MENU-EV17 join/list2 清零 C7 87 B0 01 00 00 00 00 00 00 @0x6f86c78e＝E11-① 第三清零站 join/TExtraInstanceRecycler<Net::SyncEvent> vft [+0x1d0]=0x6fa67838/无 0x2a 广播＝Router 内务/callers {0x6f871cb0,0x6f874e70} 复钉）＋〔E12-⑤〕CDataStoreCache<1460> vft＝0x6f973210（e0319 事实⑦ G7 在库引闭＝EV31 漏检补账＋复钉三锚 {0x6f97320c=COL 0x6fa7aebc/0x6f973210=slot0 6f2522a0/0x6f973214=slot1 6f2521a0}）＋86a690 vft 写站 @0x6f86a708＋slot0 虚调用 FF 15 @0x6f86a720＋6f866f00 体级（ECX=cache/EDX=src＝GUID 块指针/6f04e1d0×3 dword 追加 WSIM-EV24 join @0x6f866f08/f12/f1c＋6f8659f0(&GUID[3],0x10) +0x10 臂）＋节点 GUID 块＝Router host 6f86f220 逐节点 17B 记录 {u8 [node+0xb4],u32×4 [node+0x90..0x9c]}（[node+0x90]＝E11-① GUID 门读域同块 join；call 86a690 恰 1 站 @0x6f86f46f）→wire 0x15 帧载荷＝{0xf7}{0x15}{u32 0}+GUID 前 3 dword+0x10 臂＝衍生命名「节点 GUID 携带帧」＋FUN_6f86be30＝wire 0x15 第二构造站新登记（callers E8 {0x6f86a765,0x6f86be5d}＝REA {6f86a690,6f86be30} 对合）＋〔E12-⑥〕批量泵 delay 精确商域闭＝0xD1B71759=3518437209=ceil(2^42/1250)（magic 误差 e=146）⇒hi32>>10 两形式等价＝floor(0.8·v)（消费窗纯数值复算全 v∈[0,0xffff] 逐值精确/首个分歧 x0=30,123,606,249 域外现 +1 偏差/v=250→floor(0.8·250)=200=0xc8 恰为下限钳值）⇒delay(v)=max(0xc8,floor(0.8·v)) 全式闭＝batch_wait_ms 既有式逐位对合维持公式零改＋消费侧直读勘误候选两件登记不裁定（「and [edx+0x80],0xfffffffd」实 ModRM=A7=edi 域/「dec [ecx+0x23c]」实 ModRM=8E=esi 域＝寄存器名形差，域/效果不变，归下一取证窗裁定）＝〔②glue/w3gs.rs 四处 doc 对齐〕OP_LAG_VOTE_B＝E12-② 接收臂体级落注＝「lag 投票」名下语义实体化（载荷={u8 op byte,u32 新截止} 853cd0 u8+u32 门读序）＋OP_STATE_PAIR_50/51＝cb2 op 全表登记补注（50→6f8616b0/51→6f862060，体级未逐＝EV12 沿留）＋OP_TURN_EMPTY/PENDING＝861520 第三 caller 站补注＋batch_wait_ms＝E12-⑥ 精确商域闭收口（公式零改）＋LAG_ACCUM_CAP_MS 同值 join 补注＝〔③client_session.rs flush_actions doc〕两收口行（泵门旗安装域＝E12-③ 写读对合＋精确商域闭＝E12-⑥，产品面零改）＝〔④countdown.rs 档头〕消费史行接 R226（本档零新增域）＝〔⑤套件〕档头四处更新（消费史/权威面接 EV12/摘要清单接 ev12 摘要 113/113/模型来源接 probe_e0341ev12_residues.py＋.local/menu-w21/）＋T15 新增＝EV12 定谳面机械锚六组约 60 钉 {(a) 门族模板＋GUID 块 12 钉/(b) cb2 面 28 钉＝分派器头 7B/cmp 0x50/byte map·dword 表九代表槽（含 default 共槽 37→0x6f861367）/wire byte 表五项/dword 表 16B/臂三站/ret 0xc/lag 臂七钉/8654f0 四钉/(c) pump 原语 8 钉＝双薄壳 19B 全形/impl 四钉/泵门对合两钉/(d) 6f86c6e0 五钉＝vft 恢复/list2 清零/list1 自哨兵/callers 复钉两站/(e) E12-⑤ 十钉＝vft 三锚/86a690 两钉/6f866f00 追加三站/callers 双站/Router host 站/(f) 纯数值＝全 v∈[0,0xffff] 双步==floor(v·1000/1250)＋delay=max(0xc8,·)＋v=250 钳值＋x0 边界两断言〔u128 纯数学积域〕}＝期望值经消费窗 PE 直读对拍探针逐组机械核（dump 双跑同哈希 7f84e36a69ae8ee591bd4a75cf0892416d87bcbdf6b4be96723af3e0f36e92ee；班中定形实录＝cb2 dword 表槽值系桩址非 handler 直址＋852c50 reader 实为 6f8661e0 wrapper＝证据文本措辞只当检索索引先例再证；脚本留 .local/menu-w21/ 不入仓）＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0（9.12s 零 warning）＋套件 menu_chatroom_countdown_e0341 15/15（T1–T14 零回归＋T15 新增；rustfmt 后复跑同绿＝班中实录＝T15 首跑两笔 assert 消息字面 {} 未转义编译红〔在档坑先例〕＋一笔 (f) 边界断言 u64 wrapping 乘积域误用红〔x0>2^32 系纯数学积域，u32×u32 mul 语义不适用→改 u128 精确积〕＋rustfmt 一处单行化真 DIFF 当场归一）＋lib 同域过滤 menuflow:: 148/148＋glue:: 222/222（R218/R222 基线同值零回归）＋rustfmt 触及五件 --check 幂等 CLEAN（原树直跑）＋行尾守恒（触及五件纯 LF 保持 i/lf w/lf CR=0）＝账目＝crates/war3/src/menuflow/runtime/lan.rs（EV12 段 +128/-0）＋crates/war3/src/glue/w3gs.rs（四处 doc 对齐 +21/-7）＋crates/war3/src/menuflow/lan_net/client_session.rs（批泵 doc +4/-1）＋crates/war3/src/menuflow/lan/countdown.rs（档头对齐行 +6/-1）＋crates/war3/tests/menu_chatroom_countdown_e0341.rs（档头四处＋T15 新增 +411/-4）＋docs/evidence/e0341.md（消费注记十一，纯 LF 追加 +8702B）＋菜单台账 R226 节（BLOBFILE）＋tr-glue 前沿行 ⓪226 前置整行替换（BLOBFILE）＋任务记录 .zcode/plans/menu-w21-20261213.md（LF）＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（ev30-c-template/cam-finish-brief 未跟踪件）零触碰零卷入＝沿留移交（R227 起）＝EV12 新沿留（低优）{cb2 未逐 handler 体级集 12 枚 {6f8609e0(op 0x01),6f85f790,6f85f780,6f860610,6f860500,6f860d50,6f860d70,6f860030,6f860820,6f85ff30,6f8602e0,6f85fec0}＋四未名臂体 {850dc0,850ef0,8659f0,86be30 上行 caller}＋853ac0 第三站容器 {0x6f85f597,0x6f875624}}＋(vii)(viii) 运行期维持（0x12/0x14 vft 槽宿主调用语境＋精确业务名/EV7 (p)(q)）＝消费侧直读勘误候选两件（寄存器名 ModRM 形差）归下一取证窗裁定＝他窗在途件零触碰零卷入
## R227（2026-12-13）MENU-EV33 E-0341EV13 EV12 新沿留（低优）续取证窗（菜单线纯取证窗；E-0341 增补 EV13＝12 handler 体级全闭＋门族 12 员扩谱＋op→载荷形表＋三未名臂＋wire 0x15 帧形勘正＋86be30 三通道负结论＋ModRM 两件裁定；5 REA job 22 调用全零 isError＋零桥探针 124/124 --write/--check 双跑同哈希 bbd2beee…；零 crates/ 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 certutil 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a＋哨兵 clean（开工 HEAD e975cd26＝MENU-W21 任务书快照一致）＋台账末节实读 R226＝零撞号顺延实取 R227＋tr-glue 前沿行现读 ⓪226＋前缀注记＝任务书建议 ev36＝盘面 ev35-{a..f} 未跟踪件已被并行窗占用（WSIM-EV26 在途域）、ev36 无占用直取零让号＋盘面在途件（ev26/ev30-c/ev32/ev35 系＋cam-finish-brief 未跟踪件）零触碰零卷入＝查库先行＝20 地址全库 grep＋raw 体级甄别＝16 体在库 raw 全 NONE 真空洞实锤＋关联体在库 join 零重证 {862570＝EV7 聊天解析/8504b0·8507a0·8509f0＝ev9 壳表·e0325 增补二/84dc00·84dce0＝ev8·ev9 壳表/859bb0＝ev30-c 移交记录处理/85b610＝EV8/866670＝e0210-b}＝REA 五 job＝ev36-a/b/c 各 5 调用（batch_decompile 12 handler {6f8609e0,6f85f790,6f85f780,6f860610,6f860500,6f860d50,6f860d70,6f860030,6f860820,6f85ff30,6f8602e0,6f85fec0} 4+4+4＋info×12）/ev36-d 6 调用（batch_decompile {6f850dc0,6f850ef0,6f8659f0}＋info×3＋callers{6f86be30}=[]＋batch_decompile {0x6f85f597,0x6f875624}→容器 {FUN_6f85f570,FUN_6f875610}）/ev36-e 1 调用（batch_decompile 八新 reader {6f852db0,6f8538b0,6f853800,6f853b70,6f853330,6f8531d0,6f853540,6f853120} 8/8 全 660 字同模板）＝〔E13-①〕勘误候选两件裁定成立＝8654f0 体 `83 a7 80…fd`＝AND [EDI+0x80]（mov edi,edx @4f8 节点域）＋`ff 8e 3c 02 00 00`＝DEC [ESI+0x23c]（mov esi,ecx @4fa 会话域）＝E12-② 寄存器名两处勘正域语义不变＝〔E13-②〕(a) 12 handler 体级全闭＋**门族 4→12 员扩谱**（masked-0x60 模板全等：SEH scope@+6＋reader rel32@+0x55 掩蔽）＋八新员内嵌 reader 全新面 6f866 带＋**op→载荷形表** {0x01:u32/0x02:{u32,u32,u8,16B}/0x04:{串,u8,16B}/0x05:u32/0x08:u8/0x09:串/0x13:u32 弃/0x19:空/0x1c:u32}＋原语三新钉 {83ded0=16B 块读→04dc60/22f880=变长串读（u16 len≤0x80）/83eb10=16B 块追加→04ea40 EV26 join}＋语义面＝op01 心跳戳臂（856d30 EV8 join→锁→GetTickCount 6f154d30 EV26 勘误二 join→**[node+0x178]=eax** 新域站 0x6f860a53）/op02 远端入座臂（门 852db0→244!=0 支→movdqu GUID 16B 店 [ebx+0x90]@85f85f→换链→85df30→c620→8504b0 kind0x10 广播@85f92e）/op03 恒 0 桩（33c0 c20c00）/op04 本地入座臂（244==0 镜像→slot40 虚调@8607b5→8507a0 kind0x19 名串广播@8607c8 非释放）/op05 退出通知臂（switch u32 {7,9,10,0x1b} 白名单→slot40 @8605b7→851500）/op07·op0f 四参 push0 转发 thunk（→862730 E12-② join/→862570 EV7 聊天解析 join）/op08 就绪投票臂（state==6→[node2+0x80]|=1 站组 e12/2b/30→8509f0=**kind 0x18 wrapper 新钉**（6a18→84cfc0）→859e60 全员检查 e0325 join）/op09 文本载荷臂（132B 缓冲→state<6→8507a0 kind0x19 广播）/op13 弃载荷常量写臂（[+0x44]=0xe @85ff55）/op19 空载荷臂（空 reader→锁内 859bb0 EV10-⑩ join）/op1c [+0x44]=u32（@85ff15）＝+0x44 域三写路同域对合＝〔E13-③〕(b) 三未名臂全闭＝850dc0=kind0x2f shell 转发体/850ef0=kind0x25 同形/**8659f0 字节裁决推翻 E12-⑤「push 0x10=16B GUID 臂」＝count=byte[src+0x10]（0fb64304 @859fb）＋caller 0x10 系死栈参（ret4 @85a30）＋循环 stride 0x11（83c611 @85a1f）×{len byte+16B body（866670→04dfa0/83eb10→04ea40）}＝wire 0x15 帧载荷勘正＝{0xf7}{0x15}{u32 0}+3 dword+{count}+count×17B 变长记录列表＝衍生命名精化「节点携带记录帧」**/86be30 体全形（68 形 push 0xf7@be36＋6a 形 push 0x15@be44＋04e050@be54＋866f00@be5d join＋**u16 [frame+0x10] 回填+=栈参**（668b43@be62/6603450c@be68/04ecb0@be71）＋ret8@be7a）＋**86be30 上行 caller 三通道真负结论**（REA callers=[]＋E8/E9/imm32 census 全空＝E-0303 vtable 派发先例同族）＝〔E13-④〕853ac0 两站容器闭合＝0x6f85f597→**FUN_6f85f570** cb1 族门臂新登记（门→锁@f5bb→链 node+0xc→两支 {A:+0x3c==u32∧bit2（f6435c02@f5eb）→+0x25c 链→862340 EV8 join@f616/85b610 EV8 join@f62f；B:+0x3c==0∧[[node+0x148]+0x3c]==u32（39483c@f644＝**泵门旗域 E12-③ 同域第三面**）→862d90 E12-② join@f656}）/0x6f875624→**FUN_6f875610** Router 域 ECX 方法体新登记（门→自节点 byte 比对→+0xd4 索引表 walk→**[node+0x80]|=0x80000**（81898000000000000800@8756a5）→byte 表摘除 Ordinal_403 Storm!#403＋三域清零＝「lag/选人 byte 表摘除臂」）＝验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 无 cargo 门〕）＝probe_e0341ev13_residues.py 124/124 PASS（班中实录＝首跑 27 红全自身钉值形误＝rb 读长不配三处/扫描窗过短七处/头字节 9B 误 8B/push 0x15 写 68 形实 6a/movdqu SSE 店漏滤/call 普查跨函数尾出血补 stop-at-ret/S8 generator 误用循环残留变量 g 恒 0x6f853120/伪码模板 mask 未含函数自身名＝「自检红先核自己钉值」三度）＋摘要 bbd2beeeec138745 开头双跑逐字节同＋行尾守恒（e0341.md 纯 LF +14828B CR=0；台账/tr-glue BLOBFILE 直造 blob LF CR=0 盘面 CRLF 检出形保持）＝账目＝docs/evidence/e0341.md（增补 EV13 纯 LF 追加 306622→321450B）＋本台账 R227 节（BLOBFILE）＋docs/tracks/tr-glue.md（前沿行 ⓪227 整行替换滚动链 BLOBFILE）＋evidence/{jobs/ev36-a-h1.json,ev36-b-h2.json,ev36-c-h3.json,ev36-d-arms.json,ev36-e-readers.json,raw/out-20261213052304-ev36-a-h1-pscy.json,out-20261213052308-ev36-b-h2-fngx.json,out-20261213052309-ev36-c-h3-moui.json,out-20261213052312-ev36-d-arms-v6p7.json,out-20261213052641-ev36-e-readers-dfm5.json,parsers/probe_e0341ev13_residues.py,summaries/e0341ev13-residues.txt}＋.zcode/plans/menu-ev33-20261213.md（任务记录新件 LF）＝探针/构造脚本与钉值文本留 .local/menu-ev33/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R228 起）＝cb2 op 全表余 12 枚 raw 未逐（低优）{6f8601c0(0x14),6f85fd70(0x3e),6f85fc50(0x3f),6f85fb50(0x40),6f85e700(0x43),6f85ea30(0x44),6f85eaf0(0x45),6f860840(0x47),6f8616b0(0x50),6f862060(0x51),6f861800(0x0c)/6f861820(0x48) thunk 对 join}＋新残沿（低优）{862570 聊天解析自身体级/8504b0·8507a0 载荷装配全形/0x80000 位与 0x2a·0x27·0x28·0x18 kind 广播族 wire 语义}＋(vii)(viii) 运行期维持归他机＝他窗在途件零触碰零卷入

## R228（2026-12-13）MENU-W22 E-0341EV13 定谳面消费窗（菜单线纯消费写码窗；消费 9f1f7095＝E-0341 增补 EV13 事实E13-①–④（EV12 新沿留（低优）全闭＋勘误候选两件裁定成立＋wire 0x15 帧形勘正）到 menuflow/lan 系注记与套件机械锚＝注记级零行为 零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 python 哈希实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；开工台账末节实读 R227＝任务书快照一致零撞号顺延实取 R228；开工 HEAD 0b7fd55a（RENDER-EV-85 取证窗，比任务书快照 9f1f7095 新一笔 render 面零域交集）班中 HEAD 再前移一笔＝ba660761（WSIM-EV26 对局线取证窗＝e0340/e0250/tr-battle/battle 台账）两笔均与本窗触及件零交集；共享档 blob 以落位前一刻 HEAD ba660761 重造；盘面在途件（world_runtime 五件 M＝对局线窗在途；ev30-c/ev32/ev35 系/cam 系未跟踪件）零触碰零卷入＝查库先行＝产品侧全库 grep EV13 关键词（6f8609e0/85f790/85f780/860610/860500/860d50/860d70/860030/860820/85ff30/8602e0/85fec0/850dc0/850ef0/8659f0/86be30/85f570/875610/0x80000/0x178/kind 0x18）＝消费候选正主四处 {runtime/lan.rs GameStarting 客机臂注记块 EV12 段（EV13 段接续落注；EV12 新沿留裸地址清单行由本段收口）/glue/w3gs.rs 常量族 op 0x01·04·05·08·09·0f·1c＝E13-② 接收臂体级消费正主（op 0x02/03/13/19 无产品常量＝注记归 lan.rs EV13 段）/lan_net/client_session.rs flush_actions doc 泵门旗域＝E13-④ +0x3c 同域第三面消费正主/套件 T15 既有钉零冲突}；其余 EV13 新地址产品侧零命中零旧读法漂移＝落注五面＝〔①lan.rs GameStarting 客机臂注记块 EV13 段收口 +124/-0〕〔E13-①〕勘误候选两件裁定成立＝FUN_6f8654f0 lag 收尾体寄存器名定谳（AND dword [EDI+0x80],0xfffffffd @0x6f8654fc＝83 a7 80 00 00 00 fd＋前导 mov edi,edx @0x6f8654f8＝EDX 节点域直通；DEC dword [ESI+0x23c] @0x6f865503＝ff 8e 3c 02 00 00＋前导 mov esi,ecx @0x6f8654fa＝ECX 会话域直通）＝E12-② 文本寄存器名两处勘正域语义不变＋〔E13-②〕(a) cb2 12 handler 体级全闭＋严格消费长度门族 4→12 员扩谱（八新员 {852db0(op 0x02),8538b0(04),853800(05),853b70(08),853330(09),8531d0(13),853540(19),853120(1c)}＝masked-0x60 模板逐字节全等〔SEH scope VA@+6＋reader E8 rel32@+0x56（E8 码@+0x55）两窗掩蔽〕＋内嵌 reader 6f866 带 {866220/866450/866440/866500/866370/866350/8663a0/866340}）＋op→载荷形表 {01:u32/02:{u32,u32,u8 slot,16B 块}=25B/04:{变长串,u8 slot,16B 块}/05:u32/08:u8 pid/09:变长串/13:u32 弃/19:空 reader/1c:u32}＋原语三新钉 {6f83ded0=16B 块读→6f04dc60/6f22f880=变长串读（6f04d420 u16 len→0x80 钳→6f04dc60＋len word 写 [edi]）/6f83eb10=16B 块追加→6f04ea40＝EV26 三载荷体原语 join}＋语义面 12 op 逐条 {op01 心跳戳刷新臂（门 852c50 站 0x6f8609f1→856d30 EV8 join→锁 0x6fbf1458→6f154d30 GetTickCount thunk 站 0x6f860a4e→[node+0x178]=eax 站 89 86 78 01 00 00 @0x6f860a53＝+0x178 心跳戳域新钉）/op02 远端入座装载臂（门谱 state<3∧[node+0x244]!=0 远端支∧slot≤cap→写带 {+0x140 站 0x6f85f851/GUID movdqu F3 0F 7F 站 0x6f85f85f/slot byte 88 83 站 0x6f85f880}→索引表换链→85df30(2,0,0)→c620 EV4 (j) join→8504b0 kind 0x10 广播站 0x6f85f92e）/op03 恒 0 桩 33 c0 c2 0c 00 @0x6f85f780（op 0x1b 桩族 join）/op04 本地入座装载臂（+0x244==0 镜像支→同族写带 movdqu 站 0x6f8606ed→slot40 虚调用站 0x6f8607b5→8507a0 kind 0x19 名串广播非释放定谳站 0x6f8607c8）/op05 退出通知臂（switch(u32) {7,9,10,0x1b} 白名单 default→7→slot40 站 0x6f8605b7；与产品 REJECT_JOIN_* {0x09,0x0A,0x1B} 三值同域 join 7 无产品常量＝并存登记不裁定）/op07·op0f 四参 push 0 转发 thunk（尾 E8 0x6f860d5e→862730 E12-② join/0x6f86082e→862570 EV7 join）/op08 就绪投票臂（state==6∧lag 列表→[node2+0x80]|=1 站组 {0x6f860e12/2b/30}→8509f0 kind 0x18 wrapper 新钉（6a 18→84cfc0 ret 4）→859e60 全员检查 e0325 增补二 join）/op09 文本载荷臂→8507a0 kind 0x19 消费即转发/op13 弃载荷 [+0x44]=0xe 站 0x6f85ff55/op19 空载荷→锁内 859bb0 EV10-⑩ join/op1c [+0x44]=u32 站 89 47 44 @0x6f85ff15＝+0x44 三写路同域对合 {862d90/0x13/0x1c}}＋〔E13-③〕(b) 三未名臂体级全闭＝6f850dc0（6a 2f→84dc00 kind 0x2f ret 8）op 0x50 锁段尾广播/6f850ef0（6a 25→84dce0 kind 0x25 ret 4）lag 收尾通知广播＝8654f0 尾站语义实体化/6f8659f0 字节裁决推翻 E12-⑤「push 0x10＝16B GUID 臂」读法＝count=byte [ebx+4]（movzx @0x6f8659fb）＋caller 0x10 死栈参（ret 4 @0x6f865a30）＋stride 0x11×{push byte [rec]→16B body（83eb10→04ea40）}＝wire 0x15 帧载荷勘正＝{0xf7}{0x15}{u32 0}+3 dword+{count byte}+count×17B {u8 len,16B body} 变长记录列表＝衍生命名精化「节点携带记录帧」（产品侧 wire 0x15 无承载注记零行为面）＋86be30 体全形（头 55 8b ec 53 56 57 68 f7/push 0xf7 68 形 @0x6f86be36→6f04dfa0/6a 15 @0x6f86be44→6f04dfa0/6a 00→04e050 站 0x6f86be54/866f00 站 0x6f86be5d/u16 [frame+0x10] 回填+=栈参 {66 8b 43 10/66 03 45 0c/04ecb0 站 0x6f86be71}/ret 8 @0x6f86be7a）＋86be30 上行 caller 三通道真负结论（REA callers=[]＋E8/E9/imm32 census=[]＝E-0303 先例同族运行期归他机）＋〔E13-④〕853ac0 第三站容器两件闭合＝0x6f85f597→FUN_6f85f570 cb1 族 u8+u32 门臂（锁 157840(1) 站 0x6f85f5bb→两支 {A:+0x3c==门 u32∧test byte [param+0x5c],2→[node+0x25c] 链→862340/85b610 EV8 join；B:+0x3c==0∧[[node+0x148]+0x3c]==门 u32（39 48 3c @0x6f85f644＝+0x3c 泵门旗域 E12-③ 写读对合同域第三面）→862d90 E12-② join}）/0x6f875624→FUN_6f875610 Router 域 ECX 方法（[node+0x80]|=0x80000 十字节站 0x6f8756a5/byte 表摘除 Ordinal_403＝衍生命名「lag/选人 byte 表摘除臂（Router 侧）」0x80000 位与 EV22 0x100000/8654f0 bit1 同域异位）＝EV13 新残沿（低优）接转下一取证窗＝〔②glue/w3gs.rs 七常量 doc 对齐 +37/-2〕OP_PING_FROM_HOST＝心跳戳刷新臂接收臂体级＋OP_SLOTINFOJOIN＝本地入座装载臂（0x02 镜像支对照）＋OP_REJECTJOIN＝退出通知臂（白名单 join 并存登记）＋OP_PLAYERLOADED＝就绪投票臂体级＋OP_SLOTINFO＝文本载荷臂衍生命名（E-0325 wire 名并存登记张力不裁定）＋OP_CHAT_FROM_HOST＝聊天解析转发 thunk＋OP_INGAME_REASON＝+0x44 u32 载荷写臂＝〔③client_session.rs flush_actions doc 泵门旗域第三面行 +4/-1〕E13-④ B 支 [[node+0x148]+0x3c]==门 u32＝E12-③ 写读对合同域第三面＝〔④countdown.rs 档头接 R228 +6/-1〕本档零新增域＝〔⑤套件〕档头四处更新（消费史/权威面接 EV13/摘要清单接 e0341ev13-residues 124/124/模型来源接 .local/menu-w22/）＋T16 新增＝EV13 定谳面机械锚五组 82 断言 {(a) E13-① 勘误裁定 4 钉＝前导两 mov＋AND 七字节＋DEC 六字节/(b) 门族 12 员＝masked-0x60 模板逐字节全等（掩蔽模板头 16B 钉）＋12 员 reader E8@+0x55 目标全钉＋原语三新钉 6 钉/(c) op 语义面 35 钉＝op01 四钉/op02 五钉（movdqu F3 0F 7F VEX 形/slot byte 88 83 形）/op03 桩/op04 五钉（slot40 ff 92 disp32 形）/op05 两钉/op07 头形＋thunk/op0f thunk/op08 七钉（bit 三站＋wrapper 三钉）/op09 两钉/op13 两钉/op19 两钉/op1c 两钉/(d) E13-③ 25 钉＝850dc0/850ef0 各四钉（ret 8·ret 4 两形）＋8659f0 五钉＋866670 三钉＋86be30 九钉/(e) E13-④ 8 钉＝85f570 六钉＋875610 两钉}＝期望值经消费窗 PE 直读对拍探针逐组机械核（check 双跑同哈希 d09972f91ca025a82ddfc6309d3452738d149652a566fcb69fc948bbfc65d8b0；班中定形实录＝movdqu 系 F3 0F 7F VEX 形非 66 形/slot byte 写系 88 83 形非 c6 形/slot40 虚调用系 ff 92 a0 00 00 00 disp32 形非 ff 52 disp8 形/850dc0·850ef0 两未名臂清理形不同 ret 8·ret 4/86be30 push 0→04e050 站＝0x6f86be54；脚本留 .local/menu-w22/ 不入仓）＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0（9.02s 零 warning）＋套件 menu_chatroom_countdown_e0341 16/16（T1–T15 零回归＋T16 新增）＋lib 同域过滤 menuflow:: 148/148＋glue:: 222/222（R218/R222/R226 基线同值零回归）＋rustfmt 触及五件 --check 幂等 CLEAN（原树直跑；一处超长元组行真 DIFF 当场归一）＋行尾守恒（触及五件纯 LF 保持 i/lf w/lf CR=0）＝账目＝crates/war3/src/menuflow/runtime/lan.rs（EV13 段 +124/-0）＋crates/war3/src/glue/w3gs.rs（七常量 doc 对齐 +37/-2）＋crates/war3/src/menuflow/lan_net/client_session.rs（泵门旗域第三面行 +4/-1）＋crates/war3/src/menuflow/lan/countdown.rs（档头对齐行 +6/-1）＋crates/war3/tests/menu_chatroom_countdown_e0341.rs（档头四处＋T16 新增 +503/-3）＋docs/evidence/e0341.md（消费注记十二，纯 LF 追加）＋菜单台账 R228 节（BLOBFILE HEAD blob 构造＋守卫断言）＋tr-glue 前沿行 ⓪228 整行替换滚动链（BLOBFILE＋行级守卫）＋任务记录 .zcode/plans/menu-w22-20261213.md（LF）＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（world_runtime 五件 M/e0340·e0250 M/ev30-c·ev32·ev35 系·cam 系未跟踪件）零触碰零卷入＝沿留移交（R229 起）＝EV13 新残沿（低优）＝cb2 op 全表 37 中余 12 枚 raw 未逐 {6f8601c0(0x14),6f85fd70(0x3e),6f85fc50(0x3f),6f85fb50(0x40),6f85e700(0x43),6f85ea30(0x44),6f85eaf0(0x45),6f860840(0x47),6f8616b0(0x50),6f862060(0x51),6f861800(0x0c)/6f861820(0x48) thunk 对 join}＋新残沿 {862570 聊天解析自身体级/8504b0·8507a0 载荷装配全形/0x80000 位与 0x2a·0x27·0x28·0x18 kind 广播族 wire 语义}＋(vii)(viii) 运行期维持（0x12/0x14 vft 槽宿主调用语境＋精确业务名/EV7 (p)(q)）＝消费侧登记面（不裁定归取证窗可选）＝op 0x09 SLOTINFO wire 名与文本载荷臂衍生命名张力/op 0x05 白名单 {7} 无产品常量＝他窗在途件零触碰零卷入

## R229（2026-12-13）MENU-EV34 E-0341EV13 新残沿（低优）续取证窗（菜单线纯取证窗；REA ev38-a..e 五 job 19 调用全零 isError＋零桥探针 probe_e0341ev14_residues.py 96/96 PASS --write/--check 双跑逐字节同哈希 bf5cddb3e60c2e2b 开头 64 位；零 crates/ 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 无 cargo 门〕）——开工对账＝动前 certutil 哈希实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；开工台账末节实读 R228＝任务书预判一致零撞号顺延实取 R229；开工 HEAD 1ab513fd 班中两度前移＝4ea3c1f9（RENDER-EV-86 render 面）＋5ac8fdcb（CAM-OVLGATE2-W battle 面）均与本窗触及件零交集；前缀注记＝任务书建议 ev37 之后空闲前缀＝盘面现查 ev37-{a..f} 未跟踪件已被 RENDER-EV-86 占用、ev38 无占用直取零让号＝查库先行＝15 地址全库 grep＋raw 体级甄别＝12 handler 体级 raw 全 NONE 真空洞实锤（表行/ev4-sidemap/ev12-residues/e0325 L142–145·L167·L169·L191 语义侧写仅有）＋862570/8507a0 体级 raw 无＝空洞＋**8504b0/850a10/850a30 三体 ev25-d raw 已在库＝在库 join 消费零重证**＋壳四件仅 ev29-b callers 普查命中＝四空洞＋关联 join 零重证 {E10-③ esi 源/E10-⑥ 0x27 双路＋8628a0 兼抛 0x2a/E10-⑦ kind callers 全谱/L646 壳表/EV6 ㉟ 845120 [rec+0x50]/EV31 dc30 宿主 0x6fbf1438/EV12-① dtor [0x6f952120]/E13-② +0x44 三写路/E13-③ 04dfa0·04e1d0/E10 kind dword 11 站}＝落注四面＝〔E14-①〕(A 闭) cb2 op 全表 37 体级覆盖完备＝余 12 handler 体级全闭 {op 0x14＝lag 换链 +0x44 {1→7} 写臂（reader 853490@0x6f8601d3/锁 0x6fbf1458 站 0x6f860203/持图旗 test 站 0x6f86024f/cmp [edi+0x44],1 站 0x6f860295/mov [edi+0x44],7 站 0x6f86029b＝E13-② 三写路扩谱第四写路/尾链 862510@0x6f8602ae＋8560f0@0x6f8602c1 未逐沿留；e0325 L167 wire [u8] join）/op 0x3e＝STARTUPLOAD ack 臂（L142 对合＋[rec+0x248]=帧 u32 站 0x6f85fe7c＝下载记录第四域新钉＋slot byte 站 0x6f85fe73＋首波 8 站 0x6f85fe82＋85bdb0 站 0x6f85fe95/240=2 站 0x6f85fe66 E10 join 复钉）/op 0x3f＝STARTDOWNLOAD ack 臂（L143 对合＋[rec+0x240]=4 站 0x6f85fd43 E10 join 复钉＋完成门 [0x214]≤[0x23c]→fallback；E8 谱 7 调用）/op 0x40＝DistFileProgress kind 0x2c 转发臂（850320 站 0x6f85fbff E10-⑦ join＋SEH TD 名新钉 .?AUDISTFILEPROGRESS@Net@@ @0x6fb8a958＋typed-free 1205ce 站 0x6f85fc26）/op 0x43＝收片臂体级 L144 精化（len 门 0x5a2 站 0x6f85e734 字节落位/完成支 [rec+0x240]=1 站 0x6f85e92c→crc 门 [0x21c]→84f7a0 落盘→850280→**码≠1 才 [rec+0x240]=5 站 0x6f85e9b6＝L144「置 5」措辞精化＝persist 结果门控**/ACK 854170 {u32 offset,u8 src,u8 dst,u32 [rec+8]}；E8 谱 10 调用＝E10-③ esi 源 join 对合）/op 0x44＝ACK 续发臂（85bdb0 站 0x6f85eaca 单次续发；锁级 1 形站 0x6f85ead3；ret 0xc）/op 0x45＝NOT OK 回退臂（L145 对合＋[rec+0x248]=0 清零站 0x6f85eb9a 新钉；ret 0xc）/op 0x47＝OfficialPlayer 名单装载臂（持图旗必置门站 0x6f86086b＋count==[node+0x12c] 等值门站 0x6f86090a＋stride 0x12 站 0x6f860922/0x6f860933＋名长≤0x10 站 0x6f86099f＋玩家名域 {+0xce 长度站 0x6f8609a4/+0xcf 缓冲 memcpy 站 0x6f8609b8} 新钉＋kind 0x2e 尾站 8508a0 thiscall [node+0x58] 站 0x6f8609d6＋TD 名新钉 .?AUOFFICIALPLAYER@Net@@ @0x6fb8a97c＋typed-free 站 0x6f860981；e0325 未决⑤ 0x47 部分闭）/op 0x50＝8627c0 直转壳 23B 全形（push 0＋三参直转站 0x6f8616be＋ret 0xc＝E12-② 臂族 join 实体化＝W21「体级未逐」正主闭合）/op 0x51＝持图旗门转发臂（必置门站 0x6f862067＋**锁级 0 变体** push ebx 站 0x6f862088＋8857f0 thiscall(node+0x10) 站 0x6f8620b1/0x6f8620b7＋[node+0x14] 门站 0x6f8620bc；8857f0 体级未逐沿留；e0325 未决⑤ 0x51 部分闭）/op 0x0c·0x48＝8628a0 双形 thunk 对（各 25B 全形＝push 0x0c/0x48＋push 0＋三参直转站 0x6f861810/0x6f861830＋ret 0xc＝E12-② join 实体化＝8628a0 一体三 kind {0x0c,0x2a,0x48}}＋〔E14-②〕(B 闭) 新残沿三件 {FUN_6f862570 聊天解析体级全闭＝reader 865b10 站 0x6f8625e5＋len≤0x100 门站 0x6f862642＋param_4 限频支（interval=max(1000,len×1000÷32)＝imul 0x3e8 站 0x6f86250→shr 5 站 0x6f86266b→cmov→845120 thiscall [ebx+0x50] 站 0x6f862668/0x6f862673＝EV6 ㉟ 限频槽 join）＋85dc30 查找（mov ecx,0x6fbf1438 站 0x6f862694＝EV31 宿主 join）＋dst-slot 匹配站 0x6f8626b3＋自/宿门站 0x6f8626cb/0x6f8626d3＋850830 kind 0x20 聊天事件站 thiscall [node+0x58] 站 0x6f8626d7/0x6f8626e4＝L781 join 实体化＋dtor [0x6f952120] 站 0x6f86263c＝EV12-① join/FUN_6f8507a0 kind 0x19 装载全形＝{u16 len≤0x80, bytes[len]} 本帧构建（门站 0x6f8507ca＋memcpy 站 0x6f8507e2）→push 0x19 站 0x6f8507f3→84ca80 站 0x6f8507f5＝E9 壳表 join＋ret 4（130B 串面＝EV13 op04 join 对合）/FUN_6f8504b0 装载全形精化＝ev25-d raw join（0x10 支装配 {u32,u8 slot,4 dword,u8 count<9 钳＋bytes,0x2e dword,u32}→84c1c0 站 0x6f850533/0x6f850535）＋**体级 E8 勘正＝ev25-d 伪码部分截断＝体续含 kind 0x14 支（站 0x6f850590/0x6f850594）＋kind 0x15 支（站 0x6f850633/0x6f850635）＝三壳三支同宿 {0x10,0x14,0x15}（两支装配段未逐沿留）}＋〔E14-③〕(B 闭·wire) kind {0x18,0x27,0x28,0x2a} 广播族 wire 语义全闭＝wrapper 两形（8509f0 单参 byte 存本帧再传址 `[ebp+8]→[ebp+0xb]`＝载荷指针实参非空；850a70·850a10·850a30 双栈参 {kind,&[ebp−1] 1B 占位}）＋四壳同模板（前 0x80B 差分唯二＝SEH scope {0x6f93ceb8/cee8/cf48/cf78}＋writer E8；模板＝mov esi,ecx thiscall 直通＋84f9f0 借出站＋DataStore vft 0x6f95211c 写站 0x6f84cffe＋空载荷审计分支 [0x6f952128]＋审计名串 EngineNet#Recycled#Event#Data @0x6fa6770c 四壳 push 全谱 {0x6f84d02b/0x6f84d10b/0x6f84d2cb/0x6f84d3ab}＋writer(edx=载荷,ecx=&DS)＋分派 850ab0 thiscall(esi) 四站全谱 {0x6f84d05c/13c/2fc/3dc}＝e0325 L444 join）＋writer 四钉＝wire 载荷定谳 {0x18→83f0d0＝movzx [edx]→04dfa0 push-byte 追加＝**wire [u8 pid]**/0x28→83f100·0x27→83f120·0x2a→83f130＝`8b c1 c3` 3B no-op 桩＝**wire 空载荷**（占位死参）；writer 族第四件 83f0e0＝{u8,u32} 变体宿主按需沿留}＋〔E14-④〕(B 闭) 0x80000 位域封闭＝imm32 0x00080000 全 .text 指令形精查（op∈{81,f7} mod=10 disp32=0x80）恰 2 站 {写 or [ecx+0x80] @0x6f8756a5＝E13-④ join/读 test [edi+0x80] @0x6f8743be＝宿主 FUN_6f8742b0（cc-run 回溯 prologue 实锚）＝E10-① Router case2 退场清理同体}＝读写两站同 Router 域封闭＝查证（定向）＝探针 96/96 PASS（班中首跑 19 红全自身钉值读长/比长错配 16 处＋thunk 23B 误形两处＝「自检红先核自己钉值」先例四度修正后全绿）＋双跑同哈希 bf5cddb3…6db886＋行尾守恒（e0341.md 纯 LF 追加 +17399B CR=0；台账/tr-glue BLOBFILE 直造 blob LF＋盘面 CRLF 检出形保持；新件纯 LF）＝账目＝docs/evidence/e0341.md（增补 EV14＝事实E14-①–④＋未决项更新，纯 LF 追加）＋.zcode/plans/menu-parity-ledger.md（R229 节 BLOBFILE HEAD blob 构造＋守卫断言：R228 唯一/R229 唯一/R228 前缀 intact）＋docs/tracks/tr-glue.md（前沿行 ⓪229 整行替换滚动链 BLOBFILE＋守卫：11 行数不变/第 10 行外逐字节不变）＋evidence/{jobs/ev38-a-cb2-h4.json…ev38-e-kindshells.json 五件,raw/out-20261213063146…-cvx4.json 五件,parsers/probe_e0341ev14_residues.py,summaries/e0341ev14-residues.txt}＋.zcode/plans/menu-ev34-20261213.md（任务记录新件 LF）＝探针诊断/构造脚本留 .local/menu-ev34/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（e0250/e0340 M＝WSIM 域；render/battle 前沿行＝两并行窗已落库域）零触碰零卷入＝沿留移交（R230 起）＝EV14 新沿留 {FUN_6f862510/6f8560f0（op 0x14 尾链两 callee）/FUN_6f8857f0（op 0x51 转发体）/FUN_6f8504b0 kind 0x14·0x15 两支载荷装配段/FUN_6f83f0e0 邻座 writer 变体宿主壳/FUN_6f850830·8508a0 分派体内层（thiscall [node+0x58] 对象类归属）}＋e0325 未决⑤ 0x50/0x51 收包对＝0x50 实体化（8627c0 臂族）/0x51 半闭（转发目标体未逐）＝余量移交＋(vii)(viii) 运行期维持归他机＝消费侧登记面两件维持不裁定（op 0x09 SLOTINFO wire 名张力/op 0x05 白名单 {7} 无产品常量）
## R230（2026-12-13）MENU-W23 E-0341EV14 定谳面消费窗（菜单线纯消费写码窗；消费 5b88ade3＝E-0341 增补 EV14 事实E14-①–④（EV13 新残沿（低优）全闭＝cb2 op 全表 37 体级覆盖完备 12 handler 收口＋862570/8507a0/8504b0 装配全形＋kind {0x18,0x27,0x28,0x2a} 广播族 wire 语义＋0x80000 位域封闭）到 menuflow/lan 系注记与套件机械锚＝注记级零行为 零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台——开工对账：动前 python 哈希实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean；开工 HEAD 8669d3a6（WSIM-EV27 R303 取证窗，比任务书快照 5b88ade3 新一笔＝battle 面与本窗触及件零交集）；开工台账末节实读 R229＝任务书预判一致零撞号顺延实取 R230；开工 git status＝菜单台账/tr-glue/e0250/e0340 M 已收班回 HEAD 干净态＝工作树 menuflow 系 HEAD 干净态核（任务书第 3 点命中）；他窗在途未跟踪件 {cam-finish-brief-20261212.md, ev30-c-template.json 系}＝CAM/取证域零触碰零卷入）——查库先行＝产品侧全库 grep EV14 关键词（12 handler 地址＋新残沿/关联体 32 地址＋TD 名 DISTFILEPROGRESS/OFFICIALPLAYER）＝消费候选正主三处 {runtime/lan.rs GameStarting 客机臂注记块 EV13 段「接转下一取证窗」清单行（本窗 EV14 段收口）/glue/w3gs.rs 常量族 op 0x04/08/0c/0f/14/3e/3f/40/43/44/45/48/50/51 十四常量＋MAP_CHUNK_MAX/MAP_FIRST_WAVE_CHUNKS（op 0x05/0x09 消费侧登记面维持不裁定零改）/套件 T16 既有钉零冲突}＋OP_STATE_PAIR_50/51「体级未逐＝EV12 沿留」与 OP_DOWNLOAD_PROGRESS「未决②」两旧读法行内更新＝E14-① 定谳形。落注五面＝①lan.rs EV14 段接续收口 +104/-16（E14-①–④ 全形精要＋EV13 清单收口＋EV14 新沿留接转 {862510/8560f0/8857f0/8504b0 0x14·0x15 装配段/83f0e0 变体宿主壳/850830·8508a0 对象类归属}＋e0325 未决⑤ 0x50 实体化/0x51 半闭余量移交＋登记面两件维持）＝②w3gs.rs 16 处 doc 对齐 +100/-18（0x04 8507a0 装载全形＋8504b0 三壳三支勘正/0x08 wrapper 体形精化＋wire [u8 pid]/0x0c·0x48 thunk 25B 全形＋一体三 kind/0x0f 862570 体级全闭（len≤0x100＋限频 max(1000,len×1000÷32)→845120→85dc30→850830 kind 0x20）/0x14 lag 换链 +0x44 {1→7} 写臂第四写路/0x3e STARTUPLOAD ack 臂（[rec+0x248]=帧 u32 新钉＋首波 8 复钉）/0x3f STARTDOWNLOAD ack 臂（=4＋完成门）/0x40 未决②→类型身份闭合＝DistFileProgress TD 名（wire 块字段未逐维持）/0x43 收片臂 L144 精化（len 门 0x5a2 站＋码≠1 才=5 persist 门控）/0x44 ACK 续发（85bdb0 单次）/0x45 NOT OK 回退（[rec+0x248]=0 新钉）/0x50→8627c0 直转壳 23B 实体化/0x51→持图旗门转发臂半闭/MAP_CHUNK_MAX 收门站/MAP_FIRST_WAVE 8 站）＝③countdown.rs 档头接 R230 +7/-1（零新增域）＝④client_session.rs 零新增域（E14-④ 0x80000 位域系 Router 域非泵门旗域，落注归 lan.rs）＝⑤套件档头四处（消费史/权威面 EV14/摘要 e0341ev14-residues 96/96 同哈希 bf5cddb3…be886/模型来源 probe_e0341ev14_residues.py）＋T17 新增＝EV14 定谳面机械锚五组 84 断言（(a) op 0x14 写臂 5 探/(b) 下载链五 handler＋TD 名串直读 29 探/(c) 直转壳 23B 全形＋op 0x51 六钉＋thunk 对 25B 全形 8628a0 双站/(d) E14-② 三件 27 探（862570 十四＋8507a0 五＋8504b0 五）/(e) wrapper 两形＋writer 四钉＋审计串＋0x80000 读站）＝期望值经消费窗 PE 直读对拍探针逐组机械核 84/84 PASS 双跑同 digest ece3541596033ed5…991b262c；班中定形实录＝[rec+0x248] 写系 89 83 ebx 域/[rec+0x240]=1·5 两站 c7 形 ModRM=86 esi 域/三壳体形＝序言+push kind+push 0+三栈参 push+E8+5d+ret 0xc（E8 码站＝档文站）/op 0x51 xor ebx,ebx 系 33 db 站 0x6f862081/862570 cmp 族 38 81·3b 9a·3b d9 方向形/8507a0 门 movzx 站 0x6f8507c7＋cmp 站 0x6f8507ca（档文站指 cmp）/op 0x47 add eax,0xcf 系 05 imm32 形＋mov ecx,[esi+0x58] 站 0x6f8609cf（call 站 0x6f8609d6 前导）＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0（8.42s 零 warning）＋套件 menu_chatroom_countdown_e0341 17/17（T1–T16 零回归＋T17 新增；班中编译红＝消息串字面 {{}} 转义四处〔win-assert 先例复现〕＋TD 名 OFFICIALPLAYER 读长 25B）＋lib menuflow:: 148/148＋glue:: 222/222（R218/R226/R228 基线同值零回归）＋rustfmt 触及四件 --check 幂等 CLEAN（原树直跑）＋行尾守恒（触及四件纯 LF 保持 i/lf w/lf CR=0；e0341.md 消费注记十三纯 LF 追加 +8382B CR=0 前缀 intact；台账/tr-glue BLOBFILE blob LF＋守卫断言 R229 唯一/R230 唯一/前缀 intact/tr-glue 行数 11 不变第 10 行外逐字节不变）＝账目＝crates/war3/src/menuflow/runtime/lan.rs＋crates/war3/src/glue/w3gs.rs＋crates/war3/src/menuflow/lan/countdown.rs＋crates/war3/tests/menu_chatroom_countdown_e0341.rs＋docs/evidence/e0341.md（消费注记十三）＋本台账 R230 节（BLOBFILE HEAD blob 构造）＋docs/tracks/tr-glue.md（前沿行 ⓪230 整行替换滚动链 BLOBFILE＋行级守卫）＋.zcode/plans/menu-w23-20261213.md（任务记录新件 LF）＝探针/追加文本/构造脚本留 .local/menu-w23/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝班中 HEAD 前移一笔（8669d3a6 开工即见＝本窗落位以当时 HEAD 重造共享档 blob）＝沿留移交（R231 起）＝EV14 新沿留 {FUN_6f862510/6f8560f0（op 0x14 尾链两 callee）/FUN_6f8857f0（op 0x51 转发体）/FUN_6f8504b0 kind 0x14·0x15 两支载荷装配段/FUN_6f83f0e0 邻座 writer 变体宿主壳/FUN_6f850830·8508a0 分派体内层（thiscall [node+0x58] 对象类归属）}＝按需取证＋e0325 未决⑤ 0x51 半闭余量＋(vii)(viii) 运行期维持归他机＋消费侧登记面两件维持不裁定（op 0x09 SLOTINFO wire 名张力/op 0x05 白名单 {7} 无产品常量）＋档账欠账＝套件模型来源清单缺 probe_e0341ev13_residues.py（W22 先例形未入，本窗守形未补＝归下一消费窗可选）＝他窗在途件（CAM/取证域未跟踪件）零触碰零卷入
## R231（2026-12-13）：MENU-EV35 E-0341 增补 EV15 EV14 新沿留续取证窗（菜单台账 R231；纯取证零 crates/ 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台——开工对账：动前 python 哈希实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean；开工 HEAD 84c29d89（WSIM-EV28 对局 R307 取证窗）＝台账末节实读 R230＝任务书预判一致零撞号顺延实取 R231；班中 HEAD 两度前移＝e20d2514 EVIDENCE-INDEX-W20 索引 token 窗（EVIDENCE/TRACKS 两档）＋92ab9412 WSIM-W25（battle 台账 R309）＝均零涉本窗触及件＝共享档 blob 以落位前一刻 HEAD 92ab9412 现取重造；他窗在途未跟踪件 {cam-finish-brief/ev30-c 系＝CAM/取证域＋ev43-a..h 系＝并行取证域} 零触碰零卷入）——消费对象＝e0341.md 增补 EV14「沿留移交」现文六件＋e0325 未决⑤ 0x51 半闭余量；job 前缀 ev42（ev38..ev41 已占用现查零占用直取）。查库先行＝13 地址全库 grep＋raw 体级 python 计数甄别＝八目标真洞＋在库 join 四件零重证 {862510＝EV5 事实㉒ 体链/8857f0＝e0313 §8 vt+0x24 站/850830·8508a0＝EV9 S8 壳表＋e0325 L444/84c2a0·84c380＝EV9 S8}。REA ev42-a..f 六 job 27 调用（isError 恰二＝83f0e0 procedure_info/callers「No procedure exists」＝Ghidra 过程目录无此地址＝机械新钉面）；零桥探针 probe_e0341ev35_residues.py（E8 直调 census 绝对址 needle 法为零教训＋E9 尾跳伴生＋44 壳 writer 表＋WardenClient RTTI 链＋[x+0x58] vtable-imm32 census＋MSVCR120 导入走链 0x6f94e46c=memmove）85/85 PASS --write/--check 双跑同哈希 86a25d575d6784842262d27477251f891562fc7849ba379f2eb55fc53a8966a9——事实E15-①＝E14-②「三壳三支同宿」勘误裁定成立＝三体分立（procedure_info 权威范围 8504b0=[4b0,54c] 157B 尾 ret 0x14/850550=[550,5aa] 91B/8505b0=[5b0,64c] 157B 孪生模板；E8 站逐支落位 0x14→84c2a0∈850550、0x15→84c380∈8505b0＝EV9/L646 表维持；850550 零 E8+E9 caller＝触发面静态不可达沿留、8505b0 caller 恰 1＝0x6f848ccc∈FUN_6f848c90；两壳 caller 各恰 1）＋事实E15-②＝FUN_6f8560f0 体级全闭＝op 0x14 成功支发送体（寄存器参形 ecx=下发宿主/edx=载荷指针；发送序 {0xf7,0x2a,u16 0,6f866b50(EDX),04ecb0,04dc30}→mov ecx,ebx+call 6f1648e0 经调用方 ECX 下发；862510＝EV5 事实㉒ join 零重证＝尾链语义定谳 lag 换链成功返 ≠2→发 wire [0xf7][0x2a][u16 0]+reader 读带字节；caller 恰 1 双码双通道）＋事实E15-③＝FUN_6f8857f0 体级全闭＝Warden 下行数据承载臂（[this+4] 门→04ea40 blob append 进 [this+0x2c]→vt slot9 站 0x6f88581c（e0313 join 复钉）→vt slot2 on [this+4]→MSVCR120!memmove IAT 裁剪→[+0x3c] 剩余长→885270 成功冲刷 {8852f0,885750,8852a0(0,0)}；失败 885890＝push 0x79+push "WardenClient.cpp" @0x6fa6901c+call 6f1205ce typed-free 文件/行审计释放 [+0x24]+vt+0x1c on [+0x2c]；WardenClient RTTI 全链 TD .?AVWardenClient@@ @0x6fbb5944→COL 0x6facfec0→静态 vtable 0x6fa68fe8 slots[0..4] 全 Warden 带→vft store 构造站恰 2 {0x6f885134∈FUN_6f885120, 0x6f8851d9∈FUN_6f8851b0}＋邻座基 Client::Library 纯虚 vft 0x6fa68fc8 全槽 purecall＋构造 caller 边 {0x6f857faf∈FUN_6f857f60, 0x6f8590d9∈FUN_6f858e30}＝会话侧构造面对合；8857f0 caller 恰 2 {0x6f7b662c∈FUN_6f7b6600, 0x6f8620b7∈op 0x51 臂}≡REA 双通道；FUN_6f7b6600 体级＝6f795510 装载→8857f0 同形→[esi+0x14] setne）＝e0325 未决⑤ 0x50/0x51「状态对」正名＝Warden 下行承载对收口＋事实E15-④＝850830/8508a0 分派体内层全闭（850830 记录 {u8@0,u16@1,bytes@3} 栈构建＋ECX=esi 直通恢复→84cc40；8508a0 空记录+入参清理 851e90([eax+4],[eax+8])＝入站名册释放+TD typed-free；caller 各恰 1 双码双通道）＋FUN_6f850ab0 体级＝[node+0x58] ECX 实有消费（Ghidra 伪码零显形＝伪码隐 ECX 键参先例再证）：GetTickCount 时源→DataStore vt+0x28 读→mov ecx,[esi+0x14]＝+0x14 调度队列→EvtSched 6f0578d0(edx=0x18)→失败支 851150(this=[node+0x58]) 即时分派＝点对象＝EngineNet 事件管理对象 {+0x14 队列, +0x664 观察者集合 e0325 join}（类名 RTTI 归按需＝[x+0x58] vtable-imm32 census 恰 4 站 CAgentTimer×2/FloatMini×2 非 EngineNet 带）＋kind 0x20/0x2e wire 新钉 {83f020={u8,u16,bytes}/83f050=push 0x10 上限+6f83da70 列表追加}＋事实E15-⑤＝FUN_6f83f0e0 孤儿 writer 三通道定谳（Ghidra 无过程条目＋44 壳 writer 表无宿主＋全 .text E8/E9 零 caller）＝E14-③「宿主壳不在四壳」精确化「全 .text 无宿主＝死代码/未挂壳面」＋44 壳 writer 全表新面（每壳恰一站）＋kind 0x14/0x15 wire 载荷定谳 {83eeb0={u32,u32,blob f3e0}/83eee0={u32,u8,f530 段,f3e0 段,u32@[+0xd8]}}＋04ea50=0x20B 定长 blob 原语新登记＝验证（定向；全量未跑〔多窗口令 2026-12-05〕；纯取证零 crates 无 cargo 门）＝行尾守恒（e0341.md 增补 EV15 纯 LF 追加 +18178B CR=0 前缀 intact；台账/tr-glue BLOBFILE blob LF＋守卫断言 R231 零占用前置恰一/R230 前缀 intact/行数 3633→3634＋tr-glue 11 行不变第 10 行外逐字节不变）＝账目＝docs/evidence/e0341.md（增补 EV15）＋本台账 R231 节（BLOBFILE HEAD blob 构造）＋docs/tracks/tr-glue.md（前沿行 ⓪231 整行替换滚动链 BLOBFILE＋行级守卫）＋evidence/{jobs/ev42-a..f 六件,raw/out-20261213 08xx-09xx-ev42-* 六件,parsers/probe_e0341ev35_residues.py,summaries/e0341ev35-residues.txt}＋.zcode/plans/menu-ev35-20261213.md（任务记录新件 LF）＝探针/追加文本/构造脚本留 .local/menu-ev35/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝班中 HEAD 前移两笔（e20d2514/92ab9412 均零涉本窗触及件＝落位前现取重造）＝沿留移交（R232 起）＝EV15 新沿留 {850550 触发面（零静态 caller）/FUN_6f848c90·FUN_6f7b28f0 体级＋FUN_6f795510 装载源（Warden 装载路 0x6f79/0x6f7a/0x6f7b 带深读）/WardenClient 构造 caller 容器 FUN_6f857f60·FUN_6f858e30 体级/WardenClient vtable 槽体 {8852e0,8855b0,885510,8854d0,8854f0}＋冲刷链 {8852f0,885750,8852a0} 深体/[node+0x58] 点对象类名 RTTI（构造站另寻）/FUN_6f866b50·6f04ecb0·04ea50 序列化原语深形/f3e0·f530·f4e0·83fda70 blob 段深读}＝按需取证＋(vii)(viii) 运行期维持归他机（Warden 模块运行期装载/消费/时序＝动态面）＋消费侧登记面两件维持不裁定（op 0x09 SLOTINFO wire 名张力/op 0x05 白名单 {7} 无产品常量）＝档账欠账维持＝套件档头模型来源清单缺 probe_e0341ev13_residues.py（归下一消费窗可选）＝他窗在途件零触碰零卷入
## R232（2026-12-13）MENU-W24 E-0341EV15 定谳面消费窗（菜单线纯消费写码窗；消费 0ae43380＝E-0341 增补 EV15 事实E15-①–⑤（勘误裁定 E14-②「三壳三支同宿」推翻＝三体分立＋op 0x14 成功支发送体 FUN_6f8560f0＋Warden 下行承载臂 FUN_6f8857f0＝e0325 未决⑤ 0x50/0x51「状态对」正名收口＋分派体内层 850830/8508a0/850ab0 ECX 消费链＋孤儿 writer 83f0e0 三通道定谳）到 menuflow/lan 系注记与套件机械锚＝注记级零行为 零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台——开工对账：动前 python 哈希实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean；开工 HEAD e0202be1（RENDER-EV-88 第 88 轮取证窗）＝比任务书快照 0ae43380 新两笔〔6f735a67 EVIDENCE-INDEX-W21＋e0202be1〕＝均零涉本窗触及件；开工台账末节实读 R231＝任务书预判一致零撞号顺延实取 R232；开工 git status＝本窗触及四件 M 之外仅 CAM/取证域未跟踪件 {cam-finish-brief-20261212.md, ev30-c-template.json 系}＝零触碰零卷入；班中 HEAD 两度前移＝8d71f054 CAM-PATHTEX-W（battle 台账 R306）＋205ead72 RENDER-EV-89-C（第 89 轮消费窗，其提交信息明注 w3gs.rs M 件系他窗在途零卷入＝本窗件完好）＝共享档 blob 落位前一刻 HEAD 205ead72 现取重造）——查库先行＝产品侧全库 grep EV15 关键词（三体址/壳对/尾链转发体/内层/writer/RTTI 面 24 地址）＝消费候选正主三处 {glue/w3gs.rs 常量族四处（OP_SLOTINFOJOIN 旧读法正主/OP_ROUTER_PING 尾链沿留行/OP_STATE_PAIR_51 半闭行/OP_CHAT_FROM_HOST 内层补注）/runtime/lan.rs GameStarting 客机臂注记块（EV14 接转清单收口位＋四处行内旧读法）/套件 T17 (d) 组四断言消息（站值零改）}；lan_net/client_session.rs 零新增域（EV15 面全 Router/事件/wire writer 域非泵门旗域）。落注五面＝①w3gs.rs 四处 doc 勘正对齐（OP_SLOTINFOJOIN＝E15-① 三体分立全形〔三体权威范围＋kind 0x14 支∈850550/kind 0x15 支∈8505b0＝ev25-d 即全体非截断＋EV9 壳表维持＋850550 零静态 caller 沿留/8505b0 caller 恰 1〕＋8504b0 尾 rep movsd 184B 形补注/OP_ROUTER_PING＝E15-② 尾链收口〔≠2 成功门站 0x6f8602b6＋8560f0 发送序九站＝lag 通知回执面 [0xf7][0x2a][u16 0] 经调用方 ECX 下发；8560f0 caller 恰 1〕/OP_STATE_PAIR_51＝E15-③ 全闭〔8857f0 承载臂全形＋WardenClient RTTI 全链＋「状态对」正名＝Warden 下行数据承载对＝e0325 未决⑤收口；wire [u32][u32] 维持〕/OP_CHAT_FROM_HOST＝850830 内层 E15-④ 补注〔记录三段栈构建＋ECX 直通＋84cc40 caller 恰 1〕）＝②lan.rs EV14 段四处行内更新＋EV15 段接续收口（尾链/0x47/0x51 三处「体级未逐＝沿留」收口指段＋8504b0 三壳三支行内勘正＋83f0e0 孤儿定谳指段＋〔EV15 定谳面消费收口〔MENU-W24 R232〕〕块＝E14 沿留六件全闭 E15-①–⑤ 全形精要＋EV15 新沿留接转清单＋e0325 未决⑤ 0x50/0x51 收口注记＋消费侧登记面两件维持）＝③countdown.rs 档头消费史行接 R232（零新增域）＝④client_session.rs 零新增域零触碰＝⑤套件档头四处（消费史/权威面 EV15/摘要 e0341ev35-residues 85/85 同哈希 86a25d57…a8966a9/模型来源 probe_e0341ev35_residues.py＋probe_e0341ev13_residues.py 欠账补登〔R230/R231 交接兑现〕）＋T17 (d) 四断言消息勘正＋T17 doc (d) 行勘正＋T18 新增＝EV15 定谳面机械锚五组（探针 125 钉/Rust 129 断言＝purecall 循环按槽展开）：(a) 三体分立 12 钉/(b) 8560f0 发送体 21 钉/(c) 8857f0 承载臂 34 钉/(d) 分派内层 32 钉/(e) 孤儿与 writer 载荷 25 钉＝期望值经消费窗 PE 直读对拍探针逐组机械核 125/125 PASS 双跑同 digest bb8a26be…c50738；班中定形实录＝SEH push 站 0x6f8560f5（6a ff @0f3 前导）/lea 站 0x6f885801/mov 站 0x6f850b07（首跑三红全自身钉值滑位＝自检红先例延续）＋83eee0 体 63B＝扫描窗第 6 处 E8 站 0x6f83ef28 属邻座 writer 0x6f83ef20 伪影剔除＋850550 双 rep movsd 形＋班中套件红两笔＝消息串字面 {}/{{}} 转义两处〔win-assert 先例三度〕＋T17 (c) 组五 hunk rustfmt --check 非幂等＝HEAD 基线同红核（同目录临时件判＝W23 落库件既有非本窗引入）＝触及件归一后 CLEAN＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0（8.23s）＋套件 menu_chatroom_countdown_e0341 18/18（T1–T17 零回归＋T18 新增）＋lib menuflow:: 148/148＋glue:: 222/222（R218/R226/R228 基线同值零回归）＋rustfmt 触及四件 --check 幂等 CLEAN＋行尾守恒（触及四件纯 LF CR=0；e0341.md 消费注记十四纯 LF 追加 +10916B CR=0 前缀 intact；台账/tr-glue BLOBFILE blob LF＋守卫断言 R231 前缀 intact/R232 唯一/tr-glue 11 行不变第 10 行外逐字节不变）＝账目＝crates/war3/src/glue/w3gs.rs＋crates/war3/src/menuflow/runtime/lan.rs＋crates/war3/src/menuflow/lan/countdown.rs＋crates/war3/tests/menu_chatroom_countdown_e0341.rs＋docs/evidence/e0341.md（消费注记十四）＋本台账 R232 节（BLOBFILE HEAD blob 构造）＋docs/tracks/tr-glue.md（前沿行 ⓪232 整行替换滚动链 BLOBFILE＋行级守卫）＋.zcode/plans/menu-w24-20261213.md（任务记录新件 LF）＝探针/追加文本/构造脚本留 .local/menu-w24/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（CAM/取证域未跟踪件＋205ead72 render 面新落件）零触碰零卷入＝沿留移交（R233 起）＝EV15 新沿留 {850550 触发面（kind 0x14 wrapper 零静态 caller＝触发通道静态不可达面）/FUN_6f848c90·FUN_6f7b28f0 体级＋FUN_6f795510 装载源（Warden 装载路 0x6f79/0x6f7a/0x6f7b 带深读）/WardenClient 构造 caller 容器 FUN_6f857f60·FUN_6f858e30 体级（会话侧构造编排）/WardenClient vtable 槽体 {8852e0,8855b0,885510,8854d0,8854f0}＋冲刷链 {8852f0,885750,8852a0} 深体/[node+0x58] 点对象类名 RTTI（构造站另寻）/FUN_6f866b50·6f04ecb0·04ea50 序列化原语深形/f3e0·f530·f4e0·83fda70 blob 段深读}＝按需取证＋e0325 未决⑤ 0x50/0x51 已随 E15-③ 收口销项＋(vii)(viii) 运行期维持归他机＋消费侧登记面两件维持不裁定（op 0x09 SLOTINFO wire 名张力/op 0x05 白名单 {7} 无产品常量）＝档账欠账销项＝套件模型来源清单 probe_e0341ev13_residues.py 本窗补登（R230/R231 交接兑现）＝他窗在途件零触碰零卷入
## R233（2026-12-13）MENU-EV36 E-0341EV16 EV15 新沿留续取证窗（菜单台账 R233；纯取证零 crates/ 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台——开工对账：动前 certutil 哈希实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；台账末节实读 R232＝MENU-W24 消费窗零撞号顺延；开工 HEAD b531f2b0＝任务书快照同值；查库先行＝21 地址全库 grep＋疑点甄别四笔（e0231-wsimsub 槽体五件命中＝vtable 邻座扫描交叉引用非体级／e0223ev85 L513 写站／e0250g·e0319·e0210d18 调用站／e0325 Q3·Q4＝f3e0·f530 字段面语义 join 零重证）＋真洞甄别（冲刷链三件/f4e0 全库零命中）；前缀甄别 ev38–ev43 占用 ev44 空闲直取零撞号；REA ev44-a..f 六 job 76 调用 isError 恰二＝0x6f83fda70 幻影地址机械面（任务书沿留简写「83fda70」误展开＝E15-④ 正文权威 FUN_6f83da70＝ev44-d 正名补证销项）；零桥探针 evidence/parsers/probe_e0341ev36_residues.py 114/114 --write/--check 双跑同哈希 6dc9248af7dbacb6094580762c37fc8fb07585a7e49ddb36f9f046800e02ef25（首跑 8 红全自身钉值＝站址±2 两笔/census disp32 站＝操作数址非指令址三笔/读长失配三笔/NetProvider 基类 TD .?AU 误断一笔＋二跑 4 红＝kind 字母重复（.?A+AV→.?AAV）＝「自检红先核自己钉值」先例延续＋手工串 capstone 机械扫描定形后入探针）＝事实面＝增补 EV16 事实E16-①..⑨ 九面（详 docs/evidence/e0341.md 增补 EV16）＝①850550 触发面静态闭合＝NetProvider 四类 vft {LOOP 0x6fa67484/BNET 0x6fa67580/LTCP 0x6fa67654/基类 0x6fa67760＝COL/TD 实名四类（基类 .?AUNetProvider@Net@@ struct 形）} slot38/39/40＝{0x12→850b20×4, 0x14→850550×4, 0x15→{8505b0×3 直登, BNET→0x6f848c90 覆写}}＋slot34..37 共享四件＋slot41 谱＋imm32 全谱（8504b0 零 imm32＝kind 0x10 无 vft 入路维持未知；850550/850b20 各恰 4＝E11-② re-pin）＝②8648c90 体级全闭＝BNET slot40 覆写前置钩 {p1==1∧[node+0xb4]位0x1000清→[provider+0x6A0] id（新登记域）→FUN_6f7925f0(id,node,&[node+0x20])→尾调 8505b0；ret 0x14；REA callers []＝虚派发}＋7925f0 体级＝DAT_6fbee698 双桶全局会话查找表 walk＋FUN_6f7b27a0 派发前置＝③7b28f0 体级＝Warden 消息 op 分派器（1350B ≥50 case；case 0x5E→7b6600＝E15-③ 第二装载路 op 落位）＋注册入路＝push 0x6f7b28f0 @0x6f7abe17∈FUN_6f7abce0 case1 臂传 FUN_6f794ad0 泵回调（7abce0 四 case 分派面）＝④795510 体级＝装载封装 {FUN_6f7a8af0 cookie, FUN_6f0344b0 真装载器}＝⑤WardenClient 构造/析构定谳＝885120 ctor（vft store 0x6f885134＋eh ctor iterator 0x6f771ab4＋内嵌 CDataStore@+0x2C vft 0x6f95211c＝E10-④ join）/8851b0＝**SEH 析构体（E15-③「SEH ctor」勘正成立）**（析构期 vft 换装还原 0x6f8851d9＋885890＋eh dtor iterator 0x6f771b16＋无 Ordinal_403(this)＝标量析构；REA callers 恰 7 含 0x6f93 带 deleting-dtor 包装四件）＋885240＝scalar deleting dtor 包装＋**WardenClient 接口 vtable 族嵌入换装惯用法新登记**（standalone 0x6fa68fe8 slots[0..12]／Game 嵌入形 0x6fa67898 COL TD .?AUGame@NetClient@Net@@／BNChat 嵌入形 0x6fa5d3a8 COL TD .?AUBattleNetChat@BattleNet@@；slot0..6 同函数+slot7 adjustor {0x6f859523, 0x6f7aac43}；e0231 交叉引用面定谳＝本族共享槽函数）＋857f60＝Net::NetClient::Game ctor 全形（WardenClient@+0x10＋三 Recycler {SyncEvent/ClientTurn/ClientTurnsSync}＋玩家链 {+0x114 步长 0x14,+0x118 头}；REA callers 恰 3＝{85b2e0, 85cde0, **864630＝EV4 第三 builder 正名**}）/858e30＝Game dtor 全形（typed-free TD 三名 {NetPlayer/ClientTurnsSync/SyncEvent}＋call 8851b0 @0x6f8590d9＋尾还原 TInstanceId）/7a55f0＝BattleNetChat ctor 第二构造语境＝885120 构造语境全集恰 2 {7a55f0, 857f60}＝⑥序列化原语深形＝866b50＝3B 空转发桩（**E15-②「载荷附加」勘正成立＝op 0x2a wire 终形 [0xf7][0x2a][u16 0]**）/04ecb0＝定位 u16 写原语（E5(a) 族第五件）/04ea50＝blob 引用计数+1（Ordinal_465/506 thunk 0x6f120622/0x6f1206e2）＝⑦vtable 槽体五件＋冲刷链三体全闭＝8852e0 slot8 尾转 thunk/8855b0·885510/8854d0·8854f0＝Ordinal_401·403 审计分配释放（8854d0→0x6f120628/8854f0→**0x6f1205ce＝Ordinal_403 thunk 正名 join**）/8852f0·885750·8852a0＝冲刷三体（8852a0 模块表查获+尾转 slot0；Ghidra jumptable 警告字节直读定谳）＝⑧blob 段四件全闭＝f3e0（站谱 join 全合）/f530（e0325 Q4 join＋尾站假 E8 伪影核）/f4e0/83da70（正名；**18B 记录步长新面**；幻影 0x6f83fda70 isError 销项）＝⑨[node+0x58] EMA 类名 RTTI 负闭维持＝disp32 0x664 census 20 站→10 候选 REA resolve→命中族＝{NetProvider ctor/dtor（CDataStoreRecycler@Net 成员 vft RTTI 直证）/BattleNetChat ctor（常量 2）/851150 消费侧/异带三件}＝两通道静态不可达沿留维持＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝纯取证零 crates 无 cargo 门＋探针双跑同哈希＋行尾守恒（e0341.md 纯 LF 追加 +22197B/71 行 CR=0 前缀 intact；台账/tr-glue BLOBFILE blob LF 构造＋守卫）＝账目＝docs/evidence/e0341.md（增补 EV16）＋菜单台账 R233 节（BLOBFILE）＋docs/tracks/tr-glue.md（前沿行 ⓪233 整行替换 BLOBFILE＋守卫 11 行不变第 10 行外逐字节不变）＋evidence/{jobs/ev44-a..f 六件, raw/out-2026121310*ev44-* 六件, parsers/probe_e0341ev36_residues.py, summaries/e0341ev36-residues.txt}＋.zcode/plans/menu-ev36-20261213.md（任务记录新件 LF）＝探针/构造/blob 工作件留 .local/menu-ev36/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（battle-parity-ledger/tr-battle M 件＝battle 域＋cam-finish-brief/ev30-c 系未跟踪件＝CAM/取证域）零触碰零卷入＝沿留移交（下一取证窗起）＝EV16 新沿留 {FUN_6f7b27a0/7b28f0 case 臂族按需/FUN_6f0344b0·6f7a8af0 装载器深形/FUN_6f794ad0＋7abce0 三臂 {7b8230,7b8390,7b8200}/WardenClient slot5·6 {8856f0,885690}/helper 四件 {885560,885310,8858e0,885bb0}/slot41 两件 {847860,845fb0}/嵌入形 slot7 adjustor 两件/eh 元素对 {8850f0,8851a0}/6f7ad9d0/6f859920/0x664 异带三件 {84f9f0,2a9390,682b00}＋DAT_6fbee698 全谱}＝按需取证＋(vii)(viii) 运行期维持归他机（NetProvider 实例选择/WardenClient 槽调用语境/Warden 装载时序＝动态面）＋消费侧两件维持不裁定（op 0x09/op 0x05）＝勘正销项三笔（E15-② 866b50 空桩/E15-③ 8851b0 析构/E15-④ 83da70 正名，原文不回改）＝班中 HEAD 五度前移（c3d9442b EVIDENCE-INDEX-W22＋fef5b708 CAM-GSHADE-W＋4a35239b battle 订正笔＋51118338 RENDER-EV-90-C＋5a05fd39 WSIM-EV29＝均零涉本窗触及件；W22 提交明注 MENU-EV36 在途零预登）＝他窗在途件零触碰零卷入
## R234（2026-12-13）MENU-W25 E-0341EV16 定谳面消费窗（菜单线纯消费写码窗；消费 3ffa35e3＝E-0341 增补 EV16 事实E16-①–⑨（EV15 新沿留七组收口＝NetProvider 四类 vft slot38/39/40＋848c90 BNET slot40 覆写前置钩＋7925f0 双桶会话表 walk＋7b28f0 Warden op 分派器与注册入路＋795510 装载封装＋WardenClient 构造/析构定谳与接口 vtable 族嵌入换装惯用法＋槽体五件/冲刷链三体＋序列化原语三件与 blob 段四件〔勘正销项三笔＝E15-② 866b50 3B 空桩/E15-③ 8851b0 SEH 析构/E15-④ 83da70 正名〕＋[node+0x58] RTTI 负闭维持）到 menuflow/lan 系注记与套件机械锚＝注记级零行为 零 REA job 零新 E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台——开工对账：动前 python 哈希实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean；开工 HEAD 3ffa35e3＝任务书快照同值；开工台账末节实读 R233＝MENU-EV36 取证窗零撞号顺延实取 R234；开工 git status＝三未跟踪件 {cam-finish-brief-20261212.md, ev30-c-template.json 系}＝CAM/取证域零触碰零卷入＝工作树 menuflow 系 HEAD 干净态核；班中 HEAD 前移一笔＝67e596f9 WSIM-W26 battle 域消费窗（台账 R313；其触及件＝battle 台账/e0340/e0250/tr-battle/world_runtime 系＝零涉本窗触及件；三共享档两 HEAD 间 blob 零变化核＝e0341 cc512d97/台账 fe8d42d4/tr-glue b007023e 同值）＝共享档 blob 以落位前一刻 HEAD 67e596f9 现取重造）——查库先行＝产品侧全库 grep EV16 关键词（四类 vft 址＋Warden 带体＋WardenClient 族＋原语＋词面）＝消费候选正主四处 {w3gs.rs 三处＋lan.rs 注记块＋lan_net.rs vt[15] 行＋countdown.rs 档头}＋域外登记一件＝save/content.rs·faces.rs 两处 FUN_6f04ea50「写 C 串含 NUL」注记与 E16-⑧「blob 引用计数+1 share」定性相抵＝跨域读法张力登记不裁定归 save 域窗复核（本窗零触碰）。落注五面＝①w3gs.rs 三处 doc 对齐＋一处补注（OP_SLOTINFOJOIN＝E16-① 静态闭合全形＋8504b0 零 imm32 补注/OP_ROUTER_PING＝866b50 勘正行＝3B 空转发桩/OP_STATE_PAIR_51＝E16-⑥⑦ 精化＝冲刷链三体＋Ordinal_403 thunk 正名＋构造站恰 1＋嵌入换装惯用法全形）＝②lan.rs EV15 段四处行内勘正（850550 触发面沿留行→E16-① 静态闭合形/866b50 载荷附加行→E16-⑧ 空桩勘正/8851b0「构造站恰 2」行→构造站恰 1＋析构换装形/04ea50「0x20B 定长」行→引用计数+1 share 精化）＋〔EV16 定谳面消费收口〔MENU-W25 R234〕〕块＝E16-①–⑨ 全形精要＋EV16 新沿留接转清单＋勘正销项三笔＋消费侧两件维持不裁定＝③countdown.rs 档头消费史行接 R234（零新增域）＝④lan_net.rs vt[15] 行对齐（E16-① slot40＝LTCP→8505b0 直登/BNET 覆写 848c90＋四类 vft 实名）＝⑤套件档头四处更新（消费史/权威面 EV16/摘要 e0341ev36-residues 114/114 同哈希 6dc9248a…e02ef25/模型来源 probe_e0341ev36_residues.py）＋T18 (c) 两断言消息勘正（站值零改＝「构造站恰 2」→「构造站恰 1＋析构期换装还原站＝SEH 析构体」随 E16-⑥ 正名）＋T18 (e) 04ea50 消息定性精化（站值零改）＋T19 新增＝EV16 定谳面机械锚五组（消费探针 125 钉/Rust 113 断言〔含 e8_target 站形守卫＋(a) 循环按四类展开〕）：(a) 四类 vft 槽值＋TD 名＋wrapper 地址全文件出现谱五钉 {8504b0×0/8505b0×3/848c90×1/850550×4/850b20×4}＝imm32 全谱机械面/(b) 848c90 71B 全形＋7925f0 E8 站谱四件＋DAT_6fbee698 站＋返 5 双站＋7b28f0 push 谱恰 1＋7abce0 泵回调装载站＋795510 全形（vt slot6 直呼＝真装载器＝虚表槽值 0x6f0344b0/vt slot1＝0x6f04de90）/(c) 885120 113B 全形＋8851b0 两站＋885240 四钉＋构造语境 E8 站对＋standalone slots[0..12]＋Game/BNChat 嵌入形＋换装序列六钉＋858e30 入口还原站＋typed-free TD 名三钉（.PAU 前缀字节实读）/(d) 槽体五件＋冲刷链三体全形＋两 callee 站/(e) 866b50 3B 空桩＋04ecb0 三钉＋04ea50 四钉＋f4e0 48B 全形＋三站＋83da70 三钉＋E8 第二直调站 0x6f866fa5＝期望值经消费窗 PE 直读对拍探针逐组机械核 125/125 PASS 双跑同 digest 6f08572e8083c0edd183afdcc13555acca6a7b71142b28c716a68116f7736e82；班中定形实录＝探针三跑收敛（首跑 23 红全自身钉值＝站址手猜/TD 名类型比较/7abce0 目标集超集修正/795510 机械形 vt slot6 直呼＝真装载器虚派发非直调＝E16-⑤ 机械精化面＋二跑读长失配一笔）＋Rust T19 班中红六笔全自身缺陷（E0689 类型歧义/花括号转义/TD 名双解引/读长差一三笔）＝「自检红先核自己钉值」先例延续）＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝cargo check -p war3 --lib EXIT=0（8.41s 零 warning）＋套件 menu_chatroom_countdown_e0341 19/19（T1–T18 零回归＋T19 新增）＋lib menuflow:: 148/148＋glue:: 222/222（R218/R226/R228 基线同值零回归）＋rustfmt 触及五件 --check 幂等 CLEAN（套件件三 hunk＝T19 新码自身格式本窗归一）＋行尾守恒（触及五件纯 LF CR=0；e0341.md 消费注记十五盘面 CRLF 追加 CR==LF 前缀 intact；台账/tr-glue BLOBFILE blob LF 构造＋守卫断言）＝账目＝crates/war3/src/glue/w3gs.rs＋crates/war3/src/menuflow/runtime/lan.rs＋crates/war3/src/menuflow/lan/countdown.rs＋crates/war3/src/menuflow/lan_net.rs＋crates/war3/tests/menu_chatroom_countdown_e0341.rs＋docs/evidence/e0341.md（消费注记十五）＋本台账 R234 节（BLOBFILE HEAD blob 构造）＋docs/tracks/tr-glue.md（前沿行 ⓪234 整行替换 BLOBFILE＋行级守卫 11 行不变第 10 行外逐字节不变）＋.zcode/plans/menu-w25-20261213.md（任务记录新件 LF）＝探针/增量文本/构造脚本留 .local/menu-w25/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件（CAM/取证域未跟踪件）零触碰零卷入＝沿留移交（R235 起）＝EV16 新沿留 {FUN_6f7b27a0/7b28f0 case 臂族按需/6f0344b0·6f7a8af0 装载器深形/794ad0＋7abce0 三臂 {7b8230,7b8390,7b8200}/slot5·6 {8856f0,885690}/helper 四件 {885560,885310,8858e0,885bb0}/slot41 两件 {847860,845fb0}/嵌入形 slot7 adjustor 两件/eh 元素对 {8850f0,8851a0}/6f7ad9d0/6f859920/0x664 异带三件 {84f9f0,2a9390,682b00}＋DAT_6fbee698 全谱＋本窗机械新增 0x6f866fa5（83da70 第二 E8 直调站∈0x6f866 带归属体 resolve）}＝按需取证＋(vii)(viii) 运行期维持归他机＋消费侧两件维持不裁定（op 0x09/op 0x05）＋域外登记一件＝save 系 FUN_6f04ea50 读法张力（归 save 域窗复核）＝他窗在途件零触碰零卷入
## R235（2026-12-13）MENU-EV37 E-0341EV17 EV16 新沿留续取证窗（菜单线纯取证窗 可投 REA job；消费 227ff7b5〔E-0341 增补 EV16 沿留移交原样，详 docs/evidence/e0341.md 增补 EV17 事实E17-①–⑩〕＝装载链四体深形＋泵臂三体＋slot5/6 审计 blob 对＋helper 四件＋slot41 两件＋adjustor 双 thunk 同形＋deleting-dtor 包装对＋eh 元素对零桥直证＋BattleNetChat 工厂＋0x6f866fa5 孤儿壳正名＋DAT_6fbee698 全谱 77 站/76 容器＋0x664 异带三件 join 收口；勘正精化两笔＝E16-⑤ 6f0344b0＝vt slot6 相等谓词〔真装载＝vt slot9 0x6f04dc30 读入〕／E16-⑥ 0x6f950b70＝"%s_V%d" 审计释放名格式串；零 crates/ 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）——开工对账＝动前 sha256sum 实跑一致 Game.dll e04d1716…0c3a（War3.exe 本窗零启动）＋开工 HEAD 227ff7b5＝MENU-W25 任务书快照一致＋台账末节实读 R234＝零撞号顺延实取 R235＋tr-glue 前沿行现读 ⓪234＋前缀甄别＝ev25–ev44 已占用、ev45 空闲直取零撞号零让号＋他窗在途件（cam-finish-brief/ev30-c 系未跟踪件＝CAM/取证域）零触碰零卷入＝查库先行＝24 地址全库 grep（docs/evidence/＋evidence/summaries/）＋体级甄别＝在库 join 四件零重证 {FUN_6f2a9390＝E-0294 PlayerScoreData 站记录元素 ctor 体级全闭〔体界 [0x6f2a9390,0x6f2a9531)〕／FUN_6f682b00＝e0340 增补 CUnitDatabase ctor RTTI 直名体级／FUN_6f84f9f0＝本档 EV8/EV9 壳族面体级＝取回收事件缓存 acquire 原语〔station 0x6f84f9fc ev44-e resolve 在档〕／DAT_6fbee698＝e0162 sink 分发薄包装桶＋e0132 FUN_6f794870 桶表 (id&1)*0xc＋e0127/e0172 Ghidra 伪码同 stride 三路 join}＋6f885310（e0313f caller→callee 对）·859523（e0325 表值面）·6f0344b0（e0214/e0231/e0319 vtable 槽值清单）旧命中非体级＝真洞＝REA 六 job 104 调用（batch_decompile 5 笔含 21 项＋procedure_info 21 笔＋resolve_containing_procedure 78 笔；isError 恰四＝ev45-d 8850f0/8851a0 双址 batch 2 项＋info 2 笔同报 No procedure exists＝Ghidra 目录缺函机械面〔两址仅作 E16-⑥ eh vector iterator 函数指针实参〕＝零桥字节直证补位）＝ev45-a..f raw/job 全入库＝零桥字节探针 evidence/parsers/probe_e0341ev37_residues.py（capstone＋PE 直读＋MSVC RTTI TD 读法＋在库 raw 消费 ev45-a..f＋E8 站谱 image-range 假 E8 过滤＋FF15 IAT 面＋DAT_6fbee698 disp32 census〔SIB 形指令甄别＝站址操作数址/指令起点 site−3〕＋前驱 call 固定偏移 site−8 核〔首版回扫吃 rel32 内 0xE8 伪影一笔＝改固定偏移 77/77〕）＝evidence/summaries/e0341ev37-residues.txt 70/70 PASS --write/--check 双跑同哈希 2c6e75e18fafe24ad01f3277f5170c61549e3d7c26a9f0787a5493bca4aa2324〔班中五跑收敛＝首跑 12 红全自身钉值（站址手猜 6 笔/字节串长度差一 8850f0 22→23B/"WardenClient" 独立串误读实为 0x6fa6901c WardenClient.cpp/7ab2d0 E8 扫描越体界 0x6f7ab320→0x6f7ab2fb/三占位残笔）＋二跑 1 红文件名串＋摘要比对式两笔（digest 未含自身行/重复拼接）＋机械面错账自纠一笔＝job 调用计数 131→104＝自检红先核自己钉值先例延续〕＝〔E17-①〕装载链四体深形＝FUN_6f7b27a0 215B 5 块（早退门 [in_ECX+0x5c]==0→FUN_6f1577e0 锁→state>6 门 [in_ECX+0x3fc]→Ordinal_501 双 blob 0x20/0x10 经 **0x6f120634＝Ordinal_501 IAT thunk 新站**→FUN_6f7a1640 派发〔新 callee 沿留〕→FUN_6f158440 解锁；E8 站谱九站全钉）／FUN_6f794ad0 317B 14 块 non_contiguous（**Warden 下行载荷泵全形**＝[p1+0x310] 偏移/u16 长 [p1+0x2fe]/op 原始 dword [p1+0x2fc]＋FUN_6f04ea40 blob 追加 E8 双站 {0x6f794b28,0x6f794bed} join＋CDataStore 族 vt slot9 [p1+0x300]+0x24 读入（槽值 0x6f04dc30）＋slot7 清理＋回调 (*param_5)(p1,op,payload,len−4)＝7b28f0 装载语境 E16-④ join＋*p4 消耗字节出参）／FUN_6f7a8af0 30B 全形（CDataStore vt slot9 读入＋[obj+0x14] 快照＋ret this＝E16-⑤「cookie」面机械正名＝SEH 栈守卫在 795510 侧）／FUN_6f0344b0 12B 全形 `8b5114 33c0 3b5110 0f94c0 c3`＝**[ecx+0x14]==[ecx+0x10] 相等谓词＝E16-⑤「真装载器」标签机械精化（真装载＝vt slot9 0x6f04dc30 读入；W25 T19 VA/站值零改动）**＝〔E17-②〕泵臂三体＝FUN_6f7b8230 343B case0 init/notify 臂（门 [+0x424]==0→[+0x418]=p3→152c10→[+0x424]=1→[+0x414]=1645d0→7ba4a0→7b0310(3)→0x44B 记录八域＋0x40 dword [0x88] 拷贝→79d7c0；[+0x41c]−− 无条件门体外；E8 十体）／FUN_6f7b8390 232B case2 teardown 臂（[+0x418]→7b87e0＋清零→state 开关 [+0x3fc] {2..4→7b72f0(+0x400)／7..8→7b78e0(0xc)／0xb→7b73b0(0xc)／公共尾 7b73e0([+0x328])}→7b0310(0)→[+0x630]→7b7ae0(0xc)→[+0x414]→1645b0+1645f0；E8 十一体）／FUN_6f7b8200 48B case3 计数臂（**dec [esi+0x41c] 站 0x6f7b820f**；锁对象域 **{+0x3e4,+0x420} 新登记**）＝〔E17-③〕slot5/6＝审计 blob set/take 对（8856f0 78B＝Ordinal_403 free 行 0x165＋Ordinal_401 alloc 行 0x166＋memcpy thunk 0x6f771a66＋[+0x24]/[+0x28]；885690 88B＝min cmovb 站 0x6f8856ab＋403 行 0x173＋清双域＋mov al,1；"WardenClient.cpp" 0x6fa6901c；E16-⑦ slot3/4 审计原语 join）＋helper 四件（885560 76B＝16×Ordinal_578 hex 格式化器〔thunk 0x6f1205d4 新站，E8 双站〕＋DAT_6fa69030/6fa69038 格式串沿留／885310 94B＝vt slot10 ff5028 站 0x6f885336＋FUN_6f885370 变换〔沿留〕＋vt slot11 ff522c 站 0x6f885361／8858e0 41B 零 E8 模块表条目解析 {+0x10 offsets,+0x14 size,+0x18 origin}＝E16-⑦ 8852a0 join／885bb0 91B＝**模块映像释放体** FreeLibrary IAT [0x6f94e184] 指针装载站 0x6f885bc6＋GetModuleHandleA call [0x6f94e164] 站 0x6f885bdf＋VirtualFree MEM_RELEASE call [0x6f94e26c] 站 0x6f885bf5＋{+0,+4} 清零＝8851a0 尾跳体）＝〔E17-④〕slot41 两件＝847860 30B 全形（call FUN_6f8472d0 前钩〔新 callee 沿留〕＋FUN_6f84fd80(this,p1,p2,0) slot34 族 join＋ret 8）／845fb0 22B 全形（call [vft+0x90] slot36(2,0,0) 直调＋mov eax,0xf kind 0xf 常返＋ret 0x10）＝〔E17-⑤〕adjustor 双 thunk 同形 `83 e9 10 e9 rel32`（859523→jmp 859920／7aac43→jmp 7ab2d0＝内指针−0x10→外对象 this 调整＝E16-⑥ 嵌入换装调用侧机械闭）＋deleting-dtor 包装对（859920 43B＝call 858e30＋deleting 旗＋Ordinal_403(esi,0x6f950b70,−1,0) 站 0x6f85993f＋ret 4／**FUN_6f7ab2d0 46B 新登记**＝call 7a77a0〔E16-⑥ 8851b0 callers join〕＋同形站 0x6f7ab2ef＋ret 4；0x6f7ab300 邻座同模板第三包装〔沿留〕）＋**0x6f950b70 名域读出＝"%s_V%d" 格式串＝E16-⑥ 885240「TD」标签精化（站值钉零改动）**＝〔E17-⑥〕eh 元素对＋885110＋0x6fa68fc8（REA catalog 缺函双笔零桥补位＝8850f0 23B 元素 ctor 12B 零填／8851a0 5B jmp→885bb0／885110 8B mov [ecx],0x6fa68fc8；**0x6fa68fc8＝Client::Library 抽象接口 7 槽全 purecall vtable COL 0x6facfeac TD .?AULibrary@Client@@**；standalone 0x6fa68fe8 slots[0..12]＋COL/TD re-pin；"WardenClient.cpp" 串 @0x6fa6901c join）＝〔E17-⑦〕FUN_6f7ad9d0 121B＝**BattleNetChat::Create 工厂**（SEH 帧＋Ordinal_401(0x1050,"BattleNetChat.cpp" 0x6fa5d3dc,0xbd) 站 0x6f7ada09＋FUN_6f7a55f0 构造＋null→0；对象尺寸 4176B）＝〔E17-⑧〕0x6f866fa5 孤儿壳正名（resolve not_in_procedure 负观察＋零桥 [0x6f866fa0,0x6f866fae) 14B 全形＝push esi/push 0x10/mov esi,ecx/call 83da70/mov eax,esi/pop esi/ret＝**83da70(this,0x10) 16B 记录序列化壳**；E16-⑧ 第二 E8 直调站归属闭）＝〔E17-⑨〕DAT_6fbee698 全谱＝census 77 站（形谱 8B0CB5×72/8B34B5×4/8B3CB5×1＝绝对 SIB scale4 桶头读；**写站零命中**；77/77 前驱 call FUN_6f157840 @site−8 lock 协议形）＋ev45-f resolve 77/77 零 isError→**76 容器函数**（FUN_6f7914c0 唯一双读 {0x6f7914f2,0x6f791581}；71 站 0x6f79 BN 带＋6 站 0x6f7a/b 带 {7ab7c0,7ab890,7ad060,7af8e0,afd40,7b1a40}）＋在档 join 四件全命中（7925f0 站对合 0x6f792621/0x6f792624／794870／790430／791920）＝〔E17-⑩〕0x664 异带三件 join 收口零重证（E16-⑨ 异带面闭维持）＝验证（定向；全量未跑〔多窗口令 2026-12-05〕）＝纯取证零 crates 无 cargo 门＋探针 70/70 双跑同哈希＋行尾守恒（e0341.md 盘面 CRLF 追加 76 行 CR==LF 前缀 intact；台账/tr-glue BLOBFILE blob LF 构造＋守卫断言）＝账目＝docs/evidence/e0341.md（增补 EV17）＋本台账 R235 节（BLOBFILE）＋docs/tracks/tr-glue.md（前沿行 ⓪235 整行替换 BLOBFILE＋守卫 11 行第 10 行外逐字节不变）＋.zcode/plans/menu-ev37-20261213.md（任务记录新件 LF）＋evidence/jobs/ev45-a..f 六件＋evidence/raw/ 六件＋evidence/parsers/probe_e0341ev37_residues.py＋evidence/summaries/e0341ev37-residues.txt＝探针工作件留 .local/menu-ev37/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R236 起）＝EV17 新沿留 {FUN_6f7b28f0 case 臂族其余臣体（≥50 case 逐体）／FUN_6f7a1640（7b27a0 派发目标）／FUN_6f8472d0（847860 前钩）／FUN_6f885370（885310 变换体）／DAT_6fa69030·DAT_6fa69038 格式串读法／0x6f7ab300 第二 deleting-dtor 包装归属／slot36 体（845fb0 vt 直调目标 ∈{851170,84fcb0,84fd80,84fa10} 待 resolve）／794ad0 上游装载源头／885560 16B hex 串语义消费方}＝按需取证＋(vii)(viii) 运行期维持归他机（NetProvider 实例选择/WardenClient 槽调用语境/Warden 装载时序/DAT_6fbee698 写方时序＝动态面）＋消费侧两件维持不裁定（op 0x09/op 0x05）＋域外登记一件＝save 系 FUN_6f04ea50 读法张力（归 save 域窗复核）＝勘正精化两笔（E16-⑤ 6f0344b0 谓词/E16-⑥ 0x6f950b70 名格式串，证据档原文不回改）＝他窗在途件零触碰零卷入
