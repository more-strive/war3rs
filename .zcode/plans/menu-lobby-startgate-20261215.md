# 任务记录：屏 11 开始门槛＋翻向门勘正落码窗（STARTGATE-W，2026-12-15）

- 窗型：写码刀（用户报障消费）。轮号＝menu 台账 R392。模型 GLM-5.3-Flash。
- 报障原文：「当我切换到队伍2的时候，队伍1并没有增加人，队伍2并没有减少人，而且对方队伍没有选人也不会有提示"必须选一个人"」（附 DotA v6.83d 大厅截图）。

## 目标

1. 大厅「开始游戏」补原版阵容校验门（缺提示＝主报障）。
2. 排查「切换队伍不重排」报障（次报障）。
3. 顺手勘正在库证据指出的翻向门转录错位。

## 证据 ID 与依赖（查库先行，零新 REA job）

- **E-0338 S6「StartGame 臂收口」**（e0338.md，R208 勘正注记保留面）：`FUN_6f2dc570`＝网络槽门
  `FUN_6f30e890`＋TeamSetup getter `FUN_6f2821e0` 门→阵容走查 `FUN_6f287280`（9B 步长；`[+2]==2`
  占用计数；`[+4]` 队伍号；`==0xc` 裁判队计数；跨队混杂位）→`FUN_6f2820b0` 门→非法阵容三支
  （单占用∨占用−裁判<2∨同队多占用）→取串＋`FUN_6f29e8f0` 弹窗 (0,0,0,4,0)＝不放行；合法支才
  清焦点位＋通知转发。三支串＝`evidence/summaries/e0341ev3-six-anchors.txt` S6.illegal-strings：
  `NEED_MORE_THAN_ONE`(0x6f9830d8)／`NEED_AT_LEAST_TWO`(0x6f9830ec)／`NEED_MORE_TEAMS`(0x6f983100)。
- **E-0321 增补 Q3 翻向门**（e0321.md）：`FUN_6f29eac0` `btn.bottom − popup_h > 0`（y-up，原点＝
  屏底）⇒ 向下弹出，否则向上翻折。
- **E-0321 增补 Q2／E-0329⑤**（在库引用）：势力分组排布 `FUN_6f2998f0` 双路；权限矩阵
  `FUN_6f282960` Team 使能＝`(!is_custom_forces && can_edit) || is_local`（自定义势力下仅本机槽
  可改队）。
- **语料**：`GlobalStrings.fdf` 三键原文（机械截取）：NEED_MORE_THAN_ONE＝「为了开始游戏，你必须
  有一个对手。」／NEED_AT_LEAST_TWO＝「必须有至少两个非观看者玩家才能开始游戏。」／
  NEED_MORE_TEAMS＝「所有玩家现在都在同一个队里。|n|n必须有至少两个不同的队伍才能开始游戏。」
  用户转述「必须选一个人」＝单占用支 NEED_MORE_THAN_ONE（单人开局即命中）。
- 语料核（DotA v6.83d w3i 机械解析）：is_custom_forces=1＋fixed_player_settings=1＋team_count=2；
  势力＝The Sentinel（红，槽0..4 team0）／The Scourge（绿，槽5..9 team1）；10 槽全 Open；
  近卫槽 race 位码 4（暗夜）／天灾 8（不死）。

## 报障①（换队不重排）排查结论＝链路正确，报障无法静态复现

零桥机械实测（临时诊断件，收刀已删）：真语料 Scene＋DotA meta 全链（TeamButton 点击→弹窗→
选项命中→`rec[4]` 回写→势力分组重排）**两向全通**：房主行 1→2 迁入天灾组（第二势力标题下、
组首），2→1 迁回近卫组原位。截图态＝房主行已入天灾组（第一组 4 行＋第二组 6 行）＝**换队成功
后的正确排布**（红/绿势力标题、蓝队色、暗夜/不死种族全对位）。

报障①按原样（字面方向：队伍 1 增人／队伍 2 减人＝2→1 向）无静态失效路径；`host_sync_slots`
只广播不回写本地、合成每帧按 `chat.slots` 重算、press 与合成同源定标。**沿留**：若用户复测仍现
不重排，须给确切点击序列（哪一行、哪个方向、初始态）归下一窗取证。已修的翻向门错域（窗宽当
比较域）曾使近屏底行的下拉翻折判据失真，属同面真实缺陷一并落码。

## 实现范围

1. `glue/teamsetup.rs`：新增 `start_lineup_violation(&[SlotRecord9B]) -> Option<&'static str>`
   ——S6 三支判定（占用 `[+2]==2`；裁判队 `==0xc`；跨队混杂位只计非裁判队玩家）。三支条件→
   三串的逐支绑定＝S6 原文条件序×三串指针序对应＝转录读法（原版体级支序未逐，不符归勘正窗）。
2. `menuflow/assemble.rs`：`lan_error_strings` 增装三键（`GlobalStrings.fdf`，产品 `resolve_str`
   同链）。
3. `menuflow/runtime/lan.rs` `(11,0)` 臂：门槛前置——非法支 `show_lan_error(key, None)` 弹窗
   （留屏 11）＋`continue` 不武装倒计时；合法支走原武装面。前置「网络槽门 `FUN_6f30e890`」
   （NONE 哨兵玩家记录门）＝产品无对应记录带面＝登记不承载。
4. `menuflow/lan/teamsetup_ui/{press,popup}.rs`：`flip_y0` 比较域勘正——窗宽
   `host.c[2]−host.c[0]` → host 底沿 `host.c[3]`（px-down 等价形＝host 底沿−按钮底沿>menu_h）。
5. 测试前置：内部 e2e 六处 StartGameButton 点击点补 `admit_second_occupied`（槽 1 置电脑占用并
   强制异队——原 e2e 全 solo 开局，门槛落码后按原版语义被拦属正确行为）。

## 验证结果（定向；全量未跑〔多窗口令〕）

- 新套件 `lan_startgate_e0338` **3/3**（T1 三支判定矩阵／T2 三键语料原文钉值／T3 DotA 真语料
  换队重排两向链）。
- 库内测 `menuflow::lan::teamsetup_ui::tests` **13/13**（含新增翻向门双支判别
  teamcolor_popup_flip_gate_uses_host_bottom_domain）。
- 库内测 `menuflow::lan::tests` **16/16**（e2e 六点击点已补前置）。
- 同域回归：menu_chatroom_countdown_e0341 25/25·menu_chatroom_teamsetup_e0321 6/6·
  menu_lobby_dropdown_e0321 4/4·menu_teamcolor_geom_e0287 6/6·menu_lan_e0325 8/8·
  menu_input_scrollbar_e0325 4/4·menu_chat_scrollbar_e0325h 6/6·menu_chat_hist_e0325 12/12·
  ctrlrt_kbdnav_e0094 19/19·menu_focusvis_e0325 5/5·menu_tabring_e0325 6/6。
- `cargo check -p war3` 绿（仅他窗在途 maplist.rs 一条 unused import 警告＝非本窗触碰）。
- 触及八文件 rustfmt --check 绿。

## 未决项／沿留（移交 R393 起）

1. 报障①若用户复测仍现不重排＝须确切点击序列再取证（本窗零桥两向全通）。
2. 槽色域候选：DotA 近卫首槽色＝蓝（`parse_map_lobby_meta` `color=pnum`）vs 原版红（pnum−1）——
   初始槽位推导体本属 E-0287 消费注记三未决④沿留，本窗零改，归其归属窗。
3. E-0338 S6 网络槽门 `FUN_6f30e890`（NONE 哨兵 0x4e4f4e45 门＋玩家记录 stride 0x304）产品面
   登记不承载。
4. 三支条件→串绑定＝转录读法（S6 条件序×指针序）；原版支序未逐。
5. 注记四沿留②（内嵌 CMenu 族近屏底翻折体未取证）不变＝同门形工程承载继续沿留。

## 账目

- `docs/evidence/e0338.md`：S6 消费注记（LF 原子追加；首追被 bash 剥反引号损三段，已脚本修复）。
- `docs/evidence/e0321.md`：消费注记五（CRLF 原子追加）。
- `.zcode/plans/menu-parity-ledger.md`：R392 节（LF 追加）。
- `docs/tracks/tr-glue.md`：前沿行插入。
- 码面八件：`glue/teamsetup.rs`、`menuflow/assemble.rs`、`menuflow/runtime/lan.rs`、
  `menuflow/lan/teamsetup_ui/{press,popup,tests}.rs`、`menuflow/lan/tests.rs`、
  `tests/lan_startgate_e0338.rs`（新）。
- EVIDENCE.md／TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（battle/worldrender 台账、
  e0223/e0333、tr-battle 等 M 件）零触碰零卷入。
- 探针/临时件：临时诊断测试已删；`.local/startgate-w/fix_e0338_append.py` 留盘不入仓。

---

## 补记（R395 勘正回退，2026-12-15）

- 本任务记录「实现范围 4」与验证面的翻向门勘正内容**作废**：`LayoutRect.c` 约定＝
  `[下, 左, 上, 右]`（`menuflow/lan/subscreen.rs` root_rect 档头＋`assemble.rs` host 构造双证），
  `c[2]−c[0]`＝高度域——原承载 `flip_y0`（`host_h_px=host.c[2]−host.c[0]`）即 E-0321 增补 Q3
  证据形的正确 px-down 等价，R392 把它当「窗宽误用」改成 `host.c[3]`＝改错。R395 已回退
  press.rs/popup.rs 至原门形，翻向门测试按正确域重钉（宽 800×高 600 host：向下支 530+59.3≤600／
  向上支 590+59.3>600）。
- 本记录其余内容（开始门槛三件、测试前置、同域回归读数、账目）不受影响照旧；验证读数追加：
  teamsetup_ui 内测 13/13（重钉后）＋lan_startgate_e0338 3/3＋menuflow::lan::tests 16/16。
- 教训：改共享几何原语前先核 `LayoutRect.c` 四元约定（两处档案明载，勿凭 `[x0,y0,x1,y1]`
  惯性读）。

---

## 续节（R397 换队槽位重派落码，2026-12-15）

- 用户 AskUserQuestion 三问裁定：①行移了但仍有问题 ②原版换队后**队伍1多一行、槽数不变**（DotA
  守恒 5+5）③先出新包再测。＝报障①真因＝原版换队＝**槽位重派**（玩家占目标势力首个空槽、源槽
  回 Open、全体 rec[4] 不动），我们旧承载 rec[4] 字节写＝组形状 4+6 与原版 5+5 不同。
- 零桥定谳（探针 `.local/startgate-w/probe_teamapply_{family,ident,move}.py` 留盘）：队伍申请链
  `FUN_6f28ccb0`→`FUN_6f286670` 双路（自定义势力排布门 `FUN_6f282ad0=[+0x28]&1` 真＝移槽；
  假＝直写）＋`FUN_6f281df0` 目标槽查找＋`FUN_6f282ea0` 移槽原语＋`FUN_6f281920` 观战簿记＋
  `FUN_6f286a90` 广播尾——全貌见 `docs/evidence/e0321.md` 消费注记六。
- 落码＝`apply_team_change` 原语＋`apply_popup_selection` Team 支（整笔拒绝＝VisualOnly）＋
  `host_session` TEAM 申请同原语＋`HostSession.custom_forces` 创房带入。color/race/handicap
  随移支等五件沿留见消费注记六。
- 验证＝`lan_startgate_e0338` 4/4（T3 重写＝移槽钉值：源槽回 Open 五字节形、目标槽继承色/种族、
  全队 rec[4] 守恒 5+5、双向环绕回位；T4 分支矩阵：标准直写/无观战槽拒/电脑转观战拒/满员拒/
  固定槽拒/环绕查找）＋menuflow::lan 38/38＋teamsetup 内测 13/13＋同域五套件全绿＋cargo check
  绿＋触及九文件 rustfmt 绿；全量未跑〔多窗口令〕。R395 勘正后翻向门保持原承载。
- 出包：用户批准（AskUserQuestion）＝本节提交后 `package-milestone` 复测包。
