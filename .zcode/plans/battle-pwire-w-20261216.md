# 任务记录：BATTLE-PWIRE-W（battle 台账 R418·选集 realize/点击反馈/CGhostImage 契约产品侧接线消费落码窗）

- **窗口**：war3rs battle 线写码窗（ZCode 派工体系·GLM-5.3-Flash）·接棒窗（前身 BATTLE-ORDREAL-EV sess_cd444351 R415/R416/R417 三棒达上限老化卸出·开工 ListSessions=idle 已收班零复活撞车）·2026-12-16。
- **目标**＝兑现 battle 台账沿留「产品侧接线归消费刀」（R413/R414 沿留⑦＋R415 沿留⑧＋R416 沿留⑥ 同面）：把已闭合的选集 realize/点击反馈/订单 realize 契约（e0213 增补 R398 点击链/R415 返值域·折叠器·250ms 节流窗·缺省值/e0313 系 R400 CGhostImage 九槽/R416 聚合终表/e0318 R417 位业务名）接进 crates 产品侧；契约与现役模型不闭合的面登记不落码。
- **证据 ID／依赖**：E-0213 增补（CTARGET-TAIL-EV R398 ctor/vt＋CLICKCONFIRM-EV R399＋CTARGET-TAIL-EV2 R400 九槽＋BATTLE-REALIZE-EV R407/R408 比较值装配＋BATTLE-ORDREAL-EV R415 返值域/折叠器/门内表/勘误⑥＋R416 CGhostImage 聚合终表）＋E-0318 增补（R417 五位归名终表）＋E-0279/E-0250/E-0313/E-0094 join 面（零重证）；零 REA job（桥状态未触＝纯消费窗零取证）；基准哈希 Game.dll e04d1716603c…d0c3a（套件字节门断言·testdata 在机）。
- **开工对账**＝fetch 后 HEAD=b116ff17=origin/main 同点（调度基点 d8db691d 后班中多笔落库·RENDER-TAIL4-EV R124 先落零交集）；台账真身末节现读 R417＝取号 R418 零撞号；前身窗 idle 收班核过；盘面 M 五件（audio/render 共享档）＝BLOBFILE 陈旧工作树基形态零触碰；同批并行窗（AUDIO-R1BIND-EV/PREFS-ERRARCH-EV/RENDER-TAIL4-EV/RENDER-MTX3-EV）台账与文件面零触碰。
- **实现范围**（落码三件面·crates 触及五源件）：
  1. `crates/war3/src/game_input/unit_ack.rs` 增补＝`ack_fold`（FUN_6f33dea0 {0→0,1→1,3→2,其他→4}）＋`AckOutcome` 返值域终表（−1=域外防御死值→None）＋`AckThrottleTable`（FUN_6f33d980 门内表 250ms 节流窗产品面·register=now+0xfa/remove/deadline/gate_open；表基/掩码 BSS 运行期件只锚不建模）＋勘误⑥② 落名（`FN_AUTOCAST_CLICK`→`FN_YESATTACK_CONFIRM` 0x6f6735c0；`FN_AUTOCAST_CLICK_TRUE_HOST` 0x6f673620；`ConfirmArm::AutoCastButtonClick`→`ConfirmArm::YesAttack`；站 0x6f67362a 归属注记）＋`FLAGS_5C_NAMED_BITS` 五位名终表（R417）＋`ClickSession::rotate`（FUN_6f66b440）＋锚十一枚＋THROTTLE_WINDOW_TICKS=0xfa。
  2. `crates/war3/src/game_input/layout_anchors.rs` CGhostImage 段＝R416 聚合终表落码（TYPE_ID '+wgh' 0x2b776768/ctor 0x6f6bc900/主 vt 0x6fa50c78 26 槽全表逐值/字段带锚 16 偏移/word+0x48 位域收敛/双借出体/Position vt 8 槽/模型 set·get 对偶八锚＋模块内测 ghost_image_layout_shape）。
  3. `crates/war3/src/game_input/selection.rs` 选集比较基值＝R408 定谳①段1（`selection_compare_base`＝[unit+0x5c]&0xc0000000→−100000 沉底否则缺省 0）＋`BSS_CONSTANT_SLOTS` 六槽＋`FN_SELECTION_COMPARE_ASSEMBLE` 0x6f674250＋模块内测 selection_compare_base_rule。
  4. 套件＝`crates/war3/tests/unit_ack_e0213.rs` 扩（t10–t13＋Game.dll 字节门助手）＋`crates/war3/tests/battle_ghost_layout_e0213.rs` 新件（主 vt/Position vt dword 逐项字节门·语料缺席整段跳过）。
- **登记不落码**＝FUN_6f6a0180（0xa0013 发送体）记录缺省值语义（byte 0xff／+0x40/+0x44 缺省 0·E-0213 L343「+0x16」勘误候选→记录 +0x18）＝order_error.rs 无发送体记录装配模型；FUN_6f271290 走查产品面/0x6fbe4f10 批量旗＝引擎侧维持。均入 e0213 消费注记三＋台账 R418 节。
- **未决项（沿留移交 R419 起）**＝①R415/R416/R417 沿留余项原样（FUN_6f33ddd0 vt 承载／节流表运行期初始化链〔他机〕／0x6fbe61c4 前置门业务名／CGhostImage +0x38/+0x3c·word+0x4c·bit8 语义〔他机〕／CControl 共享族六体〔E-0178 域窗〕／bit25 armor 门语义分界〔他机〕／置位薄桩 caller 面／42 击彩蛋服务端链〔他机〕）②FUN_6f38b940 右键分派带接入对局帧/GUI 宿主（待对局帧宿主域窗）③发送体记录装配域窗（FUN_6f6a0180 登记面）。
- **验证结果**（只认实际输出·多窗口令＝定向套件＋触及面 check，全量未跑）：
  - `cargo test --workspace --test unit_ack_e0213`＝**14/14 ok**（t10–t13 新增四件全绿）
  - `cargo test --workspace --test battle_ghost_layout_e0213`＝**2/2 ok**（新件）
  - `cargo test --workspace --test order_error_table_e0213`＝**12/12 ok**（同域回归）
  - `cargo test --workspace --test game_input_e0094_e0213`＝**23/23 ok**（首轮 17 红＝TEMP 根写盘 code 5 环境红·在档配方 TMP 重定向子目录复跑全绿·非回归）
  - `cargo test --workspace --test battle_input_e0335`＝**16/16 ok**（layout_anchors 消费域回归）
  - `cargo test --workspace --lib selection`＝**26/26 ok**（含新 selection_compare_base_rule）
  - `cargo check -p war3 --lib`／`--test unit_ack_e0213`／`--test battle_ghost_layout_e0213`＝零警告 rc=0
  - rustfmt 五触及件 `--check`＝两件 NEED-FIX 即修后全 CLEAN
  - 既有红注记＝`melee_stopmap_e0269` 编译红（TriggerJournalOp 新枚举臂未覆盖·8ddfbf57 用户手开窗引入·非本窗面·按多窗纪律未代修；全目标 check 时撞见）
- **账目**＝docs/evidence/e0213.md 消费注记三＋docs/evidence/e0318.md 消费注记＋.zcode/plans/battle-parity-ledger.md R418 节＋docs/tracks/tr-battle.md 前沿行 R418 置顶（三共享档 BLOBFILE 自落位前一刻 HEAD blob 纯 LF 重造·显式 --base）＋五源件＋本记录＝工作件留 .local/battle-pwire-w/（增量件/blob 件/tmp/test 日志）不入仓；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件零触碰零代修零卷入。
