# P1 Glue/UI 页面纵向班·登记面双刀（2026-11-16）

## 目标

按「P1 Glue/UI 页面纵向实现」任务口径（每页八面：资源装载/FrameTree
布局/文本字体颜色贴图/焦点和命中区域/输入事件及状态转换/音频槽位/失败
和返回路径；只有证据闭合分支写行为代码，其余 Pending/Unsupported），
落页面纵向的**机器闭合登记面**与**失败路径结构化承载面**，并以纵向
集成测试钉死优先级 1-2 干线。

## 证据 ID（全部既有，纯消费零新 REA job）

- 页面域：E-0008/E-0059③（构建/工厂链/SetScreen）、E-0010/E-0116/
  E-0222/E-0216（FDF→帧树→布局→DrawList）、E-0224/E-0217/E-0135
  （文本/贴图）、E-0029/E-0129（音频槽/过渡编排）
- 输入域：E-0094④/E-0169⑤（键盘焦点/kbdnav 刀 9206771）、E-0101/
  E-0102（fire→槽3 分发链）、E-0114/E-0120/E-0121/E-0122/E-0123/
  E-0125/E-0126（逐屏 case 表与延迟切屏闭环）
- 弹窗族：E-0126⑤⑦（VR OK 失败面/孪生对响应分支）、E-0114/E-0121
  （MM kind 分流族）、E-0064（Options 槽11）、E-0122（SP 档案族）、
  E-0229⑤（Skirmish Play 失败面）、E-0165（CLoading 装载态门 0x80）、
  E-0167/E-0192（对局内 ESC 族 0x100/0x400）、E-0123③⑤（SHAPE_ONLY 行）

## 资源/REA 依赖

零新 REA job；查库消费。语料 testdata/WarcraftIIIFrozenThrone（Game.dll
`e04d1716…` 动前核哈希，测试内钉）。

## 实现范围

- 刀1 `crates/war3/src/glue/pageface.rs`（新）：15 屏 PageFace 逐页八面
  （FaceState Closed/Pending/Unsupported）+runtime_faces 面外缺口（LoadingBar
  进度/版本戳/BN 使能门/地图列表/槽55 九屏缺口等）+单一源派生（fdf/class
  派生自 builders/vtables 不复制）；与 matrix §2c 文档视图互引不重复。
- 刀2 `crates/war3/src/glue/popupface.rs`（新）：REQUEST_SITES 16 行
  （窗型可辨调用点：glue 屏 12+对局内 ESC 4）+RESPONSE_SITES 5 行
  （孪生对+MM kind 分流形状）+SHAPE_ONLY 3 行（取证定点）+DISPLAY_PENDING
  显式声明（FUN_6f090b00 逐体未取）。
- 刀3 `crates/war3/tests/pages_vertical_e0008_e0101.rs`（新）：leg_a 登记
  面↔case 表 handler VA 逐行同址互证；leg_b Title→Loading→MM（Title 纯代码
  屏/Loading 零 case 拒路由/MM 槽55 12 域/音频槽钉值 Title NULL+MM
  GlueMusic）；leg_c SP→Skirmish 干线（case0x19/0x1a 消费链+Play 失败面
  弹窗行+离场旗标）+Options OK 回环；leg_d VR/LS 失败路径+Cancel 直切族。
- `glue/mod.rs`：两模块挂载+档头四行（共享文件仅本刀行）。
- 登记联动：e0101/e0126 档尾消费注记+TRACKS TR-GLUE 已落码行。

## 关键结论（本班查库定谳）

1. **鼠标命中面=全页共性证据空洞**：E-0101 事实⑥ 反证（FUN_6f149710
   xref 池=键盘×3+TAB×1）+fire 入口=控件槽4 纯虚槽（E-0102⑤）⇒ 鼠标
   点击→激活→fire 调用位未定位（E-0101 未决⑥）；槽19 真体=事件结构
   非点测（E-0094⑤ 收口）。15 屏 hit_area 恒 Pending，测试钉死无页冒充。
2. **§2c.3 A2「扩屏九屏槽55 对表」=取证刀**：九屏槽55 装载体字段偏移
   证据不在库（E-0166 仅 MM/SP/SS+E-0165 Loading 四屏在表；e0123/e0125/
   e0126 零字段对表）——pageface runtime_faces 逐屏显式登记，归取证窗。
3. **弹窗族调用面值域闭合**：窗型 {0x20,0x80,0x100,0x200,0x400}（0x20
   仅现于响应分支联机形）；内部构造/显示链未取=Pending 不冒充。

## 未决项（沿留/新登记）

- E-0101 未决⑥（fire 虚调用位枚举）=鼠标命中面解锁前置（取证窗）。
- E-0121 未决④（窗型 0x100/0x200 差异）+FUN_6f090b00 逐体（取证窗）。
- 扩屏九屏槽55 字段对表（取证窗，§2c.3 A2 候选）。
- Skirmish 地图列表内容填充链（查库零命中=本班新登记空洞）。
- 其余 runtime_faces 各页条目（版本戳帧/BN 使能门/LoadingBar 生产方/
  注册表落盘/Play→装载 handoff 等）均在 pageface 逐页登记。

## 验证结果（冻结 worktree 单变量，共享树他窗在途破 lib）

- 冻结树两轮：451c71e3（+本刀）与 30a95df7（+本刀）：
  - 模块测试 8/8（pageface 4+popupface 4）；
  - pages_vertical 4/4；
  - 回归：glue_cases_e0144 23/23、screenmgr_closure 7/7、
    screenmgr_ext 11/11、screenmgr_loading 6/6、slot55_loading 11/11、
    p1_menu_chain 6/6；
  - rustfmt --edition 2021 clean；clippy 本刀三文件零新警
    （203 条既有基线全在他文件）。
- 主树 `cargo check -p war3 --lib` 被他窗 game_input/winit_host 在途
  改动阻塞（E0599×4，非本刀文件）——按多窗纪律冻结树验证，不代修。

## 续刀（2026-11-16 同日第二班；基 e8d84e04）

- **刀4 装载纵向**：`tests/loading_vertical_e0212_e0121.rs` 3/3——MM
  case0x16（全局请求 2+延迟 1）→case0x19 消费==1 跳过（E-0121② 载入流
  自管）→game_session Booty Bay 装载成功→启动体成功支桥
  set_screen_with_audio(1)+音频过渡（E-0212 事实A 装配序）→WaitWorld→
  ExitToMenu 三段→HUD screen_enum=2→回 MM；失败支缺档不切屏（289 失败
  锚位形）。
- **刀5 SS case0xe 通道**：GlueMgr 域面板字段+`route_ss_team_color(
  player_count)`（CaseRouted 通用路由+close_from_score_screen 四内层序
  +空谓词门早退+ExtEvent::TeamColorClosed）=§2c.3 B 类实装。
- **pageface 联动**：Loading「对局装载流→屏1 接线」Pending→Closed
  （成功支桥=既有 canonical API+纵向测试承载）；SS 失败面提及执行面。
- 验证：loading_vertical 3/3+pages_vertical 4/4+module 20+screenmgr
  closure 7/ext 11+game_session 8+p0_pages 5+preview_runtime 19+kbdnav 7
  全绿（主树，他窗 e0096/e0217/e0224 docs 在途未触）；clippy 零新警
  （route.rs 8 参警告=既有未触）；rustfmt clean。
- 消费注记：e0194.md 档尾。

- **刀6 微刀（同班收尾）**：MM 延迟写前置序执行形状——
  ScreenEvent::DelayedPreamble（守卫门开→注销×4+音频 fire 0x17→写字段，
  E-0121② FUN_6f2e4470 内序；targets 既有锚消费，此前仅 `let _` 占位）；
  pages_vertical leg_e（恰一次+先于 DelayedWrite 次序）。
