> **事件特效 v1——命中火花 + 死亡消散（2026-11-07，第二百八十刀，轨道⑧——余量池评估后的首件，骑既有事件轨零新协议）**：`GameEvent::Damage/Died` 早已随帧下行（A5 音效在消费同一条轨）——v1 不等模拟线事件族语义扩展。**探针定案**（mdx scan + mpq list 实证）：命中=`Abilities\Spells\Human\HolyBolt\HolyBoltSpecialArt.mdx`（war3.mpq，PRE2 粒子），死亡=`Abilities\Spells\Human\Resurrect\Resurrecttarget.mdx`（RIBB 飘带，灵魂升腾题材正合）。分层：① `ModelRef::Fx(FxKind)` 变体（impostor 缓存分键不撞单位）+ `app/fx.rs`——事件消费（deltas 守卫同 audio）→ 瞬态表 {kind,at,since_tick} → `sync_fx` 系统：elapsed=(tick-since)×50ms 过期即删、帧桶渲染（序列[0] 一次性时轴钳尾）、z 压单位之上（+0.002）、位置=消费时刻实况坐标（死亡当帧实体已删=如实跳过不闪错位）；② `FxSupply`（默认档定义，宿主无窗口依赖）+ `ModelSupply.fx`（fx 先摘走再 move 给单位层）；③ models.rs `canvas_handle` 抽「缓存→句柄」共用泵（单位/特效共用，LRU 逐出同步摘句柄）；④ w3cli `load_fx`（路径定死，缺图逐档降级）。**验证**：w3render 204/255(window)（+1 fx advance 测：同 deltas 不重触发/新代消费/查无坐标跳过）+ clippy 双档 -D 0 + fmt；探针测 2（+特效两档装载断言 + **命中特效第 3 桶画布 >200 粒子像素锁**——headless 主证据）；冒烟无伪影判读（无黑框/错位/残影）。**余量**：视觉瞬态捕获（镜头跟自英雄、战斗多在中路——demo 驱动参战或观战镜头跟随战斗单位归后续）、攻击动画帧同步特效/施法爆发（等事件族语义，**rea-agent 定点逆向可加速**——用户已装）、特效音画同步。

# war3rs 分批开发路线

日期：2026-11-04 ｜ 基线：截至第六十一刀（M4 收官；M5 十分项全 v1；M6 的 4.1/4.2/4.4 v1，2026-11-04）

本文是 ARCHITECTURE.md §7 里程碑表的**近期展开**——回答"接下来按什么批次开发"。
架构规范与验收标准以 ARCHITECTURE.md 为准，决策记录在 docs/adr/。
**每完成一批，回来更新对应条目的状态列。**
**多窗口并行开发**：先读 [PARALLEL.md](PARALLEL.md)（轨道分类 + 占用表）——认领后开工，避免互踩文件面。

---

> **双破拆分+ROADMAP 补账 II+§四刷新 II（2026-11-09，第三百四十五刀，⑥+⑤ 服务刀——本刀自身块）**：file_size 双红均系本会话 341/344 推破（game.rs 807→hero_panels 三件迁 hero.rs 主题归位 724/210；art.rs 803→内联 mod tests 外移 art/tests.rs 471/333，332 input/tests.rs 先例）——**定向门禁漏跑 w3cli 侧 size gate 的 123 刀教训重演自记**（跨 crate 推文件者必带 file_size 验证）；335–344 十刀增量集中补账（含本会话 338/341/344 三刀自欠）；§四面谱快照 II。提取事故记档：括号配平被 JASS 原始字符串内 `}` 骗（提前截断成 26 行碎片）——块界锚定改「下一顶级项/闭括号行」后成。
> **A3d 余量·出手声消费（2026-11-09，第三百四十四刀，轨道⑨——AUDIO §4.6 翻案注记数据面的消费半边；本会话）**：`SoundReq::Swing`+`fire_swing`（SWING 冷却 30 帧）+**`entered_attack` 纯函数**（迁入沿：前值在册且非 Attack、现值 Attack——**首见不算**，连接首拍成群在攻不重响）+sync.rs gen 拍动作码差分（prev_action 整拍重建防表涨）+art.rs 探针臂走 `attack_swing` 简式（裸 Attack1/2=主流 43 行；类行〔AncientProtector 独家〕与远程档记余量）。随刀卫生行收 341 漏网 type_complexity lint（HeroScanRow 别名）。隔离区 clippy 盲区实录：他窗 lint 债先炸依赖、自己 crate 没轮到——隔离法救编译红救不了 lint 债。
> **G6 升级链 S00x 皮肤段定案锚（2026-11-09，第三百四十三刀按提交序，轨道④+⑤——自号 342 撞 bc64a91；339 lint 债随刀收口）**：勘察定案（GAMEPLAY G6 行档案）——图内 S00x 皮肤技 36 技全为**纯面板**（Acha 聊天万能声/AUin 物品栏变体/AOae spellbook 三锚钉死）：升级链的引擎语义=零行为，实际数值效果=壳 DataA2/3 属性加动组（339 锚）+重生档随 180（340 声链 e2e）。玩家侧升级入口按（A0OT 持有者/升级按钮按）未定案——挂 REA。
> **G2 余量·普攻杀树 sim 腿（2026-11-09，第三百四十二刀，轨道⑪——combat 攻击目标臂解树第一段；提交序勘误：4a610da 同刻后落实占 343）**：`World::order_attack_destructable`（Hero|Script 可理闸+界内∧存活，Melee/Ancient 拒）+决策拍分支（`Act::AttackTreeAt/ApproachTree` 新变体；射程比较与出手拍同口径；树死清目标/弹队列）+combat 全链（Windup/Projectile 目标域 `TargetRef{Unit,Tree}` 化域、release_tree 出手/接弹/BAT 同通道、apply 树梗 raw 直截臂走 damage_destructible 单源——死亡增量/翻格/下游增量自动随流）+互斥令断清两趣+吞噬折叠 Unit 路径 4B 逐位不变（160 旧测全绿）+Tree 路径附 tag byte+server view.rs 朝向投影。假设档记档（挂 REA/真机终审）：raw 直截无甲减免/暴击 PRD 对树不握/接弹缩放略/追近直线无绕路。测试 attack_tree.rs 六锁。**第二段（Order 变体+playback to_sim_order+server wire/ingest+桥/VM 入口）等 playback.rs 他窗在途刀收口后另刀**——proto 枚举加变体必红透穷举 match。
> **S6 属性页余量·英雄战斗属性四件下行（2026-11-09，第三百四十一刀，轨道⑩ 数据半边；本会话）**：333 自记余量兑现——HeroPanel 尾追 `damage (u32,u32)`/`armor_deci ×10`/`move_speed ms`/`level`：**面板不重算、与战斗数学同源**（世界 UnitDefinition 活值〔装备折定义单点真值〕/TICK_SECONDS 回环/VM GetHeroLevel 单源〔与 340 新落私有版撞名 E0592，删自版升彼版收口〕）。e2e：data() 锚 13-14/2.0/270 回环+AddHeroXP 200→2 级。w3render 三件字面量 `..Default::default()` 机械臂。主树被 combat 窗 TargetRef 在途双挡→**冻结 worktree 验证**（327 配方二用）；顺带揪出 328 playback 落库漏臂（HEAD 红，在途窗已带修未落）。
> **G6 升级信使壳透查消费链 e2e（2026-11-09，第三百四十刀，轨道⑪）**：bridge e2e——升级信使（AOre 档 180s）出生入册/声表/台账/复活闭环全链断言；基础档负档前置件（337 消费侧）。
> **G6 投透镜勘察反转固化（2026-11-09，第三百三十九刀，轨道④）**：objdata spellbook 语料锁——图内 S00x 系壳技 DataA2/3 = 属性加动组（非技能面板）；spellbook_corpus.rs 增测分布三锚钉死。随刀：abilities.rs 796 行贴顶拆新文件。
> **G3 物品 CD 整链验证锁（2026-11-09，第三百三十八刀，轨道⑪——本会话）**：引擎链勘察实证已全通（313 CD 源定案+hero_cooldowns 物品 join+UseItem→cast 完成置 CD），唯零测试锁。cooldowns_items.rs 两测（with_abilities 生产管道 4s→80 tick）：全周期（占格零行→用后起表→**CD 中复用不重置**〔order_cast 冷却闸=BKB 语义〕→到期归零→复用重启）+CD 挂技能码随物品移格（SwapItemSlots 后剩余迁移——per-instance 细分归 ADR-0015）。GAMEPLAY G3 行补注。
> **G6 真图复活 e2e——基础信使负档定案（2026-11-09，第三百三十七刀，轨道⑪）**：serve_map_courier.rs 增测——买信使→一击致死→台账两态断言→2800 拍快过→**负档定案：基础信使 h014 无重生语义（重买制）**（升级信使 AOre 档=340 透查）。号位勘误随刀：e6159ce 自号 334 按提交序实为 335。
> **实时窗调试 FPS 计（2026-11-09，第三百三十六刀，轨道⑩ 基建件）**：app/fps.rs——FpsTitle 资源+refresh_fps_title 系统+frame_stats 纯函数（0.5s 节流双口径：fps+每帧毫秒——渲染瓶颈 vs 20Hz 插帧断流分辨）；墙钟只写标题栏观测面不回写模拟（§5.5 报告侧）。2D/3D 两档共用，app.rs 四缝走 hash-object 暂存。
> **G6 复活链 sim 腿（2026-11-09，第三百三十五刀按提交序——自号 334 撞 a278bb0 docs 补账，079c4b8 勘误在案；轨道⑪）**：329 勘察定案的引擎兑现——w3sim world/reincarnation.rs 新域：死亡快照台账（清理拍死者一律入账、对量 64 挡最旧逝者、决策权在桥、「世界零技能知识」纪律不动）+重生台账（AOre DataA1 秒×20 tick 翻活：世界侧重生——建新体迁 owner/hp 满档/位置=死亡快照；ability_cds 保留〔冷却不因死亡重置引擎口径假设档〕）+桥接消费拍。+w3server 朝向投影等随件。

> **ROADMAP 增量补账+§四起步清单刷新（2026-11-09，第三百三十四刀，⑤ 文档——本刀自身块）**：328–333 六刀增量块全缺的集中补账（各窗欠账据提交信息代录、标注补记；含本会话 330 门禁档刀自欠）；PARALLEL §四起步清单自 2026-11-04 后候选被吃空——刷新为当日占用现实（四 🔨 活窗面谱+face-blocked 余量清单+巡检基线：泄漏 8/8 绿/fmt 红仅他窗在途件/file_size 绿〔input.rs 754 回界〕）。

> **S6 UI 英雄属性页·内容半边（2026-11-09，第三百三十三刀，轨道⑩——SOLO UI「英雄属性页 ❌→◐」；补记：原窗未回写，据提交信息代录）**：`app/hero_page.rs` overlay 域——`hero_page_lines` 纯函数（标题行=三围合成值〔HeroPanel.stats〕+技能册添加序逐行，逐级文案 (code,level) 缺席回退 1 级文案/4CC hex 两级兜底+三态单测）；入口 v1=O 键 toggle+Esc 先关页（原版路径=点头像，假设档真机核对）；攻击力/护甲/移速/等级无下行记余量。随刀体量收口：describe 纯函数（~50 行）外移根 input.rs，app/input.rs 754 回界（O/Esc 段曾顶破 800）。验证：render lib 240 绿+clippy -D 0+file_size 2 绿。

> **S6 热键全家收口（2026-11-09，第三百三十二刀，轨道⑩——SOLO 操作面「热键全家 ◐→全家已通」；补记代录）**：M 点按=移动布防（move_armed 布防互斥族六处点清防，select_input 路由 cast>attack_move>move>框选/点选，Shift 入队尾同款）；S 点按=停止归位（空格=停止的 W1 自创映射退役——点按发 Stop 批/按住仍下移平移，A 键双义先例推广，S 双义首帧 8px 假设档真机核对）；空格=跳最后事件位（alerts.last→snap_to 手动跳解除跟随，真值源=300 警报刀台账；无警报 no-op）。随刀：根 input.rs tests mod 外移 input/tests.rs（§4.1 测试随模块走），247 行回界。验证：lib 240 绿+clippy/fmt/file_size 全绿。

> **S6-W3 物品拖拽·客户端半边（2026-11-09，第三百三十一刀，轨道⑩——328 服务侧全链的续刀，拖拽双半边至此全通；补记代录）**：cast.rs `ItemDrag` 拖拽态+`ReleaseHit` 三态命中面（World/ItemSlot/OtherPanel）+`item_drag_release` 裁决纯函数（换格=SwapItemSlots〔同格=取消〕/世界区=DropItem/非物品面板区=取消——技能格/小地图/商店上松手绝不丢装的手滑保护）；HUD 格按下记拖拽（点击=布防手感不变）、位移超 marquee 6px 撤布防、右键/Esc 取消。describe 补 SwapItemSlots/DropItem 两臂——**328 漏网件**（陈旧 rlib 指纹把 E0004 藏住，clean 重编后复现补上）。余量：拖影视觉/给信使挂 3.4。验证：lib 240 绿+下游 check 0。

> **window 门控面门禁立档（2026-11-09，第三百三十刀，⑤ 文档——默认门禁编不到的 bevy 面补守门员；本会话落刀未回写，补账）**：当日三实证（c62345f `StandardMaterial{depth_write}` 字段不存在于锁定版 bevy 0.19.1 仍落库红/SwapItemSlots-DropItem 双 E0004 漏臂/cd.rs unused lint 存量）同根——`window` feature 刻意非默认（无 GPU 环境可跑纯逻辑），`clippy/test --workspace` 按 default features 编不到 `app/` 整面。四件收口：AGENTS+CLAUDE 双副本（diff 零差核验）门禁行加跑条款、ARCHITECTURE §6.9（成因+命令+w3game/w3cli 同名 feature 余量注）、PARALLEL §四 暗口提示（含「GPU 窗收口前主树 window 档仍红，验证走冻结 worktree 隔离法——88fd0ce/327 同款」注记）。验证：diff --cached 逐行审计恰四件+双副本零差。

> **G6 复活链勘察定案+AOre 重生画像数据腿（2026-11-09，第三百二十九刀，轨道⑪+④；补记代录）**：勘察定案=信使复活的真身是 **AOre（Reincarnation）引擎技能行为**——图内导入 SLK（listfile 删减致 mpq list 不可见、按名 extract 才见）`A29M` DataA1=140s/`A2XL`=180s 与脚本 BRO 倒数 BUO=140/180 互证闭合；A29N/A2XM=Aspb 壳链（DataA1 内含其档重生技）；脚本侧零复活动作（CIO 死亡播报/BRO 纯 leaderboard UI/尸挪泉/路径恢复）。落刀：objdata `abilities/reincarnation.rs` 访问器（code==AOre 族门+data_a 槽读）+真档语料锁五锚（A29M=140/A2XL=180/壳链/非 AOre None/基表牛头 7s 两态）+GAMEPLAY G6 行定案回写。

> **S6-W3 物品拖拽·服务侧半边（2026-11-09，第三百二十八刀，轨道⑦跨层五面 proto+sim+jassvm+bridge+server；补记代录）**：Order tag15/16 `SwapItemSlots{unit,a,b}`/`DropItem{unit,slot}`（只报槽位不报物品=UseItem 同口径，服务器权威背包解析；均不可排队——拖拽是鼠标操作非命令）；sim 旁路 vec 两枚（PickupItem 同构，世界不拥有物品纪律不动）+drain 两法+orderev 不镜像臂；jassvm `engine_swap_item_slots`（同单位槽位变化**零码表重算**——码表按 holder 过滤与 slot 无关）+`engine_drop_item`（droppable_at 闸=SetItemDroppable 真值→detach_at_unit 同径离包，技能码/三围整表重算=装备加成即时回收）+backend trait 线型两法；bridge authority 闸臂（权限只验单位世界映射，物品闸全在执行期）+消费拍+e2e itemslots.rs（swap 三态/drop 四态）。客户端半边=331 续刀收口。

> **S6-W5 余量·伤害数字 v1（2026-11-09，第三百二十七刀，轨道⑩——SOLO UI 差距表三支柱缺口件；raster 离线档早有〔raster/tests `damage_text_is_visible_above_target` 存量〕，本刀补实时窗档对齐）**：fx（280）同构第三消费面——`GameEvent::Damage{source,target,amount}` 随帧下行（280 特效/300 警报同轨）零协议零 sim。新 `app/damage_text.rs`：`DamageTextState` 瞬态表（帧代数守卫 keyframes+deltas——关键帧带事件不丢，fx 三教训锁同款）+ advance 挂 pump_frames（sync.rs 一行缝）+ `refresh_damage_text` 链外单挂 `.after(pump_frames)`（2D 主链满 Bevy 20 元组上限，marquee/gameover 先例）每帧整体重建 UI Text——暖红 15px/上浮 30px 线性/寿命 900ms/末段 450ms 线性淡出/同拍同目标 ((n%5)-2)×14px 错位（第 5 笔回绕不外漂）/在表上限 48 挤旧；elapsed=(tick-since)×TICK_MS **tick 推不读墙钟**；定位=scene.entity(target).screen 当前坐标优先、实体消失冻结 last_screen 漂完即走、从未见过不渲染（fx「不闪错位」同款）；**3D/2D 双档同挂**（UI 文本面——不同于 fx 板的 3D 缺席，那是 impostor 面的事）。Viewer `damage` 字段+mod+链外挂三行缝（app.rs）。**验证：冻结 worktree b09d616+本刀件**（主树被 c62345f depth_write E0560 **落库红**+拖拽窗 app/input.rs E0004 在途双挡——铁律 6 不代修，mat.rs/input.rs 均他窗面）：clippy -p w3render --features window --all-targets -D 0 + window 326 绿（+3 测：帧代数守卫三态含关键帧/上限淘汰+jitter 回绕序/漂浮数学边界）+ 默认 239 绿 + fmt。**随刀卫生行**：hud/cd.rs unused import `ClientView`（b09d616 已在的 window 档存量债——doc 链接 5 处全路径化后删 import，61a6a8b 同文件 fmt 尾巴先例）。**余量**：治疗数字（SimEvent 无 Heal 面，定义在 w3sim entity.rs——随下一把 sim 面刀带出）、色值/字号/时长假设档真机核对（ADR-0015 实拍归口）、暴击大字/己方伤害高亮等原版细分。

> **轨道⑪ G6·真图购买 e2e（2026-11-08，第三百二十二刀——G6 续刀「真图全链 e2e」购买半边，w3cli/tests/serve_map_courier.rs 纯测试零语义）**：真图组装（scripted_match_opts 进场链）→ 30 拍脚本 init 上架运行 → hero 对候选实体暴力 BuyItem 'h014'（诚实闸拒非上架者/超距/缺金——拒令 apply_errors 不炸局）→ **世界出现 h014 信使归买主**。**静态追踪发散记档**（1b09f14 后续）：war3map.j 的 FP0=UI 目录表、ZS=60 物品表均不含 h014——上架面运行时才见真（脚本动态 stocking 在我们 VM 真实运行的运行时证据——比静态读表更强）。0.07s 快跑。**验证**：冻结 worktree（主树被 Patrol 巡逻令族窗 proto WIP 挡 w3render 编译——铁律 6 不代修）。**余量**：投递施法全链（C1O 泉无敌授撤已跑通、玩家施放信使技→转移的真图断言）、专 UI/快捷、复活链。

> **轨道⑪ G6·信使第一刀（2026-11-08，第三百一十九刀——GAMEPLAY §四 G6 落刀面①②，1b09f14 探针兑现）**：classify 域补 `UnitAddType`/`UnitRemoveType` natives——**只翻逗号表位八类**（GIANT/UNDEAD/MECHANICAL/PEON/SAPPER/TOWNHALL/ANCIENT/TAUREN：classes 位域 |=/&= 翻转，IsUnitType 既有位读自动联动；重复翻面/原位在如实 false 原版语义）；**专设五类不翻**（HERO/DEAD/STRUCTURE/FLYING/GROUND——谓词读出生目录/生命周期布尔，位域翻面与谓词读分离会撒谎，如实 false 记档）。真图 -courier 命令 Courier_Add/Remove 的引擎落点自此补齐。bridge e2e courier.rs 双测：① h014 购买（BuyItem→单位货架分流→engine_buy_unit 建于商店位、归买主、金 400→200 GetPlayerState 读回）→269 捕获句柄→PEON 翻面往返（IsUnitType 联动）；② 投递转移链（UnitAddItemById 携物→UnitRemoveItem 卸下→UnitAddItem 换主→hero 槽 0 到货信使空——真图投递脚本同径 natives，187/33 使用面）。**验证**：冻结 worktree（主树被 G5 CD 窗 proto WIP 挡编译——铁律 6 不代修；damage WIP 跨 damage.rs+backend/sim.rs 两文件避让还原）jassvm 222（+classify 1）/bridge 95（+courier 2）/clippy -D 0/fmt 逐叶子。**HEAD 既有债记档**：size gate 两红（objdata/units.rs 810〔316 id_lookup 推破〕+proto/server.rs 812〔G5 CD 推破〕——拆分刀待认领，非本刀面）。**余量**：③ 专 UI/快捷（原版信使键——假设档真机核对）、真图全链 e2e（C1O 周期+授施法跑通）、复活链。

> **轨道⑪ G4·渲染/交互腿（2026-11-08，第三百一十四刀——GAMEPLAY §四 G4 余量「渲染（图标落地）+拾取令 UX」，DoD「掉落可见可拾取」交互半边，纯客户端零协议）**：scene `GroundItem` 层（id/code/world/screen——ClientView.ground_items 投影，renderer build 同 cull 口径+斜视带高度投影）+ `ground_item_at` 命中面（8px+slop，同点多物南先 id 后）+ raster compose 金色小方块（`GROUND_ITEM` 暖金——压单位层之下先画，离线 PNG 经 Raster::render 自动获得）+ Bevy sync_units 精灵（z 负偏 3e-4 恒垫底，随 UnitSprite 一起 despawn）+ **右键拾取派发**：`command_for` 地面命中臂（敌方单位优先——踩物品上的敌人是攻击目标不是购物车）→批量 [Move 到物品位 + Queued(PickupItem)]——**走触拾取零新机制**（Shift 队列既有路：到达拍弹栈转旁路，engine_pickup_item 射程闸在位即成；多选全员同往先到先得原版同判，后到者引擎拒令无副作用）。e2e 四锁（scene/tests 投影+命中+栅格像素：物品独立摆放屏位中心必是 GROUND_ITEM 色；input/tests 派发批构造 Move+Queued 解码内令+空地回退单 Move）。**验证**：冻结 worktree（主树被 Hold 令族窗 proto WIP 挡编译——铁律 6 不代修）w3render lib 239（+3）/clippy -D 0/size gate 2/2。**余量**：物品 4CC→真图标 BLP（美术链）、满包语义细分、可见性真机定案、圣剑掉落 e2e（真图脚本 DropItem 触发面）。

> **轨道⑪ G4·地面物品数据面+拾取令族（2026-11-08，第三百一十二刀——GAMEPLAY §四 G4「世界物品表+下行族+拾取令」，DoD「掉落可见可拾取」的数据/令族半边）**：两档定案采**视图提取档**——VM item 域是地面物品权威（CreateItem/SetItemPosition 脚本面在 VM；sim 无物品概念纪律不动）。proto tag17 `GroundItems`（整表覆盖、变更才发：逐连接全表缓存对拍，掉落/拾取/移除那拍发当前全表，**空表参与对拍**——拾到最后一件那拍也要到达清客户端地面层；重连 reset_outbox 清台账如实重发；CAP 256；观察位同收——物品全可见假设档〔GAMEPLAY §三〕）+ tag12 `PickupItem{unit,item}`（item=VM 句柄号=下行 id 同空间，建档序单调会话内稳定；可排队第七族，9B）+ w3sim 旁路请求（单位常规闸；物品闸全在桥/VM）+ wire/playback/testkit/ingest 四处换算臂 + 桥 authority（can_pickup_item：在地面∧有世界映射）→ VM `engine_pickup_item`（在地面闸→**射程闸 100 假设档**〔走触拾取 UX 归交互腿〕→ `attach_to_unit` 入包——UnitAddItem native 同径共用体〔原臂逐字搬运零漂移〕+ 技能码表重算）。VM `ground_items()` 提取（alive∧无主，建档序）→ Pump::ground_items 供给 → ScriptedPump 量化接线。e2e grounditems 双测：脚本落地→地面表→拾取入包（槽 0）→表清+已入包同码拒；超距拒留地面不入包。**验证**：bridge 92/proto 38/sim 146/server 83+8/game 16/render 236/replay 62 全绿；clippy 八 crate -D 0；fmt 逐叶子；w3cli 冻结 worktree（渲染腿 310 落库后 HEAD+我文件，23.21s 编净）；session.rs 799 行贴线记余量。**帧锚修两处**（delay 帧序锚/leak 首帧锚过滤非帧即时面——GroundItems 空表首拍即达属即时下行语义，与延迟窗/帧锚正交）。**余量**：渲染腿（图标落地+点击拾取 UX，与 ⑩ app 面错峰）、走触拾取、满包语义、可见性真机定案、圣剑掉落 e2e（真图脚本 DropItem 触发面）。

> **轨道⑪ G3·吃树令族 v1（2026-11-08，第三百一十一刀——GAMEPLAY §四 G3 交互腿，DoD 头号「吃树回血且树消失」的令族半边）**：proto tag11 `UseItemOnDestructable{unit,slot,destructible}`（**可排队族第六支**——QueuedIntent tag11 扁平槽 a=slot/b=树 id，Shift 吃树连招 10B<18B；破坏物不在实体 id 空间故独立分码装下树目标）+ w3sim Order 变体/旁路请求 `use_item_destruct_requests`——**树半边闸在世界 apply 侧**（sim 拥有破坏物表：id 界内∧存活，死树/无树 UseItemRejected 同码拒且不入队；槽位/物品闸在授权面）+ w3server wire/playback/testkit/ingest 四处换算臂（纯 id 面无量化——289「playback/testkit 同格复刻」纪律）+ 桥 authority 槽位闸（can_use_item 同律）+ 桥泵吃树拍 → VM `engine_use_item_on_destructable`（主动闸 can_use_item → 杀树 backend 单源〔KillDestructable native 同径——308 死亡增量自动随流〕→ 扣充能 `consume_charge_at`〔1→0 保留条目——原版耗尽移除归 G4 物品世界化〕→ 回血 **渐回化已落（渐回真值窗，311 假设档翻案）**：DotA 6.83d war3map.j XEO 语料锁 `SetUnitState(LIFE,+115/16)`×1s×16=**115/16s**〔175 系治疗药膏混淆源〕——sim heal_over_time 320 tick×115/320 精确+死亡摘除/重吃重置；不走 cast_ability 五相位——破坏物目标不在实体 id 空间，令族与实体目标不同径，真图脚本侧钩子面归语料定案〕）。e2e eattree 双测：越界 id/死树世界闸同码拒+泵后树死+死亡集入册（308 下行差分随流）+充能 3→2（脚本 GetItemCharges 读回）+回血生效+拒路径零消费；空槽改包直发→树不冤死。**验证**：bridge 90（+eattree 2）/proto 35（+吃树往返/排队装载锁）/sim 143/jassvm 218+32/server 81+8/replay 62/render 236/game 16 全绿；clippy 八 crate --all-targets -D 0；fmt 逐叶子；**w3cli 冻结 worktree 验证**（共享树被渲染腿窗 props WIP 挡编译——303 配方 HEAD+我文件+junction target，8.05s 编净零漏臂）。**余量**：~~渐回 buff 化+真值定案~~（✅ 渐回真值窗——XEO 语料锁 115/16s+HOT 已落）、真图脚本侧钩子面、~~0 充能移除~~（G4 已闭）、树渲染/客户端点击选树腿（渲染腿窗在途）。

> **轨道⑪ G3·破坏物下行（2026-11-08，第三百零八刀——GAMEPLAY §四 G3 下行腿，「静态地图件一次下行+变更走事件」语义档兑现）**：proto tag15 `Destructables`（静态册：id/kind〔4CC 位型〕/variation/xyz 量化/hp/alive——DotA 5198 条一次性整表；CAP 8192 诚实截断记余量）+ tag16 `DestructableDelta`（本拍新死者 id 集，CAP 4096）；`ClientView.destructibles` **整表覆盖** + 死亡原位翻位——w3render/w3game 经 ClientView 免改自动获得数据面（渲染腿另刀）。w3sim 读面（`destructibles()`/`destruct_dead()` 投影）→ w3server `publish_destructables`（首见整表按当前存活位 + 死亡集台账播种；其后每拍差分只报新死者——树死罕见事件；`reset_outbox` 清台账 → 重连整表按当前位重建含死位；**空世界不发空册**——种子期静态注入局中不会从无到有，CreateDestructable 族落地时重开本供给；观察位同收——树全可见语义档〔GAMEPLAY §三〕不进迷雾台账）。session/tests/destructs 四锁（首表+杀树增量+静止零流量／重连整表重建／空世界抑制／观察位同收）+ proto 往返·4CC 位型·alive 0/1 纪律·上限拒收锁 + ClientView 覆盖消费锁。**随刀拆分**：RejectCode 自 server.rs 迁 server/reject.rs（proto server.rs 顶 800 硬上限，286 刀 supply.rs 同型拆分；路径经 re-export 不变）。**验证**：proto 34/sim 143/server lib 81（+destructs 四测）+ leak 8/bridge 87+14/cli 全档全绿（语料 e2e 真图局实收下行无碍）；clippy w3proto/w3sim/w3server/w3cli -D 0；file_size_limit 2/2；workspace check 兜网（touch 指纹失效证真非幽灵绿——w3render 对新 proto 真编过零漏臂）。**余量**：树 MDX 渲染腿（⑧ 面，与地形窗错峰）、物品以树为目标交互腿（Tango：ItemTarget 令族 + widget 臂）、伤害半杀链/CreateDestructable 族（G2 余量顺延）、树重生等假设档定案归 G3 续刀。

> **小地图攻击警报（2026-11-07，第三百刀，轨道⑩——SOLO 体验长尾新增项，原版行为对齐：己方受击 → 小地图红圈 3 脉冲闪；Damage 事件已下行零协议）**：Viewer `alerts` 台账（上限 8 挤旧 + gen 去重骑 sync 帧代数惯例——events 持续到下一帧才被覆盖）+ minimap.rs 扩展 `refresh_minimap`（**原地扩展不新增系统槽**——Update 元组 20 上限约束延续）：纯函数三件 `alert_active`（3×(0.22 亮+0.22 灭)=1.32s 窗）/`alert_blink_on`（前半亮）/`should_alert`（**EntityState.team 二元 0 西/1 东**，slot/3 是映射不是队值——首测语义写反已修正）+ `MinimapAlert` 红圈实体随逐帧重建消亡（半径 7px 半透明，不遮点位语义）；**借用结构**：警报消费块置于 scene 解构之前（s 引用横跨可变块 = E0502）+ 先收集后写台账（events 不可变借与 alerts 可变借分离）。观察位/雾外目标/敌方受击不 ping（原版假设档真机核对项）。**验证**：w3render window 298（+2 警报测：blink 边界/触发四态）/默认 224 绿；clippy window -D 0（顺带消 stable 新 lint is_multiple_of+cast 括号）；fmt。**余量**：警报声（A5 gate 扩展——Alert 族声源归 AUDIO 线）、脉冲数/时长/色值真机核对、盟友受击是否 ping（原版盟军语义真机核对）。

> **S6-W6b·CJK 字体槽（2026-11-07，第二百九十八刀候选，轨道⑩——UI 面最后外部资产件；探针先行定案后落刀）**：**探针推翻立项假设档（第三次修正）**——字体真身 = **war3.mpq `Fonts\` 目录**（DFHeiMd.ttf 华康黑体 1.6MB / dffn_b31 / dfst-m3u / tt5500m_ / FRIZQT__ / NIM_____ 共 6 件，mpq list 实证），**非**安装目录（本机安装根零字体文件）。落刀 = **默认字体句柄哨兵覆写**路线：`WatchConfig.font` 槽（TTF 字节，Arc<[u8]>）→ app::run 在 `AssetId::<Font>::default()` 哨兵处 `Font::from_bytes` 覆写（bevy_text 内置 FiraMono 同径先例）——**11 个 TextFont 触点零改动全局生效**（逐点换 handle 的 11 文件重构被此路线消解）；w3game window.rs 字面量 `font: None` 默认（WatchArgs 不碰——其字段会炸地形窗在途 main.rs 构造点，装配一行挂起归其落库后跟随刀）；w3cli 新 `fonts.rs`（发现/magic 校验四族/装载——testdata/fonts 本地件 gitignore 纪律，提取已落 `DFHeiMd.ttf` 1 603 592B）。**验证**：w3render window 296/默认 224（+install 路径编译面）、fonts 2/2（magic 四族+真语料尺寸锁）、clippy 本刀面零告警（三 crate 有他窗 WIP 未收敛 unused——cliff_art id×2/队列窗 c，其落库自收）、w3cli 全 crate 编译绿（等地形窗 terrain3d 收敛后取证）；size gate 本刀面 533/216/72 全过（三红全在 W4 窗在途面：input.rs 803/w3sim entity 888/world 822——拆分归其刀）。**余量**：宿主 main.rs 一行装配（WatchArgs 透传，两窗落库后跟随）、字体 fallback 链（FRIZQT__ 英文主字体优先的原版排布——原版 UI 中英混排顺序真机核对）、IME 输入（聊天行中文，归 W6c）、window 特性冒烟实拍（--font 有/无两档截图，等装配行落）。

> **轨道⑪ 玩法完备立项（2026-11-07，零号 docs 刀，轨道⑤——S6 三支柱之外的引擎侧玩法硬缺口，用户定案「列档即开工」）**：差距四件+一长尾立档 [GAMEPLAY.md](GAMEPLAY.md)——**G1 可破坏物（树）全链**（数据已在：w3map doo 放置条目/DoodadData 底表已级联、VM 物品域有地面语义；缺实体化/下行/交互——吃树/发芽/伐木机是对线刚需）、**G2 地面物品世界化**（VM 记账在，缺世界可见性/拾取令/渲染——圣剑/宝石掉落是机制级）、**G3 物品 CD 引擎记账**（UseItem 无状态在案）、**G4 信使**（未始）+ 合成/逐技能对局长尾。已核实闭掉的旧疑点勿再立项：写侧地形/玩家槽位/gamecache/昼夜钟/XP 成长。假设档走 ADR-0015 三岔口（树重生/拾取规则/树迷雾可见性真机定案）。刀表 G0–G6：G1（objdata+jassvm 纯域，可与现役窗并行）→ G2（**阻塞：等队列窗 entity/world 888/822 双红的拆分刀**）→ G3∥G4 → G5 → G6；PARALLEL 轨道⑪ 行已登记。DoD 总纲：吃树回血且树消失/掉落可见可拾/BKB CD 格扫光/信使可运——全走原版操作路径。

> **S6-W2 收口·法力不足灰化（2026-11-07，第二百九十七刀，轨道⑩——295 学技入口余量件，amcs 消费面）**：耗魔走 **HeroPanel 尾追字段**（静态编成数据——比塞进快变冷却消息干净：无冷却期灰化判据仍需常驻）——桥 `with_abilities` 顺带快照 `mana_costs: BTreeMap<(4CC,lv),i32>`（amcs 本征 int，round 精确无损）+ hero.rs `hero_mana_costs`（册槽序 → 查表，缺席 0=免费不灰）→ HeroPanelRow/proto `HeroPanel.mana_costs: Vec<i32>`（槽序对齐 abilities；尾追先例〔Welcome map_hash〕同版本两端）→ serve.rs 接线 → w3render 新 `hud/gate.rs`（cd.rs 同构）：`mana_gate` 纯函数（have<cost 灰；等额充足；免费/无表/负值恒亮；巨耗如实灰）+ `refresh_mana_gate`（panel.mana_costs[i] vs entities[hero].mana → HudSlot 背景色切换，观战位/无面板恢复默认）；物品格无耗魔语义跳过。**验证**：proto 31（+尾追编解码：往返/计数字节 len-9/超容拒收）、bridge 87、cli 32、w3render window 292/默认 220（+gate 边界五态）；clippy 四 crate -D 0；fmt；file_size_limit 2/2。**过程记档两件**：① W4 队列窗（ADR-0017 分刀 1，`Order::Queued` 无主在途半成品堵 w3proto 编译）——门禁经「stash 快照其 WIP→HEAD 态跑测→字节级还原」三轮受控窗口完成（快照 hash 前后核对，还原 56bd15dd 在场；其 latest 5a30cbd9 版 stash 已 pop 回工作树）；② 本刀 `fmt -p w3proto` 违「多窗在途 crate 不能 -p」精化纪律（扫到他窗 order.rs——其码语法有效，format-only 概念损伤，记档勿再犯）。**余量**：图标 BLP 变暗（v1 背景色近似，归美术供给链）、灰化色值真机核对、法力不足点击反馈（原版播 NotEnoughMana 声——AUDIO 余量）。

> **S6-W2a 前置拆分刀（2026-11-07，第二百九十四刀，轨道⑩——W1 记档「app/input.rs 777 贴线拆分余量改挂 W2 前」的兑现，纯搬家零语义）**：左键**全生命周期域**（down 三臂布防消费 + marquee 起点 + 拖拽刷新 + up 结算框选/加减选/双击同类 + 编队键 + F1 主英雄）迁新 `app/select_input.rs` 整系统 `handle_selection`（input.rs 777→612、select_input 234）。**跨系统交接唯一件**：Viewer.panel_hit（handle_input 每帧写「minimap/shop/HUD 格任一命中」三 bool 或、select 同帧读做点击分流——系统级拆分比抽函数稳：NonSendMut 排他借用抽共享函数必撞，Bevy 链序系统是天然边界）；框选臂不受 panel_hit 拦截（拖拽抬起在面板上仍按拖框结算，原版同判——289 语义原样搬运）。系统挂载链外单挂 `.after(handle_input)`（marquee/aim 同款约束——Update 元组链满 20）。**验证**：w3render 默认 214/window 279 全绿（测试名与计数零漂移——纯搬家）、clippy 双档 -D 0、fmt、file_size_limit 绿（847 双文件 < 800 上限）。**余量**：学技「+」角标（LearnBadge）等冷却 HUD 窗（293 候）落库后接续——hud.rs 同段交错停让；badge 命中分流随 badge 刀。

> **S6-W2a 学技「+」入口（2026-11-07，第二百九十五刀，轨道⑩——294 拆分刀余量的接续，hud.rs 面已随 293 冷却 HUD 释放）**：原版学技 UI 路径落地——① 新 `hud/learn.rs`（cd.rs 同构）：`LearnBadge(usize)` 组件 + `refresh_learn_badges` 逐帧刷新（panel 槽序 → 余量/槽码判定显隐，缺面板全隐）+ `learn_badge_visible` 纯函数（skill_points>0 且 code≠0——未学空格不亮无从学起）；② hud.rs slot_value 技能格加角标 spawn 段（左上「+」文本节点 Hidden 起，物品格无学习语义如实不挂）；③ input.rs HUD 格命中分流：badge 命中**优先于**格布防——亮时点格 = `learn_hud_key` 落令（原版学技入口；Ctrl+QWER 增强并存不删），未亮格照旧 arm_hud_key 布防。**验证**：w3render 默认 214/window 282（+3 learn：点亮判据三态/恰 4 隐藏起步/槽序身份）；clippy 双档 -D 0；fmt；file_size_limit 绿（hud.rs 714<800 贴线记余量——cd/badge 两段叠 slot_value 后若再涨须拆 spawn 段）。**余量**：法力不足灰化（amcs 消费面）、原版「+」布局真机核对（左上假设档）。

> **S6-W6a 结束画面 v1（2026-11-07，第二百九十六刀，轨道⑩——W6 首件，纯客户端零协议）**：GameOver 到达后的全屏结算遮罩——新 `app/gameover.rs`（scoreboard 同构：spawn 一次常驻 + 逐帧刷新显隐 + 纯函数可测）：`GameOverPanel` 全屏黑 0.55 遮罩（GlobalZIndex(50) 压全 HUD——loading 1000 之下）+ `winner_title` 纯函数（`West/East wins`，与 HUD side() 同源 0 队口径）44px 金字 + `Press Esc to exit` 副行；`refresh_game_over`（view.winner 驱动显隐+填题，缺席隐藏不占交互）。**Esc 终局直退**：input.rs 商店面先关分支加 winner.is_none() 门——终局后商店面板分支无意义，Esc 一步退场。**门禁状态如实记档**：全绿证据在队列地基窗 Order::Queued 在途编辑前取证（默认 214/window 285/clippy 双档 0）+ mana_costs 补齐后复验（clippy 双档 0/默认 214）——终验 window 全量被对窗在途 proto E0072 挡编译（铁律 6 停手不代修，其刀落库后收口）；顺带收 mana_costs 共享 struct 三处测试初始化补齐（法力窗加字段的既知连带，292 记忆条纪律）。**余量**：F10 菜单（W6b）、原版胜负面板图/继续观战按钮（BLP 资产刀）、终局统计行。

> **Tab 子组切换 v1 + 零日双补（2026-11-07，第二百九十八刀，轨道⑩——操作面表 Tab 项落地，selection.rs/select_input.rs 零碰双 input.rs〔队列窗 hunk 级在途面〕）**：① selection.rs `cycle_subgroup` 纯函数（选择集合按 EntityKind **首现序**分组〔循环顺序跟框选/加选构成一致〕、<2 组 None、领队组定位切下一组 wrap、不在场单位不入组）；② select_input.rs Tab 接线 + **计分板回拨桥**：handle_input 同帧已翻 scoreboard_open，真实子组循环发生时翻回（净零=原版 Tab 只切子组），单组/空选保留计分板开关现状——input.rs rebind（Tab 彻底让位）等双 input.rs 释放后接续记余量；③ 零日双补：**describe Queued 臂**（2dc947c 板行第④件只落 marker_point，其门禁被本窗在途 E0502 挡未跑全——v1 不解码内令只标 "queue"）+ **gate.rs bool_assert 债**（662c63c lint 漏出）。**门禁（冻结 worktree 298 先例）**：HEAD+我五文件 window 档 clippy 0/287 绿；主树默认档 lib 224 绿；file_size_limit RED 系 HEAD 既有债（input.rs 803〔多刀共长〕/entity.rs 888/world.rs 822——队列刀落库推爆，285 先例记档**拆分刀待认领**：input.rs 拆选择接线族、entity/world 拆队列域）。**余量**：子组类型=渲染 kind 与原版逐类型差异记档、input.rs rebind。

> **file_size_limit RED 拆分 + w3server 债收口（2026-11-07，第三百零一刀，轨道⑥——298 块记档「拆分刀待认领」的兑现，纯搬家零语义测试零漂移；提交前核号 HEAD=9d8f765=300〔双窗撞号〕后首位——301 按序实取）**：三文件三拆——① `w3render/src/input.rs` 803→627：施法瞄准族（CastQuery/CastShape/CastArm+shape()/双探针/cast_range_query/HudKey/arm_hud_key/learn_hud_key/cast_command/order_of）迁新 `cast.rs`（195）——input.rs `pub use` 十项 re-export 保 `w3render::input::*` 既有路径（w3cli/w3game/app.rs 引用零改；测试全留 input.rs 共用夹具零漂移）；② `w3sim/src/entity.rs` 888→765：QueuedIntent 族迁 `entity/queue.rs`（131）——entity.rs `mod queue + pub use` 保 lib.rs `entity::{...QueuedIntent}` 路径（w3server wire/ingest 零改）；③ `w3sim/src/world.rs` 822→612：世界生成家族（new_single_lane_*/spawn/empty/spawn_script/spawn_defined_*/set_owner）迁 `world/spawn.rs`（220）——私有两件 pub(super)（step 出兵波仍在本体）；④ 零日随刀：w3server supplements.rs HeroPanel 第三处 mana_costs 补齐（662c63c 债，与 297 同型第五次）+ gate.rs（298 已收）。**验证**：file_size_limit 2/2 **转绿**；w3sim 136/w3render 默认 224/w3server lib 77 全绿（测试名计数零漂移）；clippy w3render --lib/w3sim --all-targets -D 0；fmt 净；下游 w3server/w3replay/w3cli --lib/w3bridge 编译绿；window 档冻结 worktree 终验（HEAD+我七文件 clippy 0）。余量：world.rs step() 仍巨体（431-787 一函数）——按职责再拆需行为重构非本刀纯搬家边界，记档。

> **UnitWeapons 接线收口——ATTACKS_FLYING/GROUND（2026-11-08，第三百零八刀，轨道④——轨道表 ④ 头号余量；172/170 刀 melee/ranged 三态已闭的收官半边）**：探针三定案——① 元数据铁证 `ua1g`→UnitWeapons.targs1 / `ua2g`→targs2（UnitMetaData.slk targetList 行直读）；② token 词表 8 个（air/ground/structure/debris/item/ward/tree/wall），分类只消费 air/ground 两枚；③ **weapsOn 门控铁证锚 hgyr**：weapsOn=1 仅攻击一生效——targs1 纯 air（对空不对地），targs2 的 ground（炸弹档）惰性不计数；echm weapsOn=2 反号同证、nzep weapsOn=0 与无武器三态同态。件：objdata UnitData 扩 targs1/2_flying/ground 四原始位 + `attacks_flying()/attacks_ground()` 门控读面（单点折算）；jassvm classify 码 5/6 谓词接线（`UnitClassification` 扩两 bool，桥 spawn 直取折算值——门控逻辑不跨层重复）；bridge 全链 e2e。语料锁：锚点六单位 + 门控分布 {双 false:251, 仅对空:6, 双真:267, 仅对地:313}（总 837 与武器三态一致）。测试：objdata 46+各 corpus / jassvm 218+32 / bridge 88+2+12 全绿、clippy 三 crate -D 0、file_size_limit 2/2、workspace check 绿。**假设档**：引擎谓词是否同样按 weapsOn 门控未逆向（gated 与本表「惰性档不消费」纪律同源），挂 REA/真机终审。**余量**：units.rs 791 行贴 800 硬上限（下次增字段先拆分类/攻击档段）；双武器档战斗切换（attack2 进 w3sim 消费面）与武器升级态（hgyr 炸弹 research 换 weapsOn）未动。

## 现状快照（11-04 基线；其后按日期倒序追加增量块，最新在上）

> **S6-W3 施法瞄准指示 v1（2026-11-07，第二百九十一刀，轨道⑩——289 让路件回领，app.rs 挂点已随 886d4af 释放）**：布防态「这一下落哪」三件——① **AoE 范围圈跟光标**（Point 形）：新 `CastRangeProbe`（`Fn(CastQuery, u8) -> Option<f32>` 世界单位，探针第七同构三层链：crate input.rs 类型+cast_range_query 纯函数〔物品槽位经运行时面板解析 4CC 恒级 1——背包换进换出启动期拿不到，面板是唯一实时源〕→ WatchConfig/Viewer cast_ranges → w3game run_watch 透传 → w3cli cast_range_probe〔aare→Area1..4 逐级快照，级联与形态探针同构〕）；范围经 aim_range_display 钳显示（语料有 1e5 级哨兵档，3000 wu≈全屏；纯显示钳不进命令）；② **Unit 形琥珀脚圈**：hover 同族几何（1.45×）与 z 阶梯（268）+ AIM_RING 新色（与移动绿/攻击橙红/选中白四色语义互斥）；③ **Crosshair 光标**：布防态换准星——bevy 0.19 光标图标是窗口实体独立 CursorIcon 组件（非 CursorOptions 字段，勘察 registry 源码定案）。新 app/aim.rs（AimRing 单节点 + refresh_aim 链外单挂——marquee 同款约束）。**验证**：w3render 默认 214（+1 cast_range_query 技能直查/物品经面板/槽空三态）+ window 275（+2 aim：单节点隐藏/范围钳显示）；clippy w3render/w3game -D 0；fmt；file_size_limit 绿。**边界如实记档**：w3cli bin 被 W5 冷却窗在途 ServerMsg::Cooldowns 穷尽 match 挡编译（其义务臂两处纪律，287 记忆条）——本刀 render.rs 改动系 cast_shape_probe 同构件、lib/game/window 三面全绿，bin 面待对方落库收口；非法目标变色（targets 光标处语义判）记余量归 W2 命令卡数据面。

> **W1 余量+热键小刀（2026-11-07，第二百八十九刀，轨道⑩——四件打包，纯客户端；W3 瞄准刀因 app.rs 与 W5 资源栏窗撞面让路转此）**：① **多选施法子组首领**——`selection.rs::cast_leader`（选择集合首个己方、退 hero、观战 None），cast_command 受令者从恒 hero 改领队——原版多选施法=子组首领**单发**（与 command_units 全体受令正交：移动/攻击是群体令、施法是首领令）；② **F1 主英雄**（原版热键）：选中+跟随+镜头跳；F 自创同义键保留记档（防截图基线漂移）；③ **Alt 按住全员显血条**——sync_units 血条判定加 `show_hp_bar || alt_held`（原版刚需：DotA 看血线；系统签名 +keys 8 参——290 块记档的「追刀窗 sync.rs 债」即此，本刀 allow 收口）；④ **框选面板边界精化**——拖拽抬起**不受面板拦截**（按下点在面板已被消费、能到结算的都是世界起手，拖过 HUD 仍按拖框结算，原版同判）；点选臂守卫保持。**验证**：w3render 默认 213（+1 cast_leader 三态测）/window 273（+1）；clippy 双档 -D 0；fmt；file_size_limit 绿（input.rs 777<800——拆分余量改挂 W2 前）；门禁跑于三窗连环落库后工作树（6027fdc 热键/07c88ce 地形/58d7a3d 资源栏，289 按序取号）。**余量**：M 布防移动/空格跳最后事件位（需 Viewer 新字段=app.rs 挂点，待 app 面空闲）、H/P sim 令、W3 瞄准刀本体。

> **S6-W5·冷却 HUD 扫光/数字（2026-11-07，第二百九十三刀候选，轨道⑩——W5 完全收口；292 数据链消费侧，app.rs 已随 W3/291 落库释放）**：新 `hud/cd.rs`（resources 同构自主件）——`cooldown_text` 纯函数（**≥10s 整数向下取整 / <10s 一位小数手工向下取整到 0.1**——`{:.1}` 四舍五入会出 9.95→"10.0" 倒跳；0 tick None 隐藏）+ `cooldown_fraction`（遮罩比例，无总时长 None=只显数字）+ `CooldownMask` 比例遮罩（高度=剩/总 `Val::Percent` 逐帧改，锚定顶部为**假设档归真机核对**）+ `CooldownText` 右下角标（后 spawn 压图标/值文本，角标再压遮罩）+ `refresh_cooldowns`（panel.abilities 槽序→4CC→`view.cooldowns` 查表；空码/查无即隐藏——空态就是逐格查无零额外状态）；hud.rs slot_value Ability 臂挂两子节点（物品格引擎侧无 CD 状态如实不挂）；app.rs 挂点与 refresh_resources 合并链外单挂（元组 20 上限约束延续）。**验证**：w3render window 279（+3：数字口径含 9.9 不倒跳/比例钳制与门/布线锁恰 4 组且物品格零件）/默认 214 绿；clippy window -D 0；fmt；file_size_limit 2/2。**余量**：遮罩锚向与原版逐帧观感真机核对、冷却数字原版色值核对（现暖金假设）、扫光高光条纹（v1 纯遮罩）。

> **S6-W5·技能冷却下行数据链（2026-11-07，第二百九十二刀，轨道⑩——W5 数据件三收口；W3 瞄准窗占 app.rs → HUD 扫光/数字半边挂起待其落库）**：金/木链同构第三件——w3sim `World::spell_profile` 读面访问器（spell_profiles 保持私有）→ 桥新分域 `src/hero.rs`（game.rs 791 行贴顶拆出；`HeroCooldownRow.hero_cooldowns()` 活体扫描 + VM 技能册等级 → 画像总时长连接，册/画像缺席如实 0）→ proto `ServerMsg::Cooldowns`（tag 14，(4CC,剩,总) 三元，CAP 16）+ `view.cooldowns` **整表覆盖** → serve `Pump::cooldowns` + `cooldowns_sent` 逐玩家对拍（快变语义：递减即变更重发 ~20Hz 小消息；**空表参与对拍**——全冷却结束那拍要发，客户端遮罩全隐）→ w3cli 接线。**物品冷却引擎侧无状态**（UseItem 无 CD 记账）如实记 3.4 余量不入链。**顺带机械补**：6027fdc（288 刀热键下行）给 AbilityTextEntry 加 hotkey 字段漏改 w3server 测试初始化（其圈定门禁不含 w3server——compile 破窗第四次同型），随本刀补 `hotkey: String::new()` 记档。**验证**：proto 31（+tag14 往返/超容/view 整表覆盖+空表清）、bridge 87（+提取面：册 1 级连画像 54/无画像 0/闲英雄空 entries 行）、server 77+8（+泵测：定向/同值抑制/递减重发/空表发/空表稳定抑制）、sim 130（读面访问器随注册测同门）、clippy 五 crate --all-targets -D 0、fmt、file_size_limit 2/2（hero.rs 80/session.rs 782/server.rs 743）、workspace check 绿。**余量**：HUD 扫光/数字（等 W3 窗落库 app.rs，`view.cooldowns` 即插即用）、冷却节流（低价值：12B×4 技@20Hz≈1KB/s，暂不构成带宽压力）、物品冷却（3.4 引擎侧状态先行）。

> **S6-W5·HUD 资源栏（2026-11-07，第二百九十刀，轨道⑩——W5 客户端半边，287 数据半边的直接消费侧）**：右上金/木/用粮-粮仓行——新 `w3render/src/app/hud/resources.rs`（面板 spawn + `refresh_resources` 刷新系统 + `resource_texts` 纯格式函数），hud.rs 两行缝（mod+re-export，与热键窗 tooltip.rs 零重叠），app.rs 挂点（spawn + 系统注册——**Update 元组链满 20 的 W1 约束延续，链外单挂 marquee 先例**）。语义：`ClientView.resources` 在场 → 三额入文本整行可见；缺席（观战位/未收到/合成局）→ 隐藏不占位（子节点继承父可见性，重连零重建）；负金如实显示（287 编解码不猜钳制口径延续到显示层）；文本全 ASCII（默认字体无 CJK）。**验证**：w3render window 273（+2：布线锁恰一行隐藏起步+三额各一 / 纯格式正负 ASCII）/默认 213 绿；file_size_limit 2/2（resources.rs 172/hud.rs 655/app.rs 482）；clippy 本刀面零债——`sync_units` 8/7 既有债在追刀窗在途面 sync.rs（HEAD 即红，非本刀引入，归其刀收口）。**余量**：原版金币/木材/面包图标与字体观感（资源图标 BLP 供给链，与 CJK 同档资产刀）、原版布局逐项真机核对（行位/字号/色值假设档）。

> **S6-W5·玩家资源下行数据链（2026-11-07，第二百八十七刀，轨道⑩——三支柱 UI 面「资源栏」的数据半边；W1 撞刀让路转此，候选 286 按 7ba5d7d 提交序让位守卫改号）**：金/木/用粮/粮仓四元五 crate 链（HeroPanel 三围下行同构复刻）——jassvm `players.resources_of_slot`（PlayerState 码 1/2/3/4 同表单源；gold_of 改委托防双轨）+ `Interp::player_resources` 宿主读面 + `PLAYER_SLOTS=16` 公常量 → 桥 `PlayerResourceRow.player_resources()`（**全槽出行含 0 槽**——资源栏 tick 0 在场、选人期不算缺省；与 hero_panels「有英雄才出条目」的语义差是本面立身之本）→ proto `PlayerResources`（tag 13，i32 以 u32 位型、负值可环回）+ `ClientView.resources` 覆盖式 → serve `Pump::resources` 供给面（默认空——合成局无脚本经济）+ `resources_sent` 逐玩家对拍（HeroPanel 同款变更才发：被动收入/购买/赏金触发；观察位无资源语义不收）。**HUD 资源栏消费面留桩后续窗**（w3render app 是 W1 在途面本刀不碰；view.resources 已就位即插即用）。**顺带两件拆分**（123/285 刀纪律，file_size_limit 随刀验证 2/2 绿）：proto server.rs 760→703 行（供给结构体族 HeroPanel/ShopCatalog/PlayerUnits/Scoreboard/AbilityTextEntry 迁新 `server/supply.rs`，pub use 路径稳定）；w3server session.rs 800→769 行（panels/texts/units 补给泵段抽 `session/supplements.rs`——publish_scoreboards/shops 同居所，行为逐字保持）。机械臂两处：w3cli sim.rs / w3server leak.rs 各 +1 穷尽臂（合成局不出现）。**验证**：jassvm 213（+players 四元读回：SetPlayerState 写侧对拍/未写槽全 0/越界 None）、bridge 86（+提取面：全槽出行/含 0 槽/槽升序）、proto 30（+tag13 往返：负值环回/view 覆盖/截断拒收）、server 77（+泵测：首拍定向双玩家/同值抑制/收入 +1 金重发）、clippy 五 crate --all-targets -D 0、fmt、file_size_limit 2/2、workspace check 绿（w3cli e2e 见提交信息）。**余量**：HUD 资源栏渲染（W5 客户端半边，等 w3render app 面空窗）、food 二档在 DotA 的实际显示口径（原版 UI 真机核对）、变更频率节流（低频慢变，16 B/玩家/次，暂不构成带宽压力）。

> **S6-W1 键位重排+框选/编队/加减选（2026-11-07，第二百八十六刀，轨道⑩——「可玩」三支柱的操作面首刀，纯客户端协议零改）**：五件——① **selection 多选化**：`Scene/Renderer.selection` Option→Vec（空=无选、首个=领队），六消费点随迁（raster 选中盘 contains、窗口盘逐员画、HUD 领队详情+`+N`、compose/`hero 认领/demo）；② **框选**：世界区左键改 down/up 两段状态机（`MARQUEE_DRAG_PX=6px` 分派：微颤=点选、超阈=框选）——`selection.rs::marquee_hits` 擦边**相交**判定（外接方块非中心 containment，大建筑中心不在框内也命中）、只收己方（`Scene::my_team`=me/3 新面，与 is_enemy_of_me 同源）、排除残影、观战空手（无指挥权原版同判）；矩形 UI 新 `app/marquee.rs`（白描边 border+BorderColor、物理→逻辑像素除 scale_factor、**链外 `.after(handle_input)`——Update 链已到 Bevy 20 元组上限**）；③ **加减选**：Shift 点 toggle（移除已选/追加新选、**领队不动**）、Ctrl 点只加、双击 0.4s 窗口选**屏幕内同类**（同 kind 己方、三击不连选）、修饰+点空地不清选；④ **编队**：主键盘 1-9/0（`GROUP_KEYS`）——Ctrl+N 建队（**空选无操作**防手滑抹队）、Shift+Ctrl+N 加队去重、N 召回；**键位重排**：物品 Digit1-6 → **Numpad7/8/4/5/1/2**（物品栏 2×3 对应小键盘左上 2×3——假设档真机核对项，`ITEM_KEYS` 与 HUD 标注 N7-N2 同表）；组内死单位不清（客户端无死亡信号，服务器拒令 demo 16 先例）；⑤ **多选发令**：`command_units`（selection∩view.units 优先、退 hero——选中敌方是「看」不是指挥）+ crate 级 `command_for/attack_move_for/stop_for`（单次 pick 判定全体共享）+ `submit_all`（**一条 TCP 消息带全批**、单落点标记、note ×N、齐应答声）；施法/学技保持 hero 单发（子组首领语义归 W2/W3）。**验证**：w3render 默认 212（+8 selection 纯逻辑测：相交/敌我/残影/观战/toggle 领队/同类/编队/发令集合）/window 270（+3 marquee：DPI 换算/阈值/单节点隐藏）；clippy 双档 -D 0；fmt；file_size_limit 绿（app/input.rs 759<800 贴线记余量——W2 命令卡刀时拆选择接线出 input.rs）；workspace check 全绿。**余量**：Tab 子组切换（与计分板键冲突真机核对）、原版键位真机核对清单（Numpad 映射）、Shift 命令队列（W4/ADR-0017）、多选施法子组首领、拖框中途过面板边界行为精化。

> **「可玩」口径定案修正（2026-11-07，零号 docs 刀，轨道⑤——用户口径入册，补第三支柱「地形」）**：S6 立项块（下）口径再修正——**可玩 = UI、地形、操作三支柱对原版一比一，缺一不可**。四处落笔：① AGENTS/CLAUDE 双副本加硬规则（M5/S1–S5 只是引擎侧闭环，任何文档/汇报/提交不得记「DotA 可玩已达成」）；② ARCHITECTURE §7 状态口径注 + M5 行名正名「★DotA 引擎闭环 ✅」+ L4 定义旁注（历史措辞「可玩」一律按引擎闭环理解）；③ SOLO S6 口径段补第三支柱 + 依赖清单第 7 件 + 波次 **W7** + DoD 总纲补地形；④ 本块记档。**R4 3D 地形进窗（ADR-0016 GPU 管线，283 刀定案未实施）由此从观感余量升格为可玩必要件**，轨道⑧文件面、可与 W1–W6 并行认领。既有 DoD（M5 四件套/整局 e2e/solo 双档）不推翻，只正名——「引擎闭环 ✅」的表述保持，缺的是三支柱。随后本窗领 **S6-W1**（键位重排+框选/编队/加减选，纯客户端）。

> **S6 一比一操作与 UI 立项（2026-11-07，零号 docs 刀，轨道⑩——「DotA 可玩」口径定案）**：S1–S5/M5 验收的「最小闭环/引擎侧闭环」不等于可玩——产品口径升为 **UI 与操作对原版一比一**（熟悉原版的玩家零学习成本对局）。差距表落 [SOLO.md](SOLO.md) S6 节：操作面十项（框选/加减选/编队/**键位重排**——数字键现被物品占用而原版物品走小键盘/Shift 队列/命令卡/施法瞄准/物品拖拽/右键智能/热键全家）+ UI 面七项（资源栏/计分板内容/冷却/伤害数字/属性页/结束画面/CJK 字体）+ 跨层依赖六件（资源与冷却下行、Hotkey 列、**队列 ADR 候选 0017**、H/P sim 令、字体资产）+ 六波次排刀与 DoD 总纲。原版键位/布局事实逐项真机核对（表内已标待核项）。顺带：PARALLEL 占用表 284/285 两行落库残留（首列破损的格式事故行）清理。

> **file_size_limit RED 拆分（2026-11-07，第二百八十五刀，轨道⑥——000b58a 记档待认领件；纯搬家零语义，248 刀先例）**：278 刀（940ccf4）把 `w3jassvm/src/interp/sim/tests.rs` 推至 839>800 硬上限（圈定门禁漏防第三次同型）。按职责拆：命令路由簇 4 测（pathing memo 分发/技能串路由/ById 表路由/无串直连——278/279 刀命令面，361 行）迁新 `sim/tests/orders.rs`（`use super::*` 夹具共享），tests.rs 留单位生死/映射簇 + buff/物品簇 + 共享夹具（481 行）。**测试名与计数零漂移（12 测）、file_size_limit 全仓归绿**；jassvm lib 211 + clippy -D 0 + fmt 净。过程记档：tests.rs 为文件模块、子目录需先建——首搬丢段从 HEAD 恢复重做；切割边界吃进下一测的文档注释尾巴（doc 在 #[test] 之上，切点须含文档块）——外科归还后 glob 导入收口。

> **子 tick 插帧（2026-11-07，第二百八十四刀，轨道⑧——余量池 ①：动画 10→20fps + 位置 20Hz→渲染率平滑）**：表现层自由度（ART3D §5「插值随便做」——只用已收到的两拍状态，零信息泄露）。两半：① `FRAME_BUCKET_MS` 100→50（动画与服务器 tick 同率，互异帧翻倍仍受 LRU 界）；② 位置插值——`Interp` 台账（每新拍 prev=curr/curr=新位/at=now，pump_frames got 臂刷新 + 按存活清理），`sync_units` 实体族精灵（描边/底衬/impostor/金盘/血条/选中盘）Transform 全走显示位 `prev+(curr-prev)×α`（α 钳 1.5 拍线性外推——防顿挫不飞出）；**z 序沿用真位**（插值只动 XY，挡序稳定）；**scene/pick/光栅全不动**（headless 像素断言零漂移——插值是纯窗口显示层；墙钟只进显示面不进模拟）。hover 圈/名签仍真位（≤50ms 滞后记余量）。**验证**：w3render 204/259(window，+2 插值数学测：α 递进/1.5 拍钳位/新实体直通/离场清理) + clippy 双档 -D 0 + fmt；冒烟无回归。**余量**：24 队色（缓——需玩家归属下行）、REA 首问（选择圈半径）待引擎配好。

> **R4 3D 地形进窗路线定案（2026-11-07，第二百八十三刀，轨道⑧——ADR-0016 立项 + 定时探针，零生产代码）**：release 实测三数定乾坤——视口纯地形软光栅 **552ms/帧**（60fps 预算 33× 超支）、+30 单位 671ms、整图 8192² 预烘外推 **≈30s+268MB**——直渲与缓存两路线双双否决，**GPU 3D 管线（Bevy mesh+贴图+装饰物 instancing）为唯一实路**（真 ⑦ 式大刀：开 bevy 3d 特性 + mesh/材质新链）。现状兜底：R7 俯视真贴图底图已在窗口，c) 增量=斜视观感/高度感/水面动效——观感升级非功能缺口，**排在 EVTS 完整版与插帧之后**。探针件定案即删，复验配方在 ADR。

> **Aspb spell book 容器展开（2026-11-07，第二百七十九刀，轨道①+④——278 记档余量兑现 + 勘察反转记档）**：Aspb（隐藏技能容器）是 DotA 装备被动/触发器惯用载体——图内导入 SLK `code==Aspb` 族 **485 行**（单技 304/多技 181/'_' 占位 2，探针直读）+ 基表 Aspb→"AEer,Adis,Aroa"。四段落地：① objdata 新 `abilities/spellbook.rs` `collect`（keyed 级联表直读 code/DataA1 两列**原文**——不经 AbilityData 数值族转换，DataA1 在 AIms/Aasl 族是数值同列不同域必须族门分叉；Aasl 壳 -0.15 与 Aspb 族数值坏数据双反例锁）+ `AbilityCatalog.spellbooks` 平铺字段；② VM `AbilityEntry.book` **来源标记**（0=直挂；非 0=该书授予）——`UnitAddAbility(容器)` 展开入册（level=1 假设档，只入 VM 册不触发世界 ability_learned）、`UnitRemoveAbility` **只拆该书授予条目**（独立直挂同码不误删——引擎「技能实例带来源」的记账形态；hero/hooks/invulnerability 三构造点随缝补 0）；③ `Interp::set_spellbook_contents` 注入面（初始化参数纪律）+ 桥 with_abilities 注入；④ 真档语料锁 `spellbook_corpus.rs`（483=485−2 占位、多技 181、FF4 壳 A2WJ→A2WO 锚）+ **级联语义记档**：图内 SLK 整表替换（239 刀定案）——基表 Aspb 本名在图局不可见（melee 局自然落基表，两态皆正确）。**勘察反转记档（FF4 全链余量）**：A2WJ 内含 A2WO 的基座是 **Aroc**（barrage）而非 AItb——`IssueImmediateOrderById(852625)`（ITEM_DETECT_BYBUFF）对 spell book 单位的引擎受理机制（疑容器通配接受）**未定案**，归真机/深逆向另刀。测试：三 crate 448 passed 0 failed、clippy -D 0、fmt -p 净。

> **无串 order id→技能直连（2026-11-07，第二百七十八刀〔三窗同候提交序先落〕，轨道① 3.11b 尾巴——277 记档余量兑现）**：物品被动族（引擎内建表无 OrderId2String 行）的 ById 令不走串路由——**勘察定案**（War3Patch/WAR3.MPQ 真档抽验）：AItb 的 Profile 段（`ItemAbilityFunc.txt`）**确无 Order= 键**，坐实该族引擎按内表 id→ability 硬编码分派；**顺手修真缺口**：`w3objdata/profile.rs` 清单漏 `ItemAbilityFunc.txt`（AIan/AIin/AIrs 的 aord=animatedead/inferno/resurrection 此前读不到——物品主动技族串路由随开）。件：`orderev/orders.rs` 扩 **ORDER_ABILITIES 120 行**（无串 id→单 ability 4CC，WaterKnight abilities 列单值无存疑行全收；被动族照实入表——受理口径假设档同径入令、拒绝归世界侧施法闸；Arev×7 多 id 如实多行）+ `order_ability_of()` + sim/native.rs **ById 第三级**：反查空串→直连表→**技能册 code 命中即施**（不依赖 aord 串注入——FF4 宝石 `IssueImmediateOrderById(dummy, 852625)`→AItb 显影尘真图链路打通）；防混淆：有串 id（852095）不落直连、未学者如实 false。orders.rs 506 行纯数据微超 §4.1 软目标不拆（远低于硬上限）。**v1 边界**：Aspb spell book 容器展开不做（技能册只认直接 UnitAddAbility——FF4 dummy 挂壳完整链待容器语义刀）；AIan 真档 aord e2e 归语料刀。测试：直连 cast/未学 false/有串不误中三档；w3jassvm 210+32 corpus + w3objdata 45 绿、clippy -D 0、fmt -p 净。

> **order id↔串全表（2026-11-07，第二百七十七刀，轨道① 3.11b 技能段收口——OrderId/OrderId2String 数据面 + 276 记档缺口的兑现）**：机制**外查定案**——order id 是引擎内建**递增枚举**（0xD0000+序号，同源 task 段 852291-852638 / event 段 852373+，无 JASS 串不入表）**非哈希派**；来源双交叉：Hive Workshop WaterKnight 实测表（2023-08 逐 id 暴力探测，thread 350361）× Luashine 引擎逆向 CSV（2026-03，同帖 #12）+ 本仓锚点三方互证（851971 smart=w3g 动作码 0x03 模型 / 851983 attack / 851986 move 与 w3replay w3g::orders 逐值对上 / FF4 852625=AItb 显影尘真图调用点）。件：新 `interp/orderev/orders.rs` **350 行全表**（有串行全收，§4.1 拆文件）+ `order_id_of`/`order_string_of` 翻查表——**表查优先于 4CC 分支**（表内含 "heal"/"load" 等 4 字符串，先走 4CC 会撞 rawcode 编码；表外 4CC 兜底保留——建筑升级 orderId==rawcode 特例）+ **hold→holdposition parity 修正**（旧 BASE_ORDERS 假串 "hold"——原版无此串，851993=HOLDPOS="holdposition"）+ 技能长串假设档翻真（"thunderbolt" 0→852095、"frostnova"→852226）+ **ById 施法入口闭环**（`IssueTargetOrderById(u, 852095, t)` → 全表反查 "thunderbolt" → aord 命中 → cast）；**852625 无串行维持如实 false**——引擎表该行本无串（ITEM_DETECT_BYBUFF 物品被动族），「id→技能直连」消费面归 aord 扩展另刀。测试：往返锚点扩（holdposition/852095/852226 双向、slow=852075 非 'slow' 4CC、852625 空串）；w3jassvm 209+32 corpus 绿、clippy -D 0、fmt -p 净。

> **Issue\*OrderById 整型半边（2026-11-07，第二百七十六刀，轨道① 3.11b——脚本施法入口的 Id 形态）**：`Issue{Immediate,Point,PointLoc,Target}OrderById` + `IssueInstant{Point,Target}Order{,ById}` **十变体从零值桩转真路由**——整型 order id 经 `orderev::order_string_of` 反查（与 OrderId2String 同源：基础命令段 0xD0000+动作码 + 4CC 段）归一串形态后复用既有四串路由（基础四令 + aord 技能串→`cast_ability` 铁路）。**覆盖边界如实记档**：技能长串 id 段（引擎内建表未引）反查空 → 如实 false——FF4 宝石 `IssueImmediateOrderById(852625)` 真图调用点是实证缺口，id→串全表归社区表+语料交叉另刀；Instant「即时令不清当前令队列」与尾参 instantTargetWidget（即效目标）同留余量（世界侧令队列未建，同径入令是最接近现状的诚实行为）；Build/Neutral 族（建造/中立商店购买，实参 unitId 非 orderId）桩册诚实留。测试：三段 id 锚点（stop 851972/attack 851983/move 851986）+ FF4 852625 如实 false + Instant 尾参忽略五连记账；w3jassvm 209+32 corpus 绿、clippy -D 0、fmt -p 净。

> **lobby L3：gs→lobby 收件面 + 真进程对拍（2026-11-07，第二百七十四刀候选〔提交前核号〕，轨道⑤+P2——272 记档「真进程对拍归 L3（多窗 target 锁避让）」兑现，P2「两客户端约战成功」全链收口）**：① **收件面** `lobby/results.py`（新）：`POST /internal/matches/{id}/result|absent` + `/internal/heartbeat`——HMAC-SHA256 `x-signature`（hex、对 **raw body** 验签〔FastAPI async + `request.body()` 解析前取字节——JSON 重序列化不保字节序〕）、幂等 200-already（Rust Reporter「2xx 全算成功」合缝）、serde 字段名逐字（MatchReport/players/stats/Heartbeat 四型 Pydantic——`stats` 键省略/`leave_tick:null` 两形都吃得下）；Store matches 域（台账独立于房间：孤儿局〔lobby 重启 gs 补报〕照收 + `room-{rid}` 命名约定 best-effort 回写终态）+ 房客视角 match 段带 result/absent 回显（真进程 e2e 的跨进程断言面）。② **真进程 e2e** `lobby/test_e2e_live.py`（新，pytest marker `slow`〔根 `pytest.ini` 新〕，uvicorn lobby × w3cli intapi builtin 3v3 **零语料依赖**）：档 A 约战全链（注册/建房/满员/start/令牌互不可见/gs `POST /join` 200 对槽——**PyJWT 签 ↔ Rust jsonwebtoken 验的跨实现合缝实证**；篡改 401/自签槽不符 409 负档；`w3cli client` 真客户端 TCP 直连 cmd_addr——tick 20× 快进下整局打完 exit 0 + 战报回环软断言）、档 B 缺席回环（join_timeout=1s〔`GsClient` 构造/`LOBBY_JOIN_TIMEOUT` 可配，生产缺省 120 不动〕无人连 → gs Reporter HMAC 上报 → lobby 记账 → 房客回显 `[0]`——gs→lobby 反向链全真进程闭环）。**对拍实证一处 gs 真缺陷随刀修**：`HostConfig.cmd_bind` 缺省 `0.0.0.0:0` 的回执 local_addr=`0.0.0.0:port` **不可直连**（Windows 10049 拒连，client 连 cmd_addr 即炸）——`w3net/intapi/host.rs` 回执归一 unspecified→loopback + spawn_session 级回执可连性锁（多网卡/跨机部署显式 bind 归 P3 记档）。顺带：reporter/tests.rs `fetch_update`→`try_update`（stable 1.99 deprecation 漂移保门禁）。**验证**：pytest 31 绿（20 既有〔healthz 断言随刀 +report 键〕+ 9 契约单测〔HMAC 三负档/幂等/字段逐字/房间关联/孤儿局/心跳〕+ 2 e2e）；w3net --features intapi 18+1+1+3 绿；clippy -D 0 + fmt 净（-p 圈定）。**门禁跑法**：e2e 前先 `cargo build -p w3cli --features intapi`（exe 缺席 = pytest.skip 明示——非静默绿）。余量：gs 心跳循环（10s 周期宿主任务）、缺席判负/回队列语义、真图整局战报长档、stats 世界终态抽取（host.rs d2 记档位）。

> **--models 默认翻档（2026-11-07，第二百七十五刀〔实取——274 被 L3 收件窗 2a83de2 按提交序先落，守卫式 amend 改号〕，轨道⑧+③——266-270 五刀连落后的观感终态收口）**：`--models` 旗标退役——`--art`+`--map` 双全时**默认开 3D 单位**（已验收增益人人有），`--flat-units` 逃生舱保留（旧 2D 观感对照/低配机）。件：cli.rs 旗标对调 + main.rs 传参反转（`!flat_units`）+ render.rs 语义注释。**冒烟三重证据**：① 不带旗标装载打印（模型种子+圆影）② vs 2D 基线像素差 4.6%（模型在场）③ W3RENDER_TRACE 定位英雄位 + 脚下像素簇——**金环 95 像素 + 选中盘 312 像素**（268/269 盘圈压影修复实证生效——此前多轮扫不到系英雄屏幕位估错，trace 定位后一次命中）。验证：w3cli lib 32 + bin window 23 + clippy window 档 -D 0 + fmt 净。

> **物品 tooltip 消费半边（2026-11-07，第二百七十刀，轨道⑩ 长尾·242 余量「物品 tooltip」UI 半边——264 数据面的消费闭环）**：物品格（1-6）悬停显示名称/说明——242 技能格 tooltip 同构的物品半边。**零 proto**（物品是静态表）：`ItemTextProbe`（4CC→ItemTip{name,description} 纯 String，NameProbe 同款探针第六同构）宿主快照注入，数据源 = 264 `ItemStrings` 侧表（级联整表替换生效版）+ `HeroPanel.items`（242 已下行，零新字节）。分层：w3render `hud/tooltip.rs`（ItemTip 型 + `refresh_tooltip` 扩 `HudKey::Item` 桶——命中数学复用，标题名〔充能附 ×N〕/正文 description，缺席回退 4CC）+ app.rs `WatchConfig.items` + Resource 注入；w3game `run_watch` += items；w3cli `item_text_probe`（name_probe 三行同构）+ watch_run 接线。改名记档：数据型 ItemTip（避撞 hud 既有 ItemText 组件）。**验证**：w3render 204/254(window) + clippy 双档 -D 0；w3game window 25；w3cli bin 真档测（I007 Manta 名含 Illusion + 说明非空〔键迁移面〕+ 查无 None——**整表替换边界记档**：amrc 等基表经典物品被图内 1025 段替换顶掉，探针如实 None）。242→264→270 tooltip 链闭。

> **impostor 观感补件：地面圆影 + 自英雄金盘（2026-11-07，第二百六十七刀，轨道⑧+③——266 观感两缺口的兑现）**：① **圆影**：画进 impostor 画布——`place::draw` 之前同 View/Screen 投影 ±34 世界单位地面 quad（`draw_shadow`：Blend::Alpha/双面/不写深度/unshaded，两三角形直投 `Target::triangle`；模型不透明趟随后覆盖重叠区）；`ModelSupply.shadow`（宿主 watch_models 照 render3d load_shadow 装载 `Textures\Shadow.blp`，arcs move 前取用）；缓存键不变（影子有无是供给期定死的事实）。② **自英雄金盘**：modeled 分支 `is_self` 时脚下半透明金盘（SELF_OUTLINE × 0.35、半径 1.25×半高同选中盘族、z 压画布下）——2D 金描边被 impostor 顶替后的等价标识。**验证**：w3render 204（+1 圆影合成测：窄墙外影区像素在场/无影对照透明）+ 双档 clippy -D 0 + 探针测 2（+Shadow.blp 在场断言）；视觉冒烟判读：单位脚下椭圆暗影贴地（中央英雄+右侧蓝色单位例证）、「悬空漂浮」→「站在地上」。**记档**：金盘两跑判读未见（选中盘同现况——疑本跑英雄绑定/选中期序；spawn 与选中盘逐字同构、is_self 有 scene 测锁）——安静机复验归余量。余量：EVTS 特效、子 tick 插帧、24 队色、默认翻档、按包围盒定画布、R4 3D 地形。

> **盘圈压影：圆影吞盘 z 序修复 + 金盘孤儿笔收编（2026-11-07，第二百六十九刀，轨道⑧+③——267 余量「金盘复验」的兑现与再修）**：267 圆影进 impostor 画布后，盘圈族（选中盘 z−0.0002／悬停圈 z−0.0003／金盘 z−0.00005）全垫在影下——盘径常小于影径（影 r=34 世界恒定、盘 r∝size_px），modeled 单位的选中/悬停提示被自身圆影盖没（267 记档「金盘两跑未见」的真因）。**修法（modeled 分支限定）**：金盘 +0.00015、选中盘 +0.0002、悬停圈 +0.00012（hover_z 纯函数）——阶梯 圆影(+0.0001)<悬停<金盘<选中<血条(+0.0003)，2D 路径 z 序原位逐位不动；悬停需 modeled 判定 → `ModelRt::is_modeled`（pose∧resolve_layer 只读谓词）。**收编**：267 落库后孤儿金盘笔（1.25→1.4×半径、0.35→0.55 alpha——北弧露选中盘外成独立金环）随刀入库。**验证**：w3render 204/254（+1 z 阶梯锁）+ 双档 clippy -D 0 + fmt；冒烟确定性像素判读：金盘暖带实拍在场（竖切 (110,84,46)×72px、R-B≈64、r≈34phys 实心盘——267 不可见项翻正）、绿影盘 89 簇无回归。余量：悬停圈交互级复验（无头窗无法驱动鼠标）、金盘 α/半径观感微调。

> **重连 PlayerUnits 全量重补回归锁（2026-11-07，第二百六十八刀〔提交序核号〕，轨道⑥——223 余量③收口，零语义改动）**：223 修迟到玩家时记档「重连场景 PlayerUnits 全量重补语义（reset 钩子同径，未单测）」——本刀补锁。机制实证已备：w3net sim.rs 连接路径对玩家槽恒调 `reset_outbox`（清 `units_sent` 差分缓存，下一拍整补重发）。新回归锁 `reconnected_player_gets_full_units_refresh_after_list_reverts` 钉**重连形最毒边**（区别于迟到形的未消费缓存投毒）：首会话已消费 → 离线期列表演化（+300）→ **回稳**（缓存恰等于当前列表，差分判无变化静默——216 病根的重连变体）→ reset（=sim.rs 重连钩子同径）→ 下一拍整补全量当前列表（全量替换非增量）。夹具共享状态泵（`Arc<Mutex<Vec>>` 测试直驱，免疫 player_units 调用计数）。验证：w3server 75 绿（+1，域文件 latejoin.rs 自续）；clippy/fmt -p 圈定净。

> **窗口单位 3D 模型（2026-11-07，第二百六十六刀，轨道⑧+③ ART3D R3 收官——impostor 路线）**：实时观战窗口的单位从 2D 图标精灵升级为 3D MDX 模型（`watch --models`，`--art`+`--map` 双全）。**前置全就绪下的纯接线刀**：动作码/朝向桶（EntityState）、rawcode（EntityTypes 下行）、Bank/Animator（R3.2/3.3）、CPU 软光栅栈（place::draw，397 模型语料锁）全在，缺的只是进窗口。**分层**：① w3render 默认档新 `scene/model/impostor.rs`——内容寻址键（模型层[rawcode 优先/kind 兜底，`Bank::resolve_layer` 新面]×动作×帧桶[10fps 量化]×朝向桶[16]）+ `render`（`place::draw` 固定斜俯视 View[90°/52°，right=+x/up=北+Z 恰与 2D 相机屏幕轴对齐]、`Placement.at=[0,0,0]` ⇒ 脚锚点=(ox,oy) 精确反推）+ LRU 缓存（cap 192，逐出键 `take_evicted` 待领——窗口同步摘 GPU 句柄）；同键必同图 ⇒ 键的一生只上传一次（十个小兵同模型同帧同向共享一张）；`Animator::poses` 新出口（自有数据快照——解「units() 借 Bank 与缓存可变借用两不相容」）。② window 档：`ModelSupply`（kind 档种子 + rawcode 惰性探针，探针模式第五同构；类型沉在默认档供宿主无窗引用）经 WatchConfig 进 `Viewer`，`pump_frames` 里 advance（惰性装载+状态机+落快照），`sync_units` 模型命中画 impostor 精灵（Anchor 组件指向画布脚锚点、z 沿 -world_y 序、ghost 0.55/幻象 0.60 tint 同 2D 常量）、未命中走原 2D 路径**逐位不变**（美术是增益不是门槛）；`WatchArgs.map` 的 Terrain 以 `Arc<Terrain>` 直传（ground_z）。③ w3game `run_watch` += models 参数；④ w3cli 新 `watch_models.rs`（watch_terrain 先例；GameData+overlay_map+级联+图压顶 = hud_icon_probe 同配方；KINDS 表与 render3d 同表双份记档——本刀刻意不碰其占用面）。**加菜修复**：tri.rs `Blend::Add`/`Modulate` 把 alpha 写死 255——impostor 画布是本混合器**第一个透明底消费者**，加色层（队伍辉光/英雄光环）把画布烧成不透明暗板=窗口黑底板根因（冒烟双跑对拍实证：黑像素 9.79%→6.00%、矩形黑段数十→1）；`add` 改按加色亮度计覆盖度（纯黑加色纹素零贡献）、`mul` alpha 相乘，不透明底行为保持（离线 corpus 全绿零漂移）。**验证**：w3render 默认 203（+5：脚锚点/同键逐字节/朝向入画/帧桶量化/逐出账目）+ window 252 全绿；w3game window 25；w3cli lib 32 + 真档探针测（hfoo 两队真出模型/查无 None）；clippy 双档三 crate -D 0；fmt -p 圈定。窗口冒烟 = serve --map --solo + watch --models --shot 双证据（impostor 区像素 ≠ 平色块 + 视觉判读模型剪影/走路帧差）。**余量**：EVTS 一次性特效（§5 事件族语义归模拟线）、模型地面圆影、自英雄金描边、子 tick 60fps 插帧、24 队色、按包围盒定画布、性能基准数、默认观感翻档（v1 显式旗标护他窗截图基线）。

> **物品 tooltip 数据面（2026-11-07，第二百六十四刀，轨道⑩ 长尾·242 余量「物品 tooltip」数据半边）**：`ItemStrings` 侧表（238 同构）——探针定案：基表 133 段五键面（中文补丁层 277 段胜级联）、图内 **1025 段整表替换**（997 I0XX 自定义物品）；**键迁移铁证**——DotA 优化图把悬停文本迁 `Description=`（Tip/Ubertip 置空，Manta I007 锚），消费面合流归显示层另刀。物品无逐级表（值内逗号是文案）。验证：objdata 45+13（新语料锁两件）+ clippy/fmt/体量全绿。UI 消费半边待 proto/render 面空闲另刀。

> **幻象 fill alpha 收口（2026-11-07，账面第二百六十二刀·内容随 6f76fd8 入库，轨道⑦/⑧·253 外科滞留件 + 260 移交兑现）**：renderer.rs fill alpha ×0.55 块落库（ghost 压色/幻象压透明正交；headless 光栅与 Bevy 同吃 Rgba.a 单点缩放）+ 260 挂起测摘 #[ignore] 复跑转绿——幻象色块 0.55/贴图 0.60 双档并存即 DotA 观感定案，253→260→262 链闭。w3render --lib 198 绿。
> **变身形态表（2026-11-07，第二百五十九刀，轨道⑩ 幻象/变身勘察切片③）**：引擎侧从零落 AEme 族换装语义——探针定案 `UnitID/DataA/HeroDur` 三列（12 技全真身；ANcl 402 复用行零 UnitID = 优化器噪音，族门只认 AEme）。四 crate 链：objdata MorphUnits 侧表 + morph() 访问器（HeroDur 复用既有列）→ jassvm MorphProfileWire → w3sim `world/morph.rs`（画像表 + Effect 相位换装 + 寿命拍回归快照 + 哈希寿命桶；血魔按新上限钳位假设档记档）→ 桥 install/构建注入。验证：sim 130（+3）+ objdata 语料锁 + bridge 84+12 + clippy/fmt/体量全绿。勘察四切片至此 ①②③ 全落（④ 视觉区分在途两窗）。

> **悬停光圈（2026-11-07，第二百五十五刀，轨道⑩ S4·227 记档余量③）**：cursor 下世界实体脚下一圈弱化圆盘——悬浮标签（254）答「叫什么」，光圈答「指的是谁」，点前即知命中目标。w3render `app/hover.rs`——`HoverRing` 全局单节点（NameTip 同构）：`input::cursor_screen`（本刀 pub(super) 公共化，hover 与点选同坐标空间；name_tip 删同式复制=254 记档欠账收口）→ `Scene::pick` 同遮挡序（残影不命中）→ 选中盘同族放大弱化档（1.45×半高、−0.30×偏移同式、SELECT_RING alpha 0.14、z 压选中盘下——同悬停+选中两圈同心、选中优先）。验证：w3render window 244 绿（+2 布线锁/几何锁）+ clippy window 档 -D 0 + fmt 净。
> **单位名称悬浮（2026-11-07，第二百五十四刀，轨道⑩ S4·227 记档余量②）**：hover 世界实体 → 头顶显示单位名。**分层（IconProbe/CastShapeProbe 第三同构）**：w3render `app/name_tip.rs`——`NameProbe = Arc<dyn Fn(u32)->Option<String>>`（rawcode→名）+ `refresh_name_tip`（`Scene::pick` 同一套遮挡序命中 → `view.rawcode` → 探针 → 文本定位实体头顶 screen 坐标；残影不命中=pick 内建；rawcode 缺席=不显示）；ASCII 前缀过滤 + 回退 4CC + 24 截断（内置字体无 CJK，中文安装名回退码——211 先例）；宿主 w3cli `name_probe`（GameData open+overlay_map+unit_catalog 三行=serve 同款，names 侧表 183 刀直读）经 w3game 透传进 WatchConfig。缺席链全降级（无 --art / 装载失败 → 回退 4CC）。验证：w3render window 239 绿（+6：ASCII 透传/CJK 回退/24 截断/查无回退/无探针回退/布线锁恰一隐藏节点）+ w3cli bin 真档锁（hfoo→Footman、E002 图内覆盖有名、查无 None）+ clippy 三 crate window 档 -D 0 + fmt 净。证据见 [分层验收](acceptance.md) 名称悬浮节。


> **体量门禁四红拆模块（2026-11-07，第二百四十八刀候选→提交序核号，轨道⑥）**：file_size_limit 硬上限红×4（242/244/245/247 四刀增量累积推过线）全数收口——w3bridge `backend.rs` 808→壳 128 + `backend/sim.rs` 687（`impl SimBackend` 整块迁出，E0119 禁按域拆块；world_mut/true_sight_of/cell_of 提 pub(super)）；w3server `session/tests.rs` 857→570 + `tests/supplements.rs`（下行伴随五测族，Pump 路径迁层 crate::）；w3sim `combat/tests.rs` 840→645 + `tests/{crit,illusion}.rs`（PRD 暴击/幻象输出率两族）；`world/tests.rs` 822→718 + `tests/detour.rs`（寻路绕行族，Rng 随迁）。纯搬家零语义、测试名与计数零漂移（sim 127 / bridge 84+12 / server lib 74）；**file_size_limit 全仓归绿**。过程：session 拆模块窗与本窗互让事故（其让路在先、本窗误读回让、复收定案）+ detour #[test] 回溯盲区（两测险静默失挂，HEAD 重提取 + 计数断言修正）。

> **tooltip 色码富文本（2026-11-07，第二百四十三刀，轨道⑩ 长尾·242 余量①）**：242 下行链的显示半边收尾——`|cAARRGGBB`（alpha 首位、大小写不敏感）+ `|r` 复位两形解析（238 值形态实证边界；malformed 字面回退、`|n`/占位符观察缺席记档），Bevy 0.19 span 模型池化渲染（父 Text + 固定池 TextSpan 子实体 8/24，末态缓存免逐帧重写，溢出段文本并入末段）；hud.rs 764→646——tooltip 面整段迁新 `hud/tooltip.rs`（438 行，240 刀目录共存同构、app.rs 零触碰）。验证：window lib 232 绿（+10 解析器/池结构测）+ 集成 25；fmt 净；clippy 本刀面零。证据见 [分层验收](acceptance.md) tooltip 色码节。

> **A5 空间音效（2026-11-07，第二百四十六刀（候选 243 让号——245 被幻象窗 e5b560d 落走后按提交序实取，首记 243 系提交前未核号笔误，勘误于此），轨道⑨ 声音线排期末项）**：事件声的距离衰减 + 声道占比。**探针定案**：A3a 表空间三列全表同值 Min=3000/Max=10000/Cutoff=100000（1155 行无一例外——3000 约一屏内全音量、3000..10000 线性滚降、100000 永达不到形同虚设；分布锁钉死）。**分层**：w3render `sound.rs` 纯函数层（`attenuation` 线性 rolloff + `pan_gains` 线性和恒一 + `spatialize` + `SoundGate::Listener` 每帧 `pump_frames` 刷新）→ 触发带源位置（`ClientView.entities` 直读；死亡当帧实体已删/残影 = 不空间化诚实降级）→ w3game `Speaker::play_spatial`（mono 展开双声道；stereo 只音量不偏置——恒和增益会把居中立体声减半、恒一增益极侧放大 2 倍，无超越函数下无两全，语料事件声全 mono）→ 宿主 art.rs 三列直译。**混音不新做机制**（rodio 系统混音器天然多声并行 + gain clamp）。验收：w3render 196/window 232 + w3game audio 21 + w3audio 全套（分布锁）+ w3cli art/sound 绿；clippy 双档圈定净；fmt 净。证据见 [AUDIO](AUDIO.md) §4.8。


> **幻象复制核（2026-11-07，第二百四十四刀，轨道⑩ 幻象/变身四切片的头刀——勘察 5e6e74d 关键路径）**：引擎侧全空白面（IsUnitIllusion 恒 false 桩 ×3198）落复制核三件：① w3sim `World::create_illusion(source, lifetime_ticks, absorb)`——源全字段复制 + 新 id + 幻象标记/寿命/吸收率三字段（进哈希；**继承当前 HP 非满血**；指令态 goal/path/attack 与施法/冷却不复制——原版镜像站桩待命）；timers 拍寿命递减归零消散（死亡事件抑制假设档）；② SimBackend 两钩 `world_is_illusion`/`world_create_illusion`（默认桩不破坏）+ 桥 WorldBackend 实现 + jassvm 宿主面 `world_create_illusion_via_backend`；③ `IsUnitIllusion` 真值（classify 桩 ×3198 拆除——真值 = 世界 illusion 位经钩读回，无桥接 false 保持）。验收：sim 125（复制对拍/寿命消散/哈希三态）+ jassvm 208 + bridge 84（真 tick 消散链）全绿。**脚本消费刀（AOmi handler 触发/幻象句柄映射/伤害吸收 combat 面）= 切片②③**。证据见 [分层验收](acceptance.md) 幻象复制核节。

> **技能 tooltip 下行+hover UI（2026-11-07，第二百四十二刀，轨道⑩ 长尾·238 数据面的消费半边）**：下行 = **HeroPanel 同拍伴随**（ADR-0004 泵供给 + ShopCatalog 去重同族）——w3proto tag 12 `AbilityTexts`（entry=code+level+name+tip+ubertip，色码/占位符透传）+ `ClientView.ability_texts` 册；w3server Pump 供给（默认空）+ panels 变更拍广播 slots+观察位（全局 (code,level) 去重）；桥 `with_ability_strings`（Arc）+ `ability_texts()` 供给（hero_panels 镜像活体扫描 + emitted 增量——升级换级号补发）；serve 泵直通 + 组装链注。UI = hud.rs tooltip 面板（S4 contains_point 命中复用：悬技能格显示 name/tip/ubertip，册缺席回退 4CC、未学格不 hover）。验收：proto 28/server 70+8（发射三态）/bridge 83（增量三态）/render 218 + 真图 tavern 2 + dota_map 16+8i 全绿；clippy/fmt 净；顺带零号止血 239 孤儿 doc+ReadAll 死码、237 unused mut。**tooltip 链全通**：学技→panel 变更→文本伴随→hover 出文案。证据见 [分层验收](acceptance.md) 技能文本下行节。

> **技能字符串数据面（2026-11-07，第二百三十八刀，轨道⑩ 长尾首项数据半边）**：hover 技能格的名称/说明文本源定案与落地。**探针定案**：真身 = `Units\*AbilityStrings.txt` 族（meta atp1→Profile/Tip 只是半边；war3.mpq 全族 + War3Patch 中文覆盖 + **图内隐藏段整表替换**——DotA [AHbz] 影子码位 "Nether Blast"/[Aamk] "Attribute Bonus" 英文全量）；值形态 `Tip=`/`Ubertip=` 逗号逐级 + `|cffffcc00` 色码 + `<码,DataA1>` 占位符。落地 `w3objdata::AbilityStrings`（strings.rs 同构侧表 + `","` 三字序列优先的两形切分——引号形条目内英文逗号安全 + 越界钳末条 + 空条目归一）+ `GameData::ability_strings()` 访问器；语料锁：图内覆盖稳定英文钉（Aamk Ubertip 2/6/20 points **与 236 加点刀阶梯互证**）。**UI hover/下行半边另刀**。证据见 [分层验收](acceptance.md) 技能字符串节。

> **属性加点收官：Aamk「+」三围消费全链（2026-11-06，第二百三十六刀，204 余量①+学技链第三环——原窗 ① objdata 已落、本刀接力 ②③④）**：`HeroEntry` 技能三围层（str_s/agi_s/int_s，装备层同构独立层）+ `sync_skill_stats` 挂**五突变出口**（abilities.rs 四 native + SelectHeroSkill 首学；引擎径 Order::LearnSkill 内部复用 native 两臂天然覆盖）+ `set_ability_stats` 宿主面（`AbilityLadderEntry` 线型，桥 `with_abilities` 从 `hero_stats` 侧表整级枚举搬运——空洞在目录层内插抹平）；stats() 三层合成（基值+装备+技能，世界派生链口径）+ `GetHeroStr/Agi/Int` 分臂（true=全层/false=纯基值——原版绿字面板语义）。真图 e2e：Aamk×10 逐级累计==目录阶梯、分臂不动、满级拒三冻结。至此「+」按钮链全通：点 → LearnSkill → 五闸 → 入册/升级 → 阶梯重算 → 派生链全出口。证据见 [分层验收](acceptance.md) 属性加点节。

> **-random 选人→面板→绑定链定位 + demo 幂等重发（2026-11-06，第二百三十二刀，轨道⑩——225 头像刀正向档开放项的闭环）**：三层诊断定案——单人局 e2e 面板 2.3s 到达（发射侧/脚本侧洗清）、bots 迟到变体仍生效（选人窗不吞）、进程内宿主+外部 watch 确定性复现并经宿主世界观测 `hero0=None` 锁根因＝**demo 固定 20s 单发的时序脆弱**（世界年龄未知，老局迟到被吞）。修复＝demo `-random` 幂等重发轨道（6..=15 每 2s、绑定即停、耗尽放弃）；终验＝宿主 hero0 落座 + 截图判读头像真图/hero 绑定/HP·MP 全亮——**225 头像正向路径自此实证**。沉淀 `window_smoke_host`（#[ignore] 进程内固定端口宿主，镜像名免疫多窗进程战——满载期窗口冒烟配方）。e2e 双锁常驻。证据见 [分层验收](acceptance.md) -random 选人链定位节。

> **HUD 头像框真图（2026-11-06，第二百二十五刀，轨道⑩ S4 余量）**：221 备好的单位图标面（`UnitCatalog.icons` → 探针 units 回退）+ 131 的 `ClientView.rawcodes` 旁路 → **零 proto/零探针改动**的消费刀：`PortraitBox` 内 44×44 `PortraitIcon` ImageNode（Hidden 起），`update_hud` 以 `rawcodes[hero]` → `IconCache.handle(code, 1)` 解出即点亮；缺席链任一环回退阵营色块。配对 Without 修复 B0001（头像/技能/物品三层图标 Query 互斥）。**捎 demo `-random` 段**（input.rs 状态机 stage 6：RI2 门 20s 后直发选人令、移动循环顺延——打字剧场已由 `-ap` 段实证不重复）：demo 自此有英雄，后续冒烟自动走英雄在场形态。验收：212 绿 + clippy/fmt 净 + 回退档窗口实证（灰块/spectator 截图判读）；**正向档开放项**：`-random → HeroPanel → 绑定` 链首次暴露（tick 1018 仍 hero -），待安静机器 ledger 定位（223 选人锚 v2 疑似相邻）。证据见 [分层验收](acceptance.md) HUD 头像框真图节。

> **酒馆货架行图标（2026-11-06，第二百二十一刀，轨道⑩ S2 余量/S4 首件）**：218 英雄名后货架仍纯文本——「认英雄」差头像。**探针定案**：unitUI.slk 无图标列（25 列实证）、DotA 优化图无 w3u（自定义单位全在图内 SLK 影子表）——单位图标唯一源 = `uico` 元数据行 → Profile 段 `Units\*UnitFunc.txt` 的 `Art=`（usei/useu 同一条正规链）。三段：① w3objdata `UnitCatalog.icons` 侧表（185/185 全量 DotA 酒馆英雄、基表 836 全量）；② w3cli `hud_icon_probe` 链尾挂 units 回退（**探针签名/转发点零改动**——render.rs/watch_run 不碰，R7 错峰约束自然消失；level≥1 才查、禁用形键不碰单位族）；③ w3render `shop.rs` 行容器化（18×18 图标 ImageNode + IconCache 复用，缺图隐藏回退文本；**布局行距与 row_at 命中数学同源收口**——此前 row_gap 2 + 文本自适应高 ≈18px 与 ROW_H=20 手算漂移）。验收：corpus `unit_icons.rs`（E002→BTNRevenant 语料锚）+ 真档探针测（E002 64×64、(E002,0) 如实 None）+ headless 布线锁（12 行图标层/文本层/初始隐藏）+ clippy/fmt 净。余量：HUD 头像框真图（同数据源）、物品名（S3）。证据见 [分层验收](acceptance.md) 酒馆货架行图标节。

> **酒馆货架英雄名（2026-11-06，第二百一十八刀，轨道⑩ S2 英雄名半边——S2·UX 窗拆双刀并行的另一半：选人期相机锚+购后英雄自推已由其窗落，本刀补显示层）**：S1 落地后货架链路（158 面板/180 BuyItem 单位面/191 shop_buyer）已全通，真人点击选人的最后缺口 = **条目 4CC 天书**（酒馆 12 英雄显示 E00X）。名字走服务端数据路径（不经美术探针——转发点 render.rs/watch_run 在 R7 在途面，刻意绕开）：① w3proto `ShopEntry` + `name: String`（put_text 同 Scoreboard 款、摘 Copy；空串=回退 4CC）；② w3bridge `ScriptedGame` 自留 `unit_names` 快照（183 刀 Name= 侧表，item_prices 同先例——此前只灌 VM 的 GetHeroProperName 面）+ `ShopCatalogItem` 五元组（units 面查名、物品面空串——物品名归 S3）；③ serve 泵转换臂带名直通（w3server supplements 纯透传零改动）；④ w3render `row_text` 名先（ASCII 门——内置字体无 CJK，211 先例；空/非 ASCII 回退 4CC；24 字符截断）。验收：w3proto 27 / w3bridge 80（新 Sellunits 出生种子带名测）/ w3server 67+8 / w3render window 207（row_text 四案）全绿；e2e serve_map_tavern 2 绿——**6.83d 酒馆英雄条目全量 ASCII 名零缺席**（数据面锁）；serve_map 5+2i 基线绿（行为保持）。捎 S1 整局验收闭环：winner=0@16389、sent=2795、249.53s（AFK 人类 + 9 bot，台账四族）。余量：货架行图标（IconProbe 扩 units 面，错峰 R7 后）、物品名（S3 外部数据源）。证据见 [分层验收](acceptance.md) 酒馆货架英雄名节。

> **实时窗口地形真贴图立项（2026-11-06，ART3D R7，轨道⑧+③ 双轨，[ART3D.md](ART3D.md) §4）**：solo demo 窗口观感缺口定案——真贴图烘焙管线（`terrain_art` 变体库 + `bake_with_art`，R4 离线已实证）从未接进实时窗口：`w3game/window.rs` 硬走程序配色 `bake`，`watch`/观察位（含 `serve --map --solo` demo）地形呈色块示意图；单位侧本就是图标精灵（美术表 6 张）。R7 = 烘焙上移 CLI（`watch_run` 按 `--art`+`--map` 走 `bake_with_art`，成品 `TerrainImage` 交 `run_watch`，w3game 不碰 MPQ 分层约束保持；缺席回退程序配色，ADR-0002 双层纪律不变），小地图同刀免费升级。不在范围：单位 MDX / 3D 地形进实时窗口（R3 等 §5 契约）。**已落（2026-11-06，第二百一十九刀——216/217 被 S2·UX/S5 窗按提交序落走、218 由 S2 名册窗 93ab6db 落走，顺延）**：`w3cli::watch_terrain` 预烘焙直传 + 三档回退（旧行为逐位一致），e2e 9/9 满命中/像素差 0.954，Vulkan 两档实拍对照过——solo demo/观战窗口地形自此真贴图。

> **聊天下行广播（2026-11-06，第二百一十四刀，接 211 聊天输入框 v1 记档的「下行广播另刀」）**：`ServerMsg::Chat { player, text }`（tag 11，事件消息——不进关键帧/增量流、不参与重连恢复）+ session 聊天冲刷处全员广播（slots + 观察位，含发送者回显 = 原版语义；序 = 生效序 (player,seq) 升序，确定性）+ `ClientView.chats` 环形缓冲（cap 8）+ 窗口聊天日志显示（输入行上方 5 行、最新在最下、`P{n}:` 槽号前缀）。e2e：真 TCP builtin 5v5 三视图（回显/邻座/观察位）按序各收；窗口冒烟 Vulkan 实拍 `P0: -ap` 出画。真人链聊天双侧闭环；余量：按龄淡出/玩家名册/中文 IME。证据见 [分层验收](acceptance.md) 聊天下行广播节。

> **单人可玩轨道立项（2026-11-06，轨道⑩，[SOLO.md](SOLO.md)）**：目标 = 一个真人从窗口进场在真图 6.83d 打完一局的最小闭环。立项时差距清单：①单人组局形态（S1）②酒馆点击选人 UI（S2）③物品商店目录数据源——本地不可得记外部阻塞（S3，162 探针定案）④聊天下行广播（已归 214 刀在途）⑤UX 长尾（S4/S5）。**S1 设计定案：bots-as-clients**（裸组装 + 服务端 9 bot 客户端走真人 TCP 径驱动，人类第 10 座零介入）——复用 187/190 已实证策略，零改 w3bridge/w3sim/w3proto/w3server，与 214 文件面零重叠。**S1 已落（2026-11-06，eb09b66，第二百一十五刀按提交序）**：`serve --map --solo` + `w3cli::solo` 驱动器（bot 军团连接/RI2 门选人/窗驱动推塔）+ e2e 冒烟/整局（`serve_map_solo.rs`）；S2 酒馆选人 UI 的 live 选人窗前提自此就绪，S5 单人验收档解锁。**S5 已落（2026-11-06，按提交序核号见提交）**：acceptance human 层解封为两档运行——`ten-full-match`（十真人档 = 验收基线）+ `solo-full-match`（单人档 = 产品化口径，claims 分立不顶替），本机 release 全跑 PASS；捎 tenhumans 阵营重钉 0 队（两跑稳定 + 跨类一致，未 bisect 归因——209/210 语义刀群为疑似拐点），详见 [分层验收](acceptance.md) human 层解封节。

> **S3 物品商店目录定案反转（2026-11-06，第二百二十二刀，轨道⑩）**：162 刀「DotA 物品店目录本地不可得（外部阻塞）」被探针三层推翻——① **导入改版底表范式**：本图无 w3u/w3t，自定义单位全走图内导入 `Units\{UnitData,UnitAbilities,UnitUI,UnitBalance}.slk` 改版（w3x 8.2MB vs 列名 775KB，隐藏内容即此——GameData 级联 overlay 本就读它）；② **六物品店静态货架**：n00V/n00W/n002/n00X/n009/n0HE 的 `Sellunits` = h0XX dummy 单位表（真物品的货架化身，酒馆卖英雄同款机制——162 只查 Sellitems=0 而漏 units 面有货）；③ **真物品数据在脚本字面量**：`InitTrig_Recipe_Definitions` 平行数组（FT0/FR0/FP0=dummy 组件/FQ0/G00=图标/GI0=充能/FU0=价格，十进制 I0XX/h0XX 码），dummy 金价与 UnitBalance.goldcost 互证（h03L=1800/h03X=775）。购买机制：引擎卖 dummy（店 abilList 带 Asid/Apit）→脚本 SELL 处理器换真物品。数据锚锁 `w3objdata/tests/shop_stock_corpus.rs`；实施刀两发现：SLK 行继承未应用（h03M 承接 h03L 价）、基表 NeutralUnitFunc 未入 sales（ngme 缺席）。

> **主线程栈溢出修复（2026-11-06，第二百一十三刀，接聊天输入框窗板面警示①）**：debug 构建下一切主线程形态（`--help`/`sim`/`bake`/`serve --map`/`view`/`render`/`watch --demo`）`thread 'main' has overflowed its stack` 秒炸。探测定案（TEB `StackBase`/`StackLimit` 水位探针 + 合成树对照）：**非 MPQ/地图装载/JASS 初始化递归**——debug 下 clap derive 构树（`<Command as Subcommand>::augment_subcommands`）按变体数线性累计栈深（MpqCmd 5 变体 128KB / MapCmd 10 变体 300KB / 顶层 30 变体 864KB / `Cli::command()` ≈1.0MB），release 同构树仅 139KB、手构 40×12 合成树仅 40KB → debug 栈槽不复用造成的单函数帧膨胀（`Arg`=600B/`Command`=712B 搬运），Windows 主线程 1MB 储备刚好越界（连 `--help` 都炸）。修复：`crates/w3cli/build.rs` 给 bin `w3cli` 发 `rustc-link-arg-bin=/STACK:16777216`（MSVC；GNU 走 `-Wl,--stack`）——只抬 PE 栈**储备**（commit 仍 4KB 按需增长），窗口形态保持主线程（Bevy 事件循环不动）。验收：PE `SizeOfStackReserve=16MB`；debug 主线程 `--help`/`sim`/`bake`/`render` 全过、`serve --map` 正常起监听、窗口 `view --shot` 出真图、`serve + watch --demo --shot` 端到端出画（HUD/小地图/聊天行）；回归闸 `tests/cli_startup.rs` 真启子进程。证据见 [分层验收](acceptance.md) 主线程栈溢出节。

> **DISBTN 禁用图接线（2026-11-06，第二百零八刀，接 187 余量③；207 候选被换装刀 a2d3db9 按提交序占走，实落 208）**：未学技能格从「正图灰 tint」升级为原版双层禁用——探针层单点兑现（w3cli `hud_icon_probe` 闭包 `level==0` 禁用形：DISBTN 真图优先 hit 即终观感、miss 正图像素烘灰 ×0.35）；IconProbe 等级语义升级 0=禁用形/≥1=正常形（物品恒 1）；w3render tint 退役（观感进贴图，单数据流）。验收：真档级联测（AHbz→DISBTNBlizzard 亮度比偏离 0.35 证非烘灰同图 / A0BF 无 DISBTN→烘灰比 ≈0.35）。主树被推挤窗在途挡编译——门禁全绿于冻结 worktree（168/198 先例）。余量：物品冷却禁用态、166「+」亮起。证据见 [分层验收](acceptance.md) DISBTN 禁用图接线节。

> **世界侧槽位换装（2026-11-06，第二百零七刀，203 余量①的兑现——Match 侧 12 座（203）就绪而世界侧 `dota_player_layout`/`configure_dota_slots` 仍 DotA 硬编码：人类槽不在 1-5/7-11 形的图，chat/panels/controller_flips 全错路（`PlayerLayout::native(player)` 逆映射指错槽））**：三件——① `human_slots` 单一事实源（人类按 id 升序 → `(原生槽, 座位, 队)`、阵营 = 势力首现序；超 12 人/二组上限/玩家号越 VM 16 槽如实拒）：`match_layout`（Match 侧）与 `world_player_layout`（世界侧）同源消费，两侧座位/队号不漂移（闸与回灌对位的前提）；② `world_player_layout`：DotA 宿主缺省（`DOTA_OWNERS`/`DOTA_TEAMS` 常量化）为基 + w3i 在册人类覆写——**学技窗警告内化：w3i 势力掩码对非人类槽撒谎（6.83d slot 6 掩码属近卫、实为天灾电脑；0/6 名下有泉水/商店）**，非 w3i 槽队号保宿主缺省不推导（索敌不破坏）；③ `configure_slots` 泛化：w3i 在册玩家为准（人类 User / 电脑 Computer / 中立救援 Empty）、缺席 0/6 保 DotA 电脑缺省、本地视点 = 首位人类（DotA 同为 1）。`dota_player_layout`/`configure_dota_slots` 保留为 DotA 基线（coverage/dota_map 诊断链零改动）；顺带 w3bridge `PlayerLayout::team` 开公开读面（缺省/推导对拍用）。验收：DotA 同形锁三件（合成锚 + **真图语料锁 6.83d == 硬编码逐位** + configure 逐槽对拍）+ 异形 12 人（座位/队号跟 w3i、0/6 人类覆写电脑缺省、w3i 在册电脑 Computer、缺席槽 Empty、视点 = 首位人类）+ 越界拒 + e2e 基线复跑（dota_map 15+7i / serve_map 5+2i / tavern 2 全绿——世界侧换装路径的运行时行为保持）。余量：多势力二队上限（203 余量②）。证据见 [分层验收](acceptance.md) 世界侧槽位换装节。

> **学技链首学（2026-11-06，第二百零六刀，接 realpush 链级事实二；205 候选被 AI 接管刀 85abf26 按提交序先落，铁律 9 实落 206）**：真人链技能参与的引擎侧根因拆除——`engine_learn_skill` 旧闸 `cur<1` 把首学一并拒（原版「学习」=入册；DotA 英雄出生册恒 {AInv}，Q/W/E/R 靠学技流入册；170 刀夹具预置册从未暴露此闸）+ `SelectHeroSkill`（真图 ×16）VM 零实现。三件：① HERO_SKILL 事件对（common.j 实证单位级 **79**/玩家级 **42**，紧邻 LEVEL 78/41；`Firing.learned` 槽 + `fire_unit_event_pair` 第 7 参 + `GetLearnedSkill`（真图 ×111）上下文外零值）；② `SelectHeroSkill` native（首学入册 1 级 UnitAddAbility 同径 + 学成点火双通道 + 在册幂等不升级 + 免费无闸）；③ `engine_learn_skill` 首学分叉（cur==0 入册臂 + 消点 + 点火；cur≥1 升级臂**补点火**——旧径升级不点火；闸序不变）+ 宿主面 `grant_skill_points`（native 臂单源）。e2e `dota_map/learn.rs`（真图整局链：进场 → `World::apply(Order::LearnSkill)` → 桥泵 → 首学 → 升级 → 点尽/满级拒；图内 overlay 把 AHbz 改 levels=4 探针实证，断言自适应）+ 机器补全 `load_bridged_game_inner(abilities)` 双门面（既有测试钉旧装配零影响，机器对齐生产链记余量）。Inc/Dec 直调不发事件（假设档）。余量：学到的技能施法真径（五相位已备，下一环）、拒因回执、dota_map 机器对齐。证据见 [分层验收](acceptance.md) 学技链首学节。

> **AI 接管刀：SetPlayerController VM→server 回灌（2026-11-06，第二百零五刀，2.6 最后半边的兑现——199 组局刀备闸（`NotUserControlled`）、六十九刀备 VM 读回面（`Interp::player_control`），三方就位只缺泵接线）**：脚本侧 `SetPlayerController` 此前止步 VM 内——真图 config 期 AI 接管类翻座后，服务器闸无从知晓，被接管座位仍收真人命令。本刀一根线三段：① w3server `Pump` 新供给面 `controller_flips() -> Vec<(座位, MAP_CONTROL 码)>`（合成泵默认空——无脚本世界即无翻转源；ADR-0004 泵模式）；② `Match::tick` 消费入账 `set_player_control`（player_units 块后同拍——本拍之后提交的命令按新控制器闸判：翻 COMPUTER → 整批拒 NotUserControlled，回 USER → 复通）；③ serve `ScriptedPump` 影子差分：逐 VM 16 槽读 `player_control` 与 `control_shadow` 比对，变更经 `player_layout().player(native)` 换网络座位上报——**首报即基准**（缺席按服务器默认 USER 起步，非 USER 首报即已落地的接管——config 期脚本先行翻座接得住、USER 首报零噪声）、布局外槽（DotA 电脑 0/6/13/14）只记影子零上报。验收：w3server 泵回灌测（FakePump 队列 → tick 入账 → 接管整批拒 → 交还复通——199 闸自此有了泵侧触发源）+ serve JASS 级差分测（`SetPlayerController(Player(3), ConvertMapControl(1))` → 座位 2 报 (2,1)、同值抑制、回 USER 报 (2,0)、布局外槽零上报）+ serve_map/tavern e2e 基线复跑（DotA 启动零虚假翻转——首报即基准语义的行为保持实证）。余量：翻转不进录像命令流（69 刀假设档 w3g 0x17 先例，归组局刀 recorder 后续）；玩家主动交还 UI 面未触。证据见 [分层验收](acceptance.md) AI 接管节。

> **装备三围加成（2026-11-06，第二百零四刀，接 189 余量①/201 余量①；202 候选被 serve 换装刀 b992d6a[自居 203] 按提交序插队先落——铁律 9 以提交序为准实落 204，202 空号记档）**：三围装备此前零消费（买圆环不加属性、`GetHeroAgi` 不涨）。探针定案 `AIab` 族（Item Hero Stat Bonus，图内 102 行/物品引用 79 件，全 levels=1、值域 1..200 全正）**槽义**：DataA=敏捷/DataB=智力/DataC=力量（名号×槽位交叉铁证：A016「Agility」填 A、A01Q「Int」填 B、A00I「Strength」填 C；S&Y/Manta 复合件与 DotA 6.83 面板吻合；基座 AIa=敏/AIi=智/AIs=力/AIx=全自洽）。四段落地：① objdata `data_b/data_c` 原值字段（与 data_a 同字面直读纪律——DataB 在减速族是保留系数、在 AIab 是智力整数，双读并存）+ `ItemAttributeBonus` + `item_attribute_bonus`（族门 `code==AIab`）+ `ItemCatalog::apply_attribute_bonuses`（物品 abilList 逐码求和入 `ItemData.attr_*`——显式联查步，serve 在 ability_catalog 定稿后调）；② VM `HeroEntry` 装备层 `str_b/agi_b/int_b`——`sync_item_abilities` 背包扫过里整表重算（先于世界映射门，纯 VM 局分臂见效）+ **差量变化才点火**；③ `GetHeroStr/Agi/Int` 的 includeBonuses **分臂**（true=基值+装备层/false=纯基值——原版语义首次分层兑现，buff 层仍无）；④ 派生走 **97 刀 `on_hero_stats → hero_stats_changed` 链复用**（合成三围传桥，definition 全链重算 + apply_hero_growth 当前值差量平移）——**w3sim 零新机制、零新哈希位**。语义选择与 189 折定义不同路的依据：三围是派生源（六出口）且是 VM 记账户一等公民（读数分臂/成长/复活合成免费正确）。验收：objdata 语料锁两测（基座九行+三向交叉锚+S&Y/Manta+all 行+三族反例 / 79 载体+多码求和+未联查恒 0）+ jassvm 分臂测（拾取敏+25 → true=25/false=0、卸下归零、移速件双向零点火）+ 桥 e2e `bought_attribute_item_raises_world_derived`（真购买链 A04D：护甲 5→12.5、BAT 档 23→16、分臂 35/10、卸下全回退）。余量：技能/光环系三围 buff（`ModHeroAttr` 类）无消费面、脚本直写与装备层的原版优先级记假设档。证据见 [分层验收](acceptance.md) 装备三围加成节。

> **serve 12 槽换装（2026-11-06，第二百零三刀，让号——三围装备窗先领 202 候选，200 刀让号先例同款；接 199 组局刀「serve 侧换装归后续」）**：`scripted_match` 的对局槽布局不再硬编码 5v5——`Match::new_scripted_with_slots`（199 备好）接线，布局由真图 w3i 推导（`w3cli::serve::match_layout`）：人类玩家（kind=HUMAN）按 id 升序枚举成网络座位（0 起连续），阵营 = 含人类的势力按首现序映射 0/1（Match `last_seen` 视野记忆恒两份——三组以上如实拒，多势力记余量）、不在势力者自成尾组；超 12 人（w3net SLOT_COUNT）如实拒。**DotA 6.83d 实测 w3i 恰 10 人**（#1-5 近卫 / #7-11 天灾，两势力掩码 0xfffff07f/0x0f80；电脑 0/6/13/14 脚本自建不在 w3i）——推导与原硬编码 5v5（0..10, p/5）**逐位同形 = 行为保持**（真图语料锁 + serve_map/tavern e2e 基线逐位复跑）；12 人图自此不再被 5v5 挡住。余量：~~世界侧 PlayerLayout/configure_dota_slots 仍 DotA 硬编码（电脑槽脚本侧自理，世界侧换装归后续刀）~~（**✅ 已落，第二百零七刀**：`world_player_layout`/`configure_slots` 由 w3i 推导，见顶部增量块）、多势力二队上限。证据见 [分层验收](acceptance.md) serve 12 槽换装节。

> **装备攻速加成（2026-11-06，第二百零一刀，接 189 余量②；原窗编码完成后停摆，收尾窗核号代落）**：攻速装备此前零消费（买手套不加快出手）。`AIas` 族（IAS 小数百分比，图内 76 行/**物品引用 18 行**，值域 0.1..1.2 全正加成）按 `code` 族门读 DataA1——同一列在 `AIms`（绝对 u/s）/`Aslo`（保留系数）/`AIas`（百分比）三族三义。四段落地：① objdata `AbilityData::item_attack_speed`（族门 + 非有限值滤）；② w3sim 独立位 `Entity.attack_speed_bonus` + `World::set_attack_speed_bonus`（**不折定义**——IAS 是出手时刻缩放，与敏捷攻速/属性成长分属两个因子；地板 −80%/天花板 +400% 原版边界钳、NaN/∞ 归 0）+ combat `swing_divisor()` 统一除数：攻击点/BAT/后摇 ÷ `(1+IAS)×减速保留系数`（107 刀口径乘法复合，原版加法合成 `1+ΣIAS−Σ减速` 记假设档余量）；进世界哈希；③ jassvm 复用 186 整表链（wire +`item_attack_speed`）；④ 桥六族留表只收 1 级 + **线性叠加**（原版 IAS 加法规）。验收：objdata 语料锁两测（五档锚 + 三向族门反例 + 18 件载体）/ w3sim 装备域两测（钳位/幂等/哈希可分——IAS 负值是合法域，与移速钳 0 不同）+ combat attack_speed 域（§4.1 体量门禁拆 `combat/tests/attack_speed.rs`：+100% 前置 4→2、×0.6 复合除数、−80% 地板 BAT×5）/ 桥 `item_attack_speed_reaches_world` + `bought_attack_speed_item_shortens_swing`（真购买链手套 +15% 出手变快、卸下归零）。余量：三围 `AIab`（189 余量①同文）、乘法复合假设档。证据见 [分层验收](acceptance.md) 装备攻速加成节。

> **组局刀：容量 12 化 + 哑座收口 + 控制器闸（2026-11-06，第一百九十九刀，2.6 记档「归组局刀」的兑现）**：四件——① w3net `SLOT_COUNT` 10→12（观察池 12..=15，12 玩家 + 4 观察位 = 16 与 VM 槽空间合满 = war3 最大对局形）；② **哑座收口**：传输容量与对局容量（组装工厂的 `Match::slots`）解耦后，池里有座但局里无槽的座位此前连上却永无 Welcome（`reset_outbox` 对无槽座不发）——sim.rs Join 改为**还池 + 如实拒**（「对局无此槽位」，与满员同径；认回不受影响）；③ w3server `Match::new_scripted_with_slots`（任意 `(座位,阵营)` 布局，`new_scripted` 成为其 5v5 便捷形态）+ `set_player_control/player_control`；④ **所有权闸消费 controller**：非 USER 座位命令整批拒 `Reject::NotUserControlled`（RejectCode tag 12，与 NotInMatch 分码——玩家还在局，只是座位不再受真人指挥），闸放在 last_seq 推进前（接管期流量不让交还后首令误判 StaleSeq）——AI 接管的首个消费面，脚本侧 SetPlayerController 的 VM→server 回灌归 AI 接管刀。验证：w3proto 25 / w3server 64+8 / w3net 25 全绿（新三测：12+4 满员 16 槽 TCP 形、哑座拒、13 人池满拒；默认 5v5 三整局测试与传输容量解耦为 FIVE_VS_FIVE）；clippy 三 crate -D 0；下游 w3replay/w3fuzz 编译绿。

> **intapi 裸组装一致性（2026-11-06，第一百九十六刀）**：185 翻转 CLI serve 的尾巴——平台建房（`w3cli intapi`，heroes=false 缺省）仍注入 `-ap` 代打真人模式。本刀与 CLI serve 同构：`assemble` 助手分流（heroes=false → `scripted_match_raw` 裸组装 / true → 诊断链），预检与 AllocHook 两组装点共用。平台局自此与 CLI 同一真人基线（真人 `-ap` → 酒馆选人全链 173/176/185/191/195 均已备）。

> **相机边界族出桩 + QP1 进场流复活 + repick 全链（2026-11-06，第一百九十五刀）**：repick e2e 考古揪出三连缺口——① `GetCameraBoundMinX/MinY/MaxX/MaxY` 零值桩（第七刀记档）而真 Blizzard.j 的 `InitMapRects` 用它们建 `bj_mapInitialPlayableArea` → 0×0 矩形；② 全图 enter（`TriggerRegisterEnterRectSimple`）注册其上永不触发 → **QP1 进场流全灭**（K1 英雄记录/进场移位/GK1 补货/脚本清场）；③ `GetPlayableMapRect/GetEntireMapRect/GetWorldBounds` 三 native 连桩都没有。修复：相机边界族 + `GetCameraMargin`(640 假设档) 出桩、geometry map-rects 槽、`Interp::set_camera_bounds/set_map_bounds` 注入面、serve 组装喂 w3i 相机边界。**成效**：英雄买后由脚本自动移位进场（-7400 选圈 → 基地）、K1 记录复活 → repick 闸全通。repick e2e：十座位买入（A3=全员选完闸）→ 窗口 [800,2400) tick（H3=main+120s 锁）内 `-repick` → 脚本删旧英雄 + 重造选圈 → 再买 B + A 条目不可复选。185 断言随新语义翻新（QP1 清场后条目消失）。顺带止血：185 误入库的 can_buy_unit probe 日志 3 处。

> **酒馆选人客户端归属面（2026-11-06，第一百九十一刀）**：`EntityState` 只带 team 不带 owner——客户端无从判定「自己的单位」，选人期买酒馆英雄的 buyer 无从选起。新定向消息 `PlayerUnits`（本玩家活体己方单位，HeroPanel 同款变更才发管道：协议 tag 10 → ClientView.units → Pump 钩 → 桥活体扫描去 is_hero 门）。客户端 `shop_buyer`：英雄优先（对线期买装备），无英雄用距店最近的己方单位（185 e2e 同款——DotA 每玩家的酒馆区交互代理恒在 600 码圈）。serve_map_tavern e2e 扩断言：每座位 PlayerUnits ≥3 只 + 全链复绿。

> **装备属性加成 + 移速天花板（2026-11-06，第一百八十九刀，接 186 余量①②）**：装备属性此前零消费（买刀不加攻、买甲不加甲）。真图定案四族（`Units\AbilityData.slk` × `ItemAbilityStrings.txt` 双锁，族门走 `code` 列）：`AIat` 攻击力（DataA1=9/12/15/46…，**58 件**载体）/ `AIde` 护甲（4/5/6/10…，43 件）/ `AIml` 生命上限（50…450，9 件）/ `AImm` 魔法上限（100…400，5 件），**同一 DataA1 列四族四义**，符号不滤（底表有 -1..-128 减益行）。四段落地：① objdata `ItemStatBonus` + `item_stat_bonus`（一位命中其余 0）；② w3sim `EquipStatBonus` 镜像量 + `World::apply_equip_stat`——四族**就地折入定义**（不新开加成位：这四族无乘法通道，定义本就是单点事实源且已入哈希），当前 hp/mana 随上限差量平移、卸下按镜像精确回退；`apply_hero_growth` 换入新定义后**重折镜像**（否则升级抹掉装备）；`MAX_MOVE_SPEED=522` u/s 天花板在加法通道后、减速乘法前；③ jassvm 复用 186 的 `sync_item_abilities` 整表链（wire 加四字段）；④ 桥留表只收 1 级 + 钩子求和写世界。验收：objdata 真图语料锁（四族 8 档真值 + 跨族反例 + 58/43/9/5 载体计数 + 四件单件锚）/ w3sim 装备域三测（折入-回退-幂等、哈希可分、522 天花板）/ 桥四族同戴/ `bought_damage_item_raises_world_damage`（真购买链 +9 攻，`RemoveItem` 还原）。余量：三围 `AIab`（103 件，槽位语义按别名逐行改写，需重跑派生链）、攻速装备 `AIas`（18 件，需同时缩放冷却与 `AttackProfile`）。证据见 [分层验收](acceptance.md) 装备属性加成节。
>
> **装备移速加成（2026-11-06，第一百八十六刀，接 168 记档余量的口径纠错）**：**「正向移速无消费面」的前提是错的**——CL2 的 `I2` 解码 `'A06G'`，图内名为 `Creep next waypoint`、基座码 `AIde`（护甲加成族）、图内 SLK 行无任何 Data 列，等级只作 `O2[1..5]` 路点数组下标（5/1 = 天灾/近卫各取本队纵深集结点），全链无调速语义。真实缺口在**装备**：`AIms`（Item Move Speed Bonus）图内 11 行真值（DataA1=40/50/55/60/90/91/100/522）、被 9 件物品引用（速度之靴 I02T/I05Y/I05Z 共用 `A05U`+50），而引擎此前对物品属性零消费——买鞋与不买鞋同速。四段落地：① objdata `AbilityData.code`/`data_a` 字面列直读 + `item_speed_bonus`（AIms 族门；DataA1 在减速族是保留系数、在 AIms 族是绝对加成，同列不同域必须分字段）；② w3sim `Entity.speed_bonus`（每 tick 长度）+ `World::set_speed_bonus`，移动拍 `(基础 + 加成) × 减速保留系数`（加法通道 × 乘法通道），进世界哈希；③ jassvm 拾取/丢弃/购买/销毁在身物品 → `sync_item_abilities`（整表替换）→ 新 `SimBackend::unit_item_abilities`；④ 桥按 AIms 表求和 × TICK 写世界。验收：objdata 真图语料锁（能力 5 档真值 + A06G `code≠alias` + 9 件物品载体）/ w3sim 装备域两测（加法、与减速复合、哈希可分）/ jassvm 拾取-丢弃同步 / 桥 `bought_boots_raise_world_move_speed`（真购买链 2.5/tick，`RemoveItem` 归零）。余量：原版 522 u/s 上限未实现、物品其它属性（伤害/护甲/三围）仍无消费面。证据见 [分层验收](acceptance.md) 装备移速加成节。

> **酒馆选人链收官（2026-11-06，第一百八十五刀）**：acceptance 真人链第 2 条「选人输入」全链落地——e2e 驱动抓出并补齐三缺口：**静态 Sellunits 货架接引擎**（`UnitCatalog.sales`（157）→ `UnitInitialState.stock_units` 出生素 (1,1)——酒馆 n005 族 CreateUnit 即有货，AddUnitToStock 同一记账）、**authorize 预检单位货架分流**（此前 BuyItem 恒走物品名册、真网络选人令全卡 BuyRejected——175 的 buy 泵分流只在执行侧）、**ShopCatalog units 面**（158「单位表不入」翻新，酒馆英雄货架客户端可见）。e2e `real_clients_tavern_hero_selection`：10 真客户端 -ap（聊天）→ ShopCatalog 发现酒馆 → 就近 buyer BuyItem → **十英雄归座**（金实扣/售罄复选拒/硬拒 0）。**CLI serve 默认转裸组装**（不注入 -ap）——生产链完整真人基线；`--assisted` 维持诊断链。顺带 backend.rs 超限拆 `backend/spawn.rs`。

> **authority-boundaries 增量（2026-11-05，全局收敛）**：优先关闭生命/伤害双表、玩家施法/购买授权与隐藏响应/商店/本地计分板广播；实现与限制见 [ADR-0012](adr/0012-authority-boundaries.md)。`watch --map` 已同图校验并载入真地形；分层验收入口见 [acceptance.md](acceptance.md)。下文既有「M5 DoD 收口」是历史辅助选人/AI 证据，不代表十人真人可玩或原版 parity；本轮真实地图整局复验已出现未终局失败；并查实旧辅助选人认领了 e00R/e011/ugho 普通单位。现已关闭默认归属补丁/AI、延后随机输入至选人门开启，并拒绝非英雄补位；地图槽 1..5/7..11 与世界槽 0..4/5..9 不一致仍阻断整局，须统一映射并重建基线后再计入当前验收。下一顺序：无补丁/无 AI 的真实操作链 → 原版机制轨迹与真人团战性能 → 按测量扩展平台/优化。

> **slot-layout 增量（2026-11-05，接 715a6b3）**：地图原生槽与网络十座位现由 PlayerLayout 统一映射，出生/改主、电脑阵营、经济与私有 UI 各走正确编号；serve 与 dota_map 共用选人辅助，已移除两处前五枚举和 assign_hero 归属覆盖，实际十个目录英雄及 TCP 推进通过。整局复验首项仍在 tick 70566 未终局，后续必须继续定位终局内核；不能据此宣布真人可玩或原版 parity。见 [ADR-0013](adr/0013-player-layout.md) 与 [分层验收](acceptance.md)。

> **invulnerability 增量（2026-11-05，734c009，接 15a4739）**：出生 Avul、能力增删、显式无敌与复活同步到权威世界；索敌、攻击命中、脚本伤害及施法目标统一检查。真实 e025 不再掉血，首英雄推进约 8687 后阵亡，保留原 >1000 断言；dota_map 常规 13 PASS / 2 ignored。两项整局分别在 tick 57376/55781 八分钟未终局，0 PASS / 2 FAIL；完整 workspace 门禁受并发在途阻断。后续 15000 tick 只读探针确认复活新 id 仍受驱动，尚未确认终局根因；不代表真人可玩或原版 parity。证据与限制见 [分层验收](acceptance.md)。

> **tower-stall-probe 定性（2026-11-05，接 endgame-probe）**：未终局根因收口——**塔链/战斗机制无缺口**（塔链解锁=纯脚本 BK1/AS2 且世界 invul 位一致；塔零回血：'Abun' 底表定案是 Cargo Hold 标记位非回血能力、6.83d 无背门回血路径；兵会打塔、20 甲城甲吞后 3–7/击量级正确）；**根因 = 辅助 AI 对称僵持**（英雄全时段零拆塔：全塔敌英雄在场峰值 0、建筑受击 150/150 hero=false）**+ 兵线中道均衡**（mid/bot 敌兵从不抵塔；top 单向漂移、u00M/178 于 15000 tick 收口 580/1300 仍在活跃掉血无停滞）。终局路径=真人推进链（与 acceptance 既定顺序一致，不改陪打 AI 制造终局）。同批 HEAD 止血三件：166 刀 art.rs lib 破窗（IconProbe 门后类型引用）+ stable 1.99 新 lint 13 处。证据见 [分层验收](acceptance.md) tower-stall-probe 节。

> **未终局双窗闭环（2026-11-05，endgame-analysis + creep-chain-probe）**：兵线「中道均衡」机理定案——6.83d 兵线两段式令，段二 `TriggerRegisterUnitInRange`（会合标记 300 码入圈 → 下令深入 U0/II）在引擎是**零值桩吞注册**，兵永不过会合点 → 三会合点定点堆积（静态前线，58 分钟长跑全图兵线 98% 满血零交战、活体线性 +0.85/s）→ T2+ 永不受击；**T1 死亡→AS2 解锁链已实弹验证**（u00M/178 亡于 27.4 分钟、20 tick 后 T2 解锁）。两项整局 FAIL 因果链闭环：陪打 AI 不拆塔 + 兵线段二令饥饿。修复另立刀：实现 TriggerRegisterUnitInRange（spatial 入圈边沿，另有 44604 处同名依赖）；**实现规格已考古定案（2026-11-05 晚）**——双 native 缺口（in-range + GetUnitAcquireRange 塔注册门恒假）、六注册点全景（兵线段二×2/塔 CU2/法术 AoE 哑兵×3）、边沿语义与验收设计，见 [分层验收](acceptance.md) unit-in-range 节；~~CreepMeetAdjust 正向移速能力无消费面记其余量~~（**证伪**，第一百八十六刀：`A06G` 是路点选择器，无调速语义；真缺口是装备 `AIms` 族，已落地）。真人推进链不受影响。证据见 [分层验收](acceptance.md) endgame-analysis / creep-chain-probe 两节。

> **验收记录器 v1（2026-11-05，真人链第 4 条基建）**：`serve --ledger <dir>` 全程写 `ledger.tsv`——w3net 新域 `server/ledger.rs`，采点全在 sim_loop 既有汇流处旁听（J/Jf/L 进出场与被拒加入、C 逐令提交、R 受理拒绝、A 生效期拒绝、K 未来 ack 门、F 周期帧账 sent/lagged/keyframe、O 终局 winner+hash）；tick 主键 + 墙钟辅列（报告面不进模拟，§5.5）；IO 失败降级空台账不影响对局。`Server::with_ledger_dir`（replay_dir 同构）+ 真 TCP 整局测试锁事件族齐全。167 刀（HUD 发令链）已落，真人操作链首刀贯通；本刀把第 4 条「记录每项操作、拒绝和网络流」的取证件备好。

> **UnitInRange 入圈边沿落地（2026-11-05，第一百六十八刀，双窗因果链修复刀）**：`TriggerRegisterUnitInRange` 从零值桩转真实现——新域 `interp/inrange.rs`（注册序注册表 + 三入口：脚本迁移双方向/创建落点/同步尾拍成对快照，`syncing` 门防同边沿双发；平方距离闭边界 >r→<=r；Firing{unit=入圈单位} 与 filter 门 EnumCtx+Firing 双栈——NUO/CL2/VS4 真图消费实证），接线 units.rs×4 臂/hero.rs revive/spatial.rs 尾拍。**双 native 缺口同刀出桩**：Get/SetUnitAcquireRange（states 内部码 4 借道 unit_state 通道 + 世界 `Def.aggro` 读写臂——CU2 塔系统注册门 `!=0` 的读面就位，规格考古全兑现）。真图 e2e 有界版（dota_map/inrange.rs）：18 近战兵在场、段二深入令 goal=(-5468,-5891) 逃逸三会合点集，双跑逐位复现——**兵线段二断点就此接通**（静态前线根因拆除）；长程塔链/winner 复验归 inrange-longrun ⏸ 探针。顺件：interp.rs 803>800——观测/报告面按职责拆 `interp/report.rs`（根回 748 行，豁免表保持清零）。**运营事故记档**：testdata 一度被探针 worktree 清理误删（rmdir 穿 junction），已全量还原（1.27 装 4 MPQ + epicwar 官方 6.83d 重下）并 144 项语料测试复验绿。证据见 [分层验收](acceptance.md) unit-in-range 节。**消费面（171 刀）**：`w3cli ledger <file>` 汇总分析（进出场时间线/逐玩家操作与命令形分布/拒因聚合/帧账丢帧率/终局行；未识别事件族计数不炸）+ 真图脚本泵路径冒烟（serve_map_ledger_records_scripted_flow）。

> **终局内核自足定案（2026-11-05 晚，inrange-longrun 复验——168 刀修复终验）**：无英雄/无 AI 纯兵线局（creep-chain-probe 翻版，冻结 worktree 钉 8e2e4b6；主树被 170 在途打断编译）release 双跑**逐位一致**——**winner=1（天灾）@tick 17588（14.7 分钟游戏时；修复前 58 分钟无 winner、仅一 T1 亡）**。三段证据：① 段二令首现 @4800（首波兵即被 NUO 改令深入，goal 逃逸三会合点集，累计 323 个深入令）；② 塔链 16 建筑级联（下路 T1@7499 → T2@9966 → … → **T4 双亡 16026/16455 → 古树 invul 解除 @16501 → winner@17588**）；③ 终态残塔解锁位与脚本 AS2 链一致。**两项整局 FAIL 因果链引擎侧全闭环**：兵线段二令饥饿（168 修复 + 本验终答）+ 陪打 AI 对称僵持（tower-stall 定性维持）——**终局剩余缺口只有真人推进链**（聊天/选人输入 → 10 真人无 AI 整局验收）。余量移交：CL2 分档集结点活跃于深入令（正向调速消费归 168 记档余量）；无英雄局天灾单边推平的会师动力学保真记观察不立刀。证据见 [分层验收](acceptance.md) inrange-longrun 节。

> **语料门·DCL explode 收口（2026-11-05，第一百六十五刀）**：84 张 RoC 图 wts 的 PKWARE DCL（mask 0x08）解压落地——`w3mpq/src/explode.rs` 按 StormLib `pklib/explode.c` 逐位等价移植，三条真语料格式定案（词典预填零 / EOF 与期望尺寸双出口 / 距离码长表 4×16 布局抄写陷阱），`map_load_corpus` 自此 **129/129 整图零失败、129 个显示名全部真解析**（原 45 零失败、84 地图名停 `TRIGSTR_xxx`）；ADR-0001 回滚条件解除，纯 Rust 决策维持。

> **增量快照（2026-11-05 午，114–130 刀波次）**：本段以下仍为 11-04 晚
> 基线，本波增量——**运营面**：121 serve 快进旗 + `--heroes` 缺省化
> （156s 无头整局 + 539 检查点重放对拍）、125 观战延迟**运行时调节**
> （`Control` 句柄三语义窗口）、128 **w3g 原版录像入对拍**（`diff_w3g`
> 全局动作流逐条对拍，4.4 余量清）；**语义面**：123 拆模块（体量门禁
> 收口）、124 **targets 分类位入世界**（`UnitClass` 进 Def + 施法闸 OR
> 语义）、127 **B 码 buff 脚本可见 + 驱散**（显影尘轮询链语义面闭合，
> **ADR-0011** 立项）；129 AoE buff 施加 + Bdet 揭示、130 R3.2 单位进
> 3D 战场均已落；131 实体 rawcode 下行（R3 收口）已落；132 非英雄回复
> 真值、134 R4.6 水色、135 3.14 法力下行 + HUD 法力条、136 暴击数据面
> （e1b6470 双占勘误档）、**137 尘链全链 e2e**（ADR-0011 验收件：
> `UnitUseItem('dust')` 真入口 → AoE → 轮询 → 驱散/过期，`dust.rs`）。
> **复报（149）**：调用加权 **99.9%** 持平（桩 352/641k，HEAD=96c0624
> 隔离 worktree 口径）——语义桩墙保持为零，榜首皆 ≤36 记账级
> （GetObjectName×36/SetUnitPathing×29/ConvertPlayerScore×25）；桩面
> 不再产生选刀信号，后续依据转语义余量。
> **在途**：昼夜时钟 v1（原 134 候选，提交前核号顺延）。⚠ **语料现况**：
> `testdata/replays` 本机缺席（两局真 1.26 在他机）——真语料测试走在场
> 即验跳过分支，语料回本机后 4.3 批量回归/128 自差分即自动生效。

- **里程碑**：M0–M4 收官；**M5 DoD 全数收口**——四件套同局（93 刀：
  10+2 陪打 6.83d 整局 GameOver over TCP + 延迟 + 泄漏 + 同局 .w3r）+
  **真图局精确重放对拍**（99 刀：`Setup::ScriptedDota` + 脚本重放驱动器，
  e2e 519 检查点全过、终局哈希/winner/tick 三对拍一致）。覆盖率
  **99.95%**（92 刀复报，桩首已是 ≤36 调用的界面边角）。
- **M6 各线**：4.1 断线重连 v1（52）+ 客户端半边（98：退避重连/断线命令
  补发/LinkStatus）+ 观战延迟重连核验（111[a8c6375]，补偿证伪）；
  4.2 观战延迟流 v1（50）；4.3 **语料已到本机**（testdata/replays 两局
  真 1.26）+ 动作表真语料定案（104：0x6B = gamecache 同步记录）+
  **驱动器 v1（110）** + w3g TimeSlot 端钳（107[2e5dc98]）；4.4 desync
  v1（55）；§6.7 命令校验模糊测试（113[6ba81fe]）。
- **玩法语义线清账（本日 96–112 八刀 + 前序）**：施法管线全链贯通——
  order 串路由（78）+ `Order::Cast` 变体（62）+ **targets 队伍面闸**
  （112）+ **施法前摇真值**（106：acas/Cast1..4，图内 83 技带前摇）+
  buff 效果族（眩晕 74 / **减速双面** 102+109：DataA/DataB 保留系数进
  移动与攻击时序 / **临时隐身** 111：order=windwalk 即时隐/无源不复隐）+
  **升级成长跟随**（97：派生同步链两侧 + revive 保成长）+ **回蓝/攻速**
  （96：misc 三键）+ **商店库存补货**（105：istr 闭环）。~~旧「调用端
  缺口」段作废~~——玩家 Cast 路径与脚本施法路由均已通，真图 e2e 13/13。
- **客户端/美术/基建并行**：③ 客户端壳线——自动重连（98）/ HUD 命令栏
  （100）/ 小地图（101）；⑧ 美术线——R4.2 装饰物风摆 / R4.3 地形过渡 /
  R4.4 阴影贴花 / R4.5 距离雾 / R5 粒子飘带（103[C 窗]）/ **R5.2 特效接
  摆放 / R5.3 岸浪 / R5.4 水色（四色 × 贴图 × 地图染色）/ R5.5 贴图 mip 链
  （全图噪点降 73%；顺带证伪悬崖刀——`w3e.layer_height` 与高度场脱钩，
  见 ART3D 结论 5）/ **R5.6 贴图动画 TXAN（UV 平移/旋转/缩放；KTAR 真身是
  四元数，文档写单角度是错的；DotA 图内 21 层在动，全来自瀑布模型）**；
  ⑥——w3net server 四拆（108[D 窗]）。
- **语义线剩余候选（按数据地基分级）**：真视道具（哨岗/尘/宝石——
  **✅ 考古定案**（2026-11-04，第一百一十八刀，全探针）：**Atrv 在
  基表 AbilityData 804 行 / 图内隐藏表 4374 行 / w3a / 脚本四处
  零存在——社区臆传码，白名单永不立**（115 刀「无 Atrv 挂载」实锤）。
  真身三链：① **哨卫 `oeye`**：图内 UnitAbilities.slk abilList 直挂
  **Adt1**（Detect 被动：levels=1、**Rng1 基表 1100 / 图内 850**——
  哨卫口径（120 刀语料锁，Dota 2 同值互证；同族 Atru/Adtg/ANtr=900
  系原版其他 detect 变体；118 初版误记基表 1100 为唯一值，120 勘误）；
  targs `vuln,invu` 是不筛无敌位——**揭示隐形是 Detect/Adet 码族的
  引擎内建语义，不在 targs 位**（118 初版「对隐形生效」措辞误，勘误）；
  117 刀 uabi 出生入册后 oeye 的
  Adt1 已即真，sim 侧只差揭示谓词与 111 刀隐身位对接）；守卫物品技
  A2WH/A2WI（图内表 Y4179/80，code=ANcl）引擎 summon oeye（哨卫
  240s，脚本仅管寿命/信使拒放），「走脚本非 UnitID 链」旧断言修正：
  召唤是引擎的，真视是数据的；② **尘 `dust`**：图内 ItemData
  abilList=AItb，图内表把 AItb 调成 Area1=1050/Dur1=12/BuffID1=
  **Bdet**（基表 1000/20 同源微调），脚本层再包一层（MOO 枚举
  1075=1050+25 敌英雄 → Bdet+A2SJ[Aasl 壳挂 B0GR] → 0.02s 轮询
  Bdet 过期摘除；自定义物品 I0GH 同挂 AItb）；③ **宝石**：图内
  ItemData 无 gemt 行且无任何物品挂 Adt1 → **不走物品被动，纯脚本
  维护**（FF4 家族：群扫 → e00E dummy + UnitAddAbility(A2WJ=
  Aspb 壳) + IssueImmediateOrderById(852625) → AoE 群上 Bdet）；
  **Bdet = 引擎「已显形」buff 标记**（脚本 GetUnitAbilityLevel/
  RemoveAbility 双向管理——74 刀 buff 域 wire 面可直挂）。
  **方法论记档**：图内隐藏全套 SLK 可按名直读（`Units\{Ability,
  Unit,Item}Data.slk`+`UnitAbilities`，mpq extract 名字探测命中——
  上轮「裁剪表疑丢列」系搜错码，列未丢）；图内表布局三坑：行首格
  `C;Y<n>;K` 省略 X=1（基表是 `C;X1;Y<n>;K`）、X1 列名是 alias 非
  code、**boustrophedon 行**（部分行 X75→X1 倒序写格，Adt1 行即此——
  w3formats 解析本就兼容，120 刀 850 语料锁实证）；脚本 rawcode 全存
  十进制整数（如 oeye=1868921189）搜码先换算；
  探针产物留存 `C:\Users\ADMINI~1\AppData\Local\Temp\w3probe\`）；PRD/暴击管线——**数据半边 ✅ 已落**（2026-11-05 第一百三十六刀：暴击族指纹门 is_crit_family + crit(lv) 访问器 + A0BF 语料锁[DataA 0.2..0.35 概率 × DataB 2..8 乘数，图内 SLK 影子行——w3a 仅标准段的探针定案；指纹全表唯一命中]；sim 掷骰/装配半边 ✅ **已落**（2026-11-05 第一百四十刀：Def.crit + Entity.crit_streak（不入哈希，RNG 流纪律）+ combat 出手现场 PRD 掷骰（社区 C 表，最近 5% 向上取档假设档）× 乘数在减免前 + 桥 abilList 查表装配（true_sight 同款）；w3sim 96/bridge 37+12 绿）；「被动技能面入世界」经由 Def.crit 首例落地——更多被动族沿同构扩展，**闪避已探针证伪**（宽指纹 262 命中不可分，2026-11-05）；**学习型被动 ✅ 已落**（第一百四十二刀：UnitAddAbility/SetUnitAbilityLevel/IncDec/RemoveAbility 四 native 经 trait 两钩同步世界 Def.crit——逐级取值、后学覆盖、遗忘回出生源；e2e 四态锁定））；暴风雪族减速（槽位语义需社区源交叉）；
  targets 分类位（air/ground/hero/organic…）——**✅ 地基已落**（2026-11-05，
  第一百二十四刀：`UnitClass` 进 `w3sim::Def` + 施法闸 OR 语义消费
  air/ground/hero/nonhero/structure/ancient/mechanical/ward；organic/词表
  其余位无世界数据记余量）；数字 ById 路由 / fade 真值 / 取整方向
  （真机探针项不变）；英雄真名 upro **数据驱动否决**（2026-11-05
  探针：`GetHeroProperName` 真图 0 调用——留空串桩即可，换真值刀
  不值当；若后续语料出现调用密度再启）。
- **推进方法**（延续）：数据驱动选刀——真图调用密度优先、语义 > 数字；
  假设档记源码待探针定案；一刀一提交；多窗口按 [PARALLEL.md](PARALLEL.md)
  轨道认领，⑦ 跨层宽刀独占。**多窗竞速白热化**：105/108/111 双号、
  113 双号在案（提交前核号纪律持续）。

### 第十九刀（已提交）：模式选择 → 周期出兵

正中 M4 验收的「出兵」半边，全链路五件：

| 件 | 位置 | 说明 |
|---|---|---|
| ExecuteFunc 真实现 | `interp/triggers.rs` | 真图 ×488 调用点；DotA 模式分派核心（`-ap` → PMI → ExecuteFunc → WS2） |
| 字符串三件套 | `natives.rs` | StringLength/SubString/StringCase——`"-ap"` 归一化解析最小需求 |
| CreateUnitAtLoc 双侧 | `interp/units.rs` + `interp/sim.rs` | 真图出兵全走 Blizzard.j 的 CreateNUnitsAtLoc 包装循环，不并它出兵全空转 |
| `ScriptedGame::chat()` | `w3bridge/src/lib.rs` | 宿主注入聊天指令；逐槽点火对 GetPlayerSlotState 桩免疫（WO 兜底 Player(1)） |
| 测试 | `w3bridge/tests/pump.rs`、`w3cli/tests/dota_map.rs` | 合成 chat→落世界 + 真图 e2e：`-ap` → 选择圈 → 150s 倒计时 → 30s 周期两波 |

验证状态（2026-11-03）：
- ✅ jassvm（74 lib + 15 corpus）+ bridge 全绿；`dota_map` 其余 11 测试全绿
  （含整图装载、脚本全链路、桥接泵 1200 tick）。
- ✅ **真图 e2e `dota_mode_selection_creep_waves` 已修复**（2026-11-03，
  同日闭环）：根因 = `GetRandomInt` 零值桩恒返 0 × 真图 `R1O`
  （war3map.j:23598，「掷骰直到与上次不同」）死循环——燃料探针定位
  （差分 749 万次调用）。修复 = RNG 域落地（见 2.2），e2e 从无限挂死
  变 **2.26s 通过**（第二波 331→391 单位）。
- 提交时须同步 ARCHITECTURE.md（其「下一刀候选」里 ExecuteFunc 尚挂着）。
- **诊断副产物**（燃料探针法，2026-11-03）：①健康段（config+main+3502 泵至
  175s）实测耗 1.35M 燃料 → 4B 预算 ≈ 139 小时游戏时长，燃料不是整局约束；
  双跑余量逐位相同（确定性自证）。②第二波时段首次出现的 native 剖面 =
  RNG 之后的下一排桩墙，实证第二批排刀序：`IssuePointOrderLoc×24`（2.3 命令
  族）、`GetTriggerExecCount`（2.1 计数对）、`UnitAdd/RemoveAbility`（M5
  技能面）、`InitGameCache/StoreInteger`（gamecache 域候选）、quest/
  leaderboard/sound UI 族（桩无害）。

### 第二十一刀（已提交）：过滤上下文 + 单位分类域

覆盖率基线里语义权重最高的桩面（GetFilterUnit×8902，语义 > 数字，先于
multiboard 记账刀），三件：

| 件 | 位置 | 说明 |
|---|---|---|
| 枚举过滤上下文 | `interp/sched.rs`（EnumCtx 栈）+ `interp/groups.rs`/`forces.rs` | GroupEnumUnits* 过滤回调里 GetFilterUnit 拿真候选；GetEnumUnit 同槽、GetEnumPlayer/GetFilterPlayer 同构。假设档：引擎过滤/枚举两槽是否分立待探针地图定案 |
| UNIT_TYPE 常量族 + IsUnitType | `interp/classify.rs` | ConvertUnitType 落地 → common.j 27 个 UNIT_TYPE_* 常量零值桩变真柄；谓词按 IsHero/Dead/Structure/Flying/Ground/分类位判定（分类位 = 1<<码，w3objdata/w3jassvm 双侧同值，桥原样拷贝——构建图隔离不许依赖） |
| 分类数据源 | `w3objdata/units.rs` | 生效层 SLK 实证（2026-11-03）：isbldg=建筑、type 逗号表=分类位（Ward/standon 等无 UNIT_TYPE 常量的 token 忽略）、movetp=地面/飞行（hover/float 计飞行，假设档）、**sort2∈{uher,vher}=英雄**（88 个全中；defType=="hero" 漏 3 战役位故弃用） |

验证（2026-11-03）：全仓 fmt/clippy/test 绿；覆盖率 6.83d `-ap` 首波 165s
**52.6%→52.8%**（桩 142→139、真名 119→122）；e2e 单位数 391→389——引擎侧
建筑被真过滤器正确排除，波次断言不等式护栏仍绿。
**副产物**：DotA 图无 w3u（1298 有效块 vs 14 具名；w3a/w3b/w3d 在），自定义
rawcode（e00E ×169 等）~~走默认对象全 false~~（**七十刀已接真值**：图内
Units\*.slk 整表影子覆盖 `GameData::overlay_map`），恰好满足兵线过滤惯用法
「非英雄且非建筑」；~~**1284 个隐藏块** = 未来资产刀候选~~（**七十刀定案**：
无名加密块非未引用（孤儿实测 0），引用驱动名录重建（脚本字面量+w3b/w3d
字段+wts 反查）恢复 9 块即图内 SLK 三族——自定义 rawcode 真值源；英雄
分类位余量仍在：图内表无 sort2，is_hero 诚实降级全 false，真判据待定）。

### 第二十二刀（已提交）：multiboard 记账域——UI 记分板桩墙出册

桩册最大面整面落地（9928b62）：27 native 按 1.26 生效版
（patch_common.j:2119-2160）逐字实现，纯 VM 记账零模拟耦合。

| 件 | 位置 | 说明 |
|---|---|---|
| 域文件 | `interp/multiboard.rs` + tests | 板/格两级句柄表：GetItem 0 基、同格 memo 同柄、Release 重取产新柄；bulk 写已物化格；裁界保界内；Clear 保计数拆格 |
| 语料出入 | 签名面 | 两处与社区资料常错点钉死：**item 无 Create 系列**（MultiboardGetItem 按位取，DotA 包装层 `r-1/c-1` 实证）、**ItemValue 是 string 非 integer**；Blizzard.j 包装 CreateMultiboardBJ **(cols, rows) 列在前**且建即 Display(true) |
| 记账契约 | tests 直断 | item 内容无读回 native——格内容/旗标记账态直读内部表断言（3.9 客户端壳接显示时的契约锁） |

验证（2026-11-03）：**调用加权覆盖率 52.8%→93.5%**（桩调用 22.9 万→3.1 万、
真名 122→133、桩名 139→126）；全 crate 98 lib + 18 corpus + dota_map e2e
12/12 绿。新桩首：**GetLocalPlayer ×16224**（灰区待 ADR 定界）、
**UnitInventorySize ×4840**（3.4 物品域实证）、GetPlayerId ×4641（2.6）、
LeaderboardDisplay ×1670（姊妹记账刀候选）。

### 第二十五刀（已提交）：leaderboard 记账域——UI 记账族收尾

multiboard 姊妹刀：27 native 按 1.26 生效版（patch_common.j:2075-2112）
逐字实现。与 multiboard 的关键差异——**真读回族**（GetItemCount/
GetPlayerIndex/HasPlayerItem/GetLabelText/IsDisplayed/PlayerGetLeaderboard），
语义须真实记账。

| 件 | 位置 | 说明 |
|---|---|---|
| 域文件 | `interp/leaderboard.rs` + tests | 条目 (label,value,player) 列表模型：下标删后移位、玩家键取首条（裸 AddItem 允许同玩家多条，去重是 BJ 包装层职责——LeaderboardAddItemBJ player 在前、先删旧再入榜）；排序三键稳定（值/玩家句柄=槽位序/标签字典序）；PlayerSet/GetLeaderboard 绑定读回，Destroy 连坐解绑 |
| 语料锚点 | corpus 探针 | 裸 CreateLeaderboard **不显示**（CreateLeaderboardBJ 显式 Display(true) 实证，与 multiboard 同规）；GetPlayerIndex 0 基、无条目 **-1**（假设档）；hashtable 域 Save/LoadLeaderboardHandle 已泛型覆盖无需动 |
| 测试 | 4 lib + 1 corpus | 生命周期/玩家键/排序与下标/绑定四路 + 真 common.j 签名探针；102 lib + 19 corpus 全绿、clippy 净 |

验证（2026-11-03）：桩册静态面 Leaderboard 族 ×1670 整面出册——按
93.5% 基线（桩调用 3.1 万）估算 **≈+0.6pp → ~94%**；复报数字待 ③ 观战槽
落库后顺带跑（本刀在途时 w3server 编译被其在途改动阻断，w3cli coverage
暂不可跑——多窗口在途常态，非本刀缺陷）。

**复报（2026-11-03，随 ④ Profile 刀顺带）**：调用加权覆盖率 **97.2%**
（桩调用 1.66 万、真名 148、桩名 114，4000 tick 同口径）——超出估算，
multiboard+leaderboard 双刀叠加效果。桩榜首换血：**UnitItemInSlot ×6000 /
UnitInventorySize ×5852**（3.4 物品/背包线的实证信号）、GetPlayerId ×2818
（2.6）、SetWaterBaseColor ×201（2.5 写侧地形）、SetStartLocPrio ×90（2.6）。

**④ Profile 段接线（2026-11-03，第三十三刀）**：元数据 `slk="Profile"` 的
字段真身在 **`Units\*UnitFunc.txt`**（按种族六文件，INI 段）——非社区讹传
的 Profile.txt（归档内不存在，实证）；段内键 = 元数据 `field` 列原文（无
1/2 后缀，index 列不参与拼键）。ua1z → `Missilespeed` 已流到
`UnitData.projectile_speed: Option<f32>`（None=段内无键=真近战；近战模板值
由 is_ranged 门控）；**桥侧 1000 u/s 常量换真值留给 ② 2.3**（bridge 在其
占用面）。地图侧无 Func.txt（6.83d 实测零命中），覆盖全走 w3u 改表（目录
环已通用处理）。语料锁：hrif 1900 / Hamg 900 / hfoo 无键。余量 top 3：
**Misc.txt XP 门槛表**（2.4a 的 XP_THRESHOLD 已为换表设计；地图级
war3mapMisc.txt 覆盖层待认）、**attack-2 档**（✅ 已落 2026-11-04 第四十刀：
`attack2: Attack2Profile` + `attacks_enabled` 位掩码（uaen→weapsOn，
836 单位分布锁 {0:249/1:530/2:1 echm/3:56}）——ua2z 与 ua1z 同键别名实证，
弹道速度是单位级单值；桥腿归下一个占桥者）、**Misc
护甲公式参数**（校准 3.6a 源码常量）。**ucol 碰撞尺寸同刀落地**
（`collision_size` 原始值，hfoo 31/hwtw 72——量化归 sim 3.7）。

---

## 第一批：M4 收官（小刀，随提交带走）

| # | 事项 | 状态 |
|---|---|---|
| 1.0 | **修复真图 e2e 第二波挂起**——✅ 已修复（2026-11-03）：RNG 域落地（2.2 前移）后 e2e 2.26s 通过（原无限挂死）。根因与诊断过程见上「第十九刀·验证状态」 | ✅ 完成 |
| 1.1 | 提交第十九刀 + RNG 域 + ARCHITECTURE.md 同步（M4 段落 + 候选清单 + §5.5 随机行更新为「splitmix64 已落地，原版算法 parity 待 ADR」）  | ✅ 完成（2026-11-03：RNG 域先行单提、第十九刀随后） |
| 1.2 | **native 覆盖率报告**：`w3cli coverage <map>` 子命令——✅ 已落地（2026-11-03）：NativeTable 增桩册（分配桩/零值桩两臂记账，域实现走 touch 不入册）+ `Interp::stub_natives()/native_call_total()`；CLI 按 e2e 同构链跑 config+main（`--chat`/`--ticks`/`--top`）。**6.83d 基线**（-ap+首波 165s）：调用加权 **52.6%**、260 名中桩 142。测试：桩分类 lib 锁 + 真图剖面集成锁（全仓绿） | ✅ 完成 |
| 1.3 | sched.rs 瘦身（615 行软超 500）：EnumCtx/Firing 拆至 `sched/firing.rs`，纯重构零语义；`sched.rs` 降至 485 行 | ✅ 完成（2026-11-03） |
| 1.4 | f32 时钟累加漂移（第十刀遗留）：已改整数微秒记账（保留宿主 `advance_clock(real秒)` 接口；就近舍入到 1µs）。当前时间/到期时间/周期重布防/暂停恢复/延迟伤害同精度；非法宿主步长报错且不改状态。出兵严格第 20/40 泵，0.1s 周期两小时 20Hz 回归无漏发/迟发；决策见 ADR-0005 | ✅ 完成（2026-11-03） |

## 第二批：jassvm 剩余高密度域（数据驱动，M4→M5 过渡）

| 刀 | 真图调用密度 | 备注 | 状态 |
|---|---|---|---|
| 2.1 触发器计数对 | EvalCount×288 + ExecCount | ✅ **核实已落地**（2026-11-03）：随第四刀实现——`bump_eval/bump_exec` 先加再跑、ResetTrigger 清零、禁用不计数，lib 测试在册；真图 e2e 第二波实证调用且拿到真值。无需新代码 | ✅ 完成（随第四刀） |
| 2.2 确定性 RNG 族 | RandomInt×108 + RandomReal×68 | ✅ **已落地**（2026-11-03，作为 1.0 修复前移实现）：`interp/rng.rs` splitmix64（纯 u64 位运算，§5.5 合规；换算法只动 `next_u64`）。GetRandomInt 闭区间/GetRandomReal/SetRandomSeed 三 native + R1O 惯用法回归锁 + corpus 真签名探针（79 lib + 16 corpus 全绿）。原版算法已逆向定案：**ADR-0007**（2026-11-03：game.dll v1.26 逐位规格 + 常数表 + 真机金标准；MT19937 传闻证伪；独立复现对拍通过） | ✅ 完成（ADR-0007 已定案） |
| 2.2b 原版 PRNG parity port | ADR-0007 附录 A/B 即实现规格（256B 常数表 + 四字节计数器 + 乘法移位取高字） | ✅ **已落地**（2026-11-03）：`interp/rng.rs` splitmix64 → 原版逐位复刻（lo>hi 不交换语义修正）；**真机金标准回归锁**（seed 12345→189832/638801/925099）+ 既有性质断言全绿 + clippy 净；ARCHITECTURE §4/§5.4/§5.5/§9 四处顺带回写。**real 侧 bit-exact 已补**（第三十一刀，决策 3 提前闭）：软浮点三件套（截断不进位/次正规清零/纯整数位运算）Rust 移植，六抽位型金标准逐位锁 = 独立参考脚本对拍 PyJASSPrng；三位 R2S 显示四舍五入语义全吻合，9 位 R2SW ~1ulp 残差与作者 demo 自身一致（记录在案，终审挂 4.3 真机探针） | ✅ 完成（含 real 侧） |
| 2.3 命令上下文族 | Issue*×286 + IssuedOrderId×62 | 需 sim 命令管线协同（跨 VM/桥/sim 三层）；「脚本驱动」→「可玩」的桥 | ✅ v1 完成（2026-11-03，四个字符串变体）：Issue{Point,PointOrderLoc,Target,Immediate}Order 收进 **sim 域既有分发器**（ADR-0004「接触面不增」兑现——interp.rs 壳零改动）→ SimBackend 四 order 方法 → 桥直通 world.apply；指令串路由 move/attack/smart/stop（未识如实 false，假设档：大小写敏感）；**attack-move** = apply(Move)+set_auto_acquire（不加 Order 变体——w3proto/w3server 零波及）：决策拍逐 tick 重采集（索敌圈=逐实体 definition().aggro，**objdata acquisition_range 首个行为消费**）、交战中原地、敌灭自动恢复行军；顺带修一个潜伏 bug：**路径重算曾用行动目的地而非 goal**（v0 里 Follow 与 goal 互斥故等价，attack-move 打破后敌位路径会冒充「到达」清行军目标）。ById/Instant/Build 变体与发令事件（GetIssuedOrderId×62）诚实留桩。真图 coverage：Issue* 出桩册。**残余**：ById 族、发令事件族、玩家侧 attack-move ✅（2026-11-04，第五十九刀：`w3sim::Order::AttackMove` 姿态令在 apply 内原子落地——录像回放与实况同径不丢姿态；proto tag 4 + server 受理（所有权闸同形）+ render A 键布防/LMB 落点令；proto/replay/testkit 消费臂编译强制齐补）。**2.3b 真图 arena 已闭**（同日）：`Map::walkable_grid()`（wpm→中性网格，CANT_WALK/BORDER 谓词、w3e 共原点）→ `Arena::from_cells_with_origin`（原点参数补齐——旧入口硬编码 (0,0) 令真图坐标全数越界，兵线站桩的根因）；桥观测计数（位移>4格/交战事件）进 coverage 报告——真图 `-ap` 230s 实测 **61 单位开拔、810 交战事件**，e2e 断言兵线开拔+接触；调用加权覆盖率随之 93.5%→**98.8%**；~~发令事件族~~（**✅ 已落**，2026-11-05，第一百三十九刀：`orderev` 域——Issue 四变体受理即点火三形[unit 75/76/77 + player 38/39/40，filter 门同构]；八 native：GetIssuedOrderId/GetOrderPointX·Y/GetOrderTarget(Unit/Item·Destructable v1 null)/OrderId·OrderId2String/GetUnitCurrentOrder；**order id 口径铁证互证** = 851968+w3g 动作码[0x03 smart/0x04 stop/0x0F attack/0x12 move/0x16 patrol/0x19 hold——真图比较值与 83/105 刀真语料表逐值对上]，≤4 可打印技能串按 4CC、长串答 0 假设档；corpus 常量码+签名锚。**余量**：~~世界侧玩家令不点火~~（**✅ 已落**，2026-11-05，第一百四十六刀：w3sim `apply` 受理即入队 `OrderEvent`（语义 kind——id 表归消费侧单点）+ `SimBackend::order_events` 钩 + 桥 step 回灌拍 `Interp::fire_world_order`（kind→id/三形码/句柄回解/记账）——**世界是唯一事件源**，139 期 native 直接点火已删（防脚本令双发，e2e 锁「恰一发」）；Cast 不入队（五相位覆盖）；AttackMove 按 attack 姿态 id=851983 假设档；smart 经世界塌缩成 attack id 记余量[Order 枚举无 smart 形，归协议刀]）、ById 族、GetOrderTargetItem 真值） |
| 2.4 英雄属性族 | GetHeroLevel×1832 + Str/Agi/Int/XP/技能点 | ✅ **2.4a 记账面已落地**（2026-11-03，第二十六刀）：`interp/hero.rs` 13 native（patch_common.j:1484-1506）——三属性读写（permanent/includeBonuses 无 buff 层直通）、XP 门槛双向重算（标准对战表 100/…/4500@10/30000@25，封顶 25）、SuspendHeroXP 只门 Add（Set 旁路）、UnitStripHeroLevel 归门槛剥级、技能点增减拒负、GetHeroProperName 暂空串；**不做英雄性门控**（2.7 实证 DotA 自定义 rawcode 分类位全 false）、纯读也建档（出生 level 1）。测试 5 lib + corpus 探针全绿。**后续半边**：成长喂数（objdata 英雄基值）、击杀 XP 管线（sim，3.5）、ReviveHero（3.5）、门槛表换地图 gameplay constants（objdata Misc 接线，换表只动 XP_THRESHOLD） | ✅ 2.4a 完成（3.5 依赖面就绪） |
| 2.5 写侧地形 | SetTerrainType/SetBlight/SetTerrainPathable | `-terrain` 恢复链 VY2 消费 | ✅ **v1 完成**（2026-11-04，第六十三刀）：SetTerrainType（六参实证）/SetBlight 族四变体出桩——SimBackend 写面 + bridge 双台账（读三件套先查台账再落 w3e 初值，w3e.rs「动态台账」档兑现）；圆域格中心采样。**留桩**：~~SetTerrainPathable~~（**已出桩**，第六十八刀：ConvertPathingType memo + wpm 网格 + 覆盖层，v1 仅 WALKABILITY——**2.5 至此全清**）、~~SetWaterBaseColor ×201~~（**已出桩**，第六十四刀 env 记账域）、~~VY2 恢复链 e2e~~（**6.83d 实证：换肤入口为死代码**——Command_Terrain 零引用/VR2 唯一调用者即它/VY2 仅由其挂线，活者唯 VP2 扫描器；十六刀档案勘误，六十七刀；写侧验收以 bridge 合成 e2e 为准） |
| 2.6 玩家槽位真值 | GetPlayerSlotState 等 | 需 w3server 会话协同；消除 WO 兜底 Player(1) 绕行。VM 侧视点槽已备（第二十八刀 `set_local_player`，ADR-0009）——2.6 落地时由会话槽推导其值 | ✅ **VM 半边完成**（2026-11-04，第五十七刀）：GetPlayerId 出桩（players 域真实现——桩册对照锚 ×2816 翻转，真图 coverage 断言已翻转绿）；slot_state 宿主注入面 `Interp::set_player_slot_state`（PLAYER_SLOT_STATE 码 0..=2、越界槽 no-op、ADR-0009 初始化参数纪律不进 tick 哈希；players.rs 域档同步闭账）。**留后续**：桥腿（ScriptedGame 泵喂 12 人局真值，with_local_player 已透传就绪）、server 会话腿（Match 槽位→VM 接线归网络局） ｜ **下半已补**（2026-11-04，第六十一刀 提交 1/2）：枚举宿主面 + 桥透传 + e2e/coverage 注入 DotA 布局（startloc 域同期落地）；**余量已清**（2026-11-04，第六十九刀，口径：台账+接线层/回灌观测面）：w3server `session/slots.rs` SessionSlots 台账（入座/离座/认回事件 → 16 槽 layout 无洞推导，码=common.j 常量、不依赖 jassvm）+ w3net sim_loop 三馈点（Join 新座/同名认回→mark_online、Leave→mark_left，观察位 id 超容量天然 no-op）+ `SlotLedger` 观测句柄（stats Arc 先例）+ VM 读回面 `Interp::player_slot_state/player_control`（初始化参数族只读不进 tick 哈希）与 `SlotState/PlayerControl::from_code`；真 TCP 接线实测（入座 PLAYING/断线 LEFT/认回翻回）+ w3cli 胶水 e2e（台账→换算→注入→逐 16 槽读回无洞 + SetPlayerController 写侧回灌观测）。**假设档**：离座 controller 保持 USER；观察位在 VM 槽空间恒 Empty；运行中翻转须入录像命令流才 replay 保真（w3g 0x17 先例，归组局刀 recorder）。**归组局刀**：~~SLOT_COUNT/Match 容量 12 化与 10 人 TCP 全形（须与脚本世界同刀）、server 所有权闸消费 controller（无 AI 接管消费方）~~（**✅ 已落，第一百九十九刀**：容量 12 化 + 哑座收口 + `NotUserControlled` 闸——见顶部增量块；~~serve 侧 `new_scripted_with_slots` 换装~~（**✅ 已落，第二百零三刀**：w3i 推导布局接线，见顶部增量块）；~~剩余半边 = 脚本 SetPlayerController 回灌，归 AI 接管刀~~（**✅ 已落，第二百零五刀**：Pump `controller_flips` 回灌，见顶部增量块）） |
| 2.7 分类域（过滤上下文） | GetFilterUnit×8902 + IsUnitType×497 | ✅ **已落地**（2026-11-03，第二十一刀）：EnumCtx 过滤上下文 + ConvertUnitType 常量族 + IsUnitType 谓词；分类位三源见现状快照。覆盖率 52.6%→52.8% | ✅ 完成 |
| 2.8 gamecache 域 | 宿主同步链下半边（ADR-0009 排队刀） | ✅ **已落地**（2026-11-03，第二十九刀）：`interp/gamecache.rs` 31 native（patch_common.j:1796-1832）——两级字符串 KV，语义与 hashtable 域同构（单槽型抹除/异型读默认/**GetStored 缺键答 0 有语料注释实证**）；**SyncStored×5 全 void 且单执行退化 no-op**（ADR-0009 决策 5）；Reload/Save 无磁盘持久化假设档（恒 true，宿主落盘属 4.x）。测试 4 lib + corpus 同步链探针（视点槽 1 门内 Store → Sync → GetStored 收敛读回，与第二十八刀咬合）。真图 Sync ×43 全挂 GetLocalPlayer 门——**泵配槽 1 前本域零真调用，覆盖率收益待配槽后复报** | ✅ 完成 |

**覆盖率基线副产物**（`w3cli coverage` 6.83d 首报，2026-11-03，改第二批排刀序的实证）：
- **Multiboard 族 ~17.5 万次**（占桩调用 82%）：记分板每帧刷新——语义上
  记账桩（UI 无害），按调用权重是最大墙面；值得一把记账刀拉高覆盖率数字
- **GetFilterUnit ×8902 桩**：单位组枚举过滤器拿到空柄——出兵过滤实际在
  null 单位上跑 IsUnitType，**有真实戏语义**，units 域刀候选（优先级高于
  multiboard：语义 > 数字）
- **GetPlayerId ×4246 桩**（恒 0）：脚本眼里所有玩家都是 0 号——2.6 的又一实证
- 其余在册桩与既知一致：GetHeroLevel×1832（2.4）、IssuePointOrderLoc×48
  （2.3）、Leaderboard/sound UI 族（无害）

**第二十一刀后复报**（2026-11-03）：GetFilterUnit/GetEnumUnit/IsUnitType 出桩册，
加权 **52.8%**（桩 142→139、真名 119→122）。当前最大桩面：
**Multiboard 族 ~23.1 万次**（记账刀候选——纯 UI 记账，拉数字不拉语义）、
**GetLocalPlayer ×19653**（本地路由灰区：本地/同步语义分界须先 ADR 定界再动刀）。

**第二十二刀后复报**（2026-11-03，2.2b port 同树）：multiboard 整面出册，
加权 **93.5%**（桩调用 22.9 万→3.1 万、真名 133、桩名 126）——首批基线的
「Multiboard 占桩调用八成」实锤。剩余桩面降一档：GetLocalPlayer ×16224
（灰区已定界：**ADR-0009 规范视点槽**，2026-11-03——war3map.j 319 处普查
全在 UI 面 + 43 处宿主同步门，零模拟态喂入；native 实现刀已落地，见
第二十八刀复报）、UnitInventorySize ×4840（3.4 物品域的最大单点）、
GetPlayerId ×4641（2.6）、GetHeroLevel ×1990（2.4）、LeaderboardDisplay
×1670（姊妹记账刀，四号窗口在途）。jassvm 域刀线自此以**语义刀**为主
（数字墙已拆）。

**第二十八刀后复报**（2026-11-03，ADR-0009 落地）：GetLocalPlayer 出册
（`interp/players.rs` 小臂 + `Interp::set_local_player` 宿主 API；规范视点槽
默认 0、越界钳 15、初始化参数不进 tick 哈希；未注入时行为 = 旧桩保真）。
桩时代恒 Player(0) 令宿主同步门（==WO）永不点火——×16224 调用全走错支，
此为语义修正而非记账。**桥侧 `with_local_player` 透传与 DotA 泵槽 1 是
5 行后续**（w3bridge 已被 2.3 认领，随其刀顺带）。覆盖率数字复报由
④（objdata 线）顺带跑——leaderboard（第二十五刀）+ 本刀 + hero（第二十六刀）
三刀增量合报。剩余桩面头名易主：UnitInventorySize ×4840（3.4）、
GetPlayerId ×4641（2.6）、Issue* 族（2.3 在途）。

### 第三十二刀（已提交）：fuzz 线 v1——解析器 no-panic 契约的库内确定性手柄

crates/w3fuzz（新工作区成员，⑥ 基建线首刀）：

- **契约**：w3mpq/w3formats/w3proto 对**任意字节**要么 `Err` 要么成功，
  panic 即 bug——它们的输入全是不可信数据（用户地图文件、TCP 帧、
  录像指令流），一次 panic 就是服务端/CLI 的一次崩溃
- **库内手柄而非 cargo-fuzz**：无 CI 仓库的门禁纪律是本地跑全量；
  固定种子 + 真图语料种子，`cargo test -p w3fuzz` 即完整一轮，失败
  消息带 seed/iter **逐位可复现**；`W3FUZZ_MULT=<k>` 放大本地深跑
- **引擎**（`mutate.rs`，splitmix64 零依赖，与 2.2b port 前身同规格）：
  七种操作——位翻转/字节覆写/u32 长度字段覆写/短段清零/段内拼接/
  截断/受控生长；位点 50% 均匀全长 + 50% 偏向前 1 KiB 结构头部
  （magic/长度字段攻击面）；增长硬上限做分配守卫。引擎自测先行，
  首跑即抓到自身两处同型切片越界（`1 + min` 应为 `min(1 + …)`）——
  契约测试先吃自己的狗粮
- **覆盖面**：mpq 整图变异 → `from_bytes` + 真文件名抽取（扇区解压/
  解密深路径）；formats 十 chunk 真图种子（w3e/w3i/wpm/doo/units.doo/
  imp/w3r/wts/mmp/shd——shd 尺寸取自 w3i）；proto 三解码器
  （ClientMsg/ServerMsg/Order 录像流）双向打（合法帧编码变异 +
  纯随机小缓冲）
- **基线一轮 ~2900 变异输入零 panic**（mpq 300 + formats 200×10 +
  proto 550，语料缺失环境自动跳过）；引擎单测 4 件随行

**扩面刀（第三十四刀，2026-11-03）**：契约对象扩为五 crate
（+w3jass/w3map/w3replay），四路补面——

- **jass**（`tests/jass.rs`）：parse 成功再喂 check；双层种子 = 合成
  小函数（150×4 形状）+ 真图 war3map.j 整本（12 基线；scripts\ 前缀
  兼容同 w3cli），lossy UTF-8 解码后进解析器
- **map**（`tests/map.rs`）：变异归档 → `from_bytes` → `Map::load`
  全管线——块表指向被篡改时格式解析器吃到的是解压后的坏字节，单文件
  抽取面拼不出这条组合链；装配层（LoadReport/wts 套用/坐标换算）在链上
- **proto→视图**：ServerMsg 解码成功再喂 `ClientView` 状态机
  （快照/增量/终局三分支 apply）
- **formats 补口 + w3g**：blp（war3mapMap.blp）/slk（UnitData +
  UnitAbilities——objdata 源格式）/w3o×3（w3a/w3b/w3d，第二十一刀实证
  DotA 在档）；w3replay `parse_seed`（c3f6635 面）——真 .w3g 语料未入库
  （4.3 刀已寻获本地语料，真文件锁归其刀），先以合成 v1 录像种子
  （构造器自 w3g/tests.rs 复制精简）**自证可解析**后再变异
- **深跑零 panic**：全套 MULT=20（formats 53s / mpq 148s），jass/map
  再加压 ×50（55s/83s）——五 crate no-panic 契约先验成立

## 第三批：M5 ★DotA 可玩（最重的主体工程）

**关键路径：对象数据接线是地基**——基础接线 v1 已落地：`GameData::unit_catalog`
→ `ScriptedGame::with_unit_data` → VM 出生状态与 w3sim 实体定义；CLI coverage
已默认挂目录。1.26 真语料读取 836 个单位定义，步兵基础数值锁定；真图 `-ap`
4000 tick（200s）已实跑。护甲减免/英雄属性/VM↔世界持续状态同步仍待后续管线，
当前无目录/未知 rawcode 仍走原占位行为。范围与限制见 ADR-0006。

| # | 事项 | 依赖 | 状态 |
|---|---|---|---|
| 3.1 | **对象数据接线**（GameData → w3sim 单位数值：HP/攻击/护甲/移速） | — | ✅ v1 完成（2026-11-03）：13 项基础数值 + w3u 覆盖/继承；出生状态在 region 回调前就绪；移动/显式攻击消费数值、快照/视野与哈希接线。减免/成长/持续同步后续 |
| 3.2 | 战斗 v1：攻击循环/BAT/攻击点/弹道速度 | 3.1 | ✅ v1 完成（2026-11-03，两提交）：w3sim 攻击循环状态机（起手 windup——挥击中止步/目标变更重起/出逃或阵亡取消不耗冷却 → 出手判定 → **BAT 自出手起算**）+ homing 弹道（速度/伤害发射时快照、目标亡消散、攻击者亡不召回）+ 哈希入 windup/弹道（旧录像检查点失效，先例隐身位）；数据面经探针定案 **udp1（dmgpt1）/ubs1（backSw1）/ua1w（weapTp1）** 三 4CC（推翻预想的 ua1p/ua1q——那俩是溅射/面积），objdata→桥 µs→tick 量化（ADR-0005）注入 `set_attack_profile`；语料锁 hfoo 0.5s·近战、hrif 0.17s·远程。**弹道速度真值在 Profile TXT（ua1z，段未接）暂以 1000 u/s 常量供给**（假设档记桥侧）；掷骰/护甲减免归 3.6；后摇取消 v2 已落（八十二刀：站桩窗+移动令取消+入哈希） |
| 3.3 | 技能/buff 语义（ability 记账 + 施法五相位管道已就绪，纯消费侧） | 3.1 | ✅ **管线 v1 完成**（2026-11-04，第五十六刀）：w3sim 施法状态机（`world/cast.rs` 受令五闸[存活/施法中/冷却/法力/目标存活+射程] + cast point 倒计时 + 完成四相位同拍依序 + 死亡打断只发 Endcast + 施法生根不攻击 + 法力/施法态/冷却/画像入世界哈希）；桥 `spell.rs`：AbilityCatalog 逐级画像量化注入、宿主 `cast_ability`（VM 技能册等级闸→世界映射→order_cast）、**step 第四拍相位回灌**（法力同步先行→fire_spell_event 五相位）；jassvm 桥域 API 四件（world_id_of/handle_of_world/ability_level/set_world_mana）。合成 e2e：Effect 274/Channel 289/Endcast 293 真注册，handler 内 GetSpellAbilityId/TargetUnit/X/扣费后法力全对。**假设档**：~~cast point 恒 0（acat 未接线）~~（✅ **106 刀已接真值**：acas → Cast1..4 元数据正规链；底表 AHbz 1.0s / 图内 DotA overlay 0.5s、图内 83 技带前摇 0.15-60s；AHtb 无列 = 即时（底表实测 Cast1=0.0）；56 刀倒计时/到达拍扣费机制纯喂数值）、Channel 受令时发、无 backswing。**余量**：~~ById 命令族路由（真图脚本施法入口）~~（**字符串侧已落**，第七十八刀：aord=Profile 段 Order 键（`Units\*AbilityFunc.txt`，[AHtb] Order=thunderbolt 三包铁证）→ AbilityData.order + Issue*Order 技能匹配路由——真图 thunderbolt×31/slow×26 等 150+ 技能串自此施法；数字 ById（852xxx）order id 表在引擎二进制、本机不可实证，真机探针记档）、PRD、~~buff 效果~~（**已落**，第七十四刀 3.11c：BPSE 眩晕白名单 + 双轨时长 + 门控三处 + VM STUNNED 谓词全链，见波次③行）、~~targets 词表~~（✅ **112 刀已落·队伍面 v1**：AbilityProfileWire/SpellProfile + targets 位集（0=不限制）；order_cast 新闸——同队目标须 ally/friend 位、异队须 enemy 位、自身恒过[假设档：enemy 词表自身施法引擎语义未证]；分类位[air/ground/hero/organic/…]入世界——**✅ 第一百二十四刀已落地基**（`UnitClass` 进 `Def`，OR 语义消费 air/ground/hero/nonhero/structure/ancient/mechanical/ward；organic 无世界数据记余量）；哈希同刀。sim 82 四臂 + bridge e2e enemy 拒同队）、法力回复、~~B 码 buff 脚本可见 + 驱散~~（✅ **第一百二十七刀已落**：`World::remove_buff`（stun/invis/slow 派生态收口 + 到期事件）+ `SimBackend::world_buff_level/world_remove_buff` 两默认钩——`GetUnitAbilityLevel` 技能册 miss 后回退世界在身 buff，`UnitRemoveAbility(B码)` 驱散落世界；真图显影尘 `GetUnitAbilityLevel(Bdet)` ×5 轮询的语义面）|**数据前置已齐**（2026-11-04，第四十五刀）：`w3objdata::abilities`——AbilityData.slk 基值 × w3a 覆盖，字段映射生效层探针定案（aran=施法距离/atar=目标词表 27 token/aite/arlv/acdn 冷却/amcs 耗魔/adur+ahdu 双轨时长——AHtb 风暴之锤非英雄 5s/英雄 3s 语料铁证/aare 范围/abuf buff 表/alev 等级门控取值器，"-" 缺席记 None）；EfctID 效果链 v1 未接记档（**考古证伪，2026-11-06，预研不立刀**：底表 War3Patch 44 行/DotA 图内 62 行带值，值全为 X 系码（XHbz×25 等），X 对象住在 AbilityBuffData 且**只有 isEffect=1 元信息、零 Data 数值**——EfctID 是「引擎效果实现标记」非数值容器；宿主本行 Data 系全有值（AHbz 伤害 DataB/眩晕 DataC 实证）——Data 直读路径无漏层，效果行为对标既有 order 路由/指纹层（78/74/102/109 刀）。消费面刀证伪；数据面降低优先（仅指纹门参考价值）。探针 `.w3cli-out/probe/efct/`） |
| 3.4 | 物品/背包/信使/合成 | 3.1 | 未始——**3.4a 记账面已落地**（2026-11-03，第三十二刀）：`interp/item.rs` 40 native（patch_common.j）——item 实体真读回（4CC/位置/归属/充能/UserData/旗标对）+ 背包槽操作（首空槽进包/指定槽/卸下落单位位/点·槽·目标三态掉落）；**UnitInventorySize×4840 出桩**（假设档恒 6——DotA 语境英雄/信使皆 6 格，换真值只动 INVENTORY_SLOTS）。**测试抓到一类提取 bug**：`as_num() as i32` 经 f32 吞大整数低位（'gold'→0x676F6C00），item 域已改模式匹配——**四域批量修已毕**（第三十四刀：leaderboard/hero/multiboard/players 全改 `Value::Int` 直取 + 四条大整数回归锁；players 的 SetPlayerAbilityAvailable fourcc 能力码为实害点）。留桩：UnitUseItem×3（3.3 施法管线）、EnumItemsInRect（EnumCtx）、**ItemData 名册已落**（2026-11-04，第五十一刀）：`w3objdata::items`——29 个 i\*\*\* 4CC 全走 Items 元数据正规链（ilev/icla 7 值域/igol/ilum/iuse/iabi/旗标族）+ item_catalog（w3t 覆盖/继承）+ 名字源 ItemStrings.txt 段内 Name=（本地化层语言随安装；ItemFunc 实证仅 Art）；GetItemName/Level/Type/IsItemId 族的消费接线归 3.4 后续（w3t unam 覆盖与商店库存三件同记余量） |。**名册消费面已接**（2026-11-04，第六十刀）：`Interp::set_item_catalog` 注入面（ItemInfo 经 crate 根）+ GetItemName/Level/Type 与 IsItem(Powerup|Sellable)/IsItemId 三族出桩 + ConvertItemType memo 族（== 惯用法）；ITEM_TYPE 码序 1.27 实证（UNKNOWN=7 对齐）；桥 `with_item_catalog` + coverage 真图喂数绿。**余量**：~~UnitUseItem×3~~（**已出桩**，第六十五刀：名册首技能→cast_ability level=1、不经技能册闸）、信使/合成、~~w3t unam 覆盖~~（95 刀）、~~商店库存~~（✅ **已落**（第一百零五刀，提交前核号）：92 刀记账面 → 真语义域——Item 双变体（Add/RemoveItemToStock）出桩 + stock 拆 items/units 双表升 **BTreeMap**（补货拍 = VM 内首个时间推进型记账态，Handle 补 Ord derive）+ `StockEntry`(cur,max,restock) + 补货拍 `tick_stock`（istr 秒×20 tick/件、cur<max 才走、+1 恰落第 total 拍）；宿主 `set_stock_restock`（桥 with_item_catalog 从 ItemData.stock_regen 组装——**95 刀 istr 首个消费闭环**）+ `stock_level` 观测读回（slot_ledger 先例）+ 桥 step 泵挂拍。**记档**：Unit 变体不补货（UnitData 无库存字段——ustr 是力量基值 4CC 撞名；DotA Remove→Add 惯用法 = 脚本自管实证）；isst（首发延迟）记余量；~~买路径扣减（BuyItem 归协议线/UI）~~（✅ **第一百五十三刀已落**：购买命令全链 v1——考古定案 DotA 购买=纯引擎面（脚本零 SELL 注册/零 AddItemToStock），`EVENT_PLAYER_UNIT_SELL_ITEM=271`（common.j 实证）；`Order::BuyItem{unit,shop,item}`（proto tag 6/replay/render 消费臂齐）→ world 旁路 buy_requests → 桥购买拍 → `Interp::engine_buy_item`（金查扣[GOLD 槽+igol 经 ItemInfo.gold_cost 新字段]/库存记账扣减[缺席=不限]/UnitAddItemById 同径入包/271 事件+GetBuyingUnit·GetSellingUnit·GetSoldItem 三上下文）；server ingest 所有权闸同形。e2e：金 500−200、库存 1→0 拒二买不扣金、事件三上下文全对；余量：拒因回执（客户端 UX）、购物距离闸、购物 order-id 镜像（141 面）、**物品店自有库存面**——✅ **第一百五十七刀数据地基已落**：Profile 卖品面解析（`usei`=Sellitems/`useu`=Sellunits → `UnitCatalog.sales` 侧表，保 UnitData: Copy）；**考古修正**：33 刀「地图不携带 Func.txt」误记——DotA 图内有 `Units\NeutralUnitFunc.txt`（37 段 Sellunits 酒馆卖英雄，n005/ntav 各 12）、**物品店零 Sellitems**（脚本 PAWN 处理+库存数组记账实证）。**卖品源终局探针（第一百六十二刀，全矩阵）**：全族 Func `Sellitems`=**0**（Human 118 段全 Sellunits 且卖的是单位 h0xx 非物品）、`units.doo`/`w3u` 缺席、`UnitUI.dropItems` 无货、脚本零库存 native、`ItemData` 无商店关联列——**DotA 物品店目录本地不可得**（157 行「自有库存模型」推断修正：本地数据无法还原卖品表，真图商店在客户端显示空 = 诚实降级；社群数据源/真机探针另立）。能力锚已锁：`Asud`=Sell Unit / `Apit`=Purchase Item（162 刀 corpus），引擎卖单位 269/购买 271 已备；酒馆卖英雄链（引擎卖单位=269）记余量）；AllStocks 四变体留桩（零实调不臆造商店集语义）。验证：jassvm 171+30（corpus 签名锚 +2）/ bridge 24+12（istr 2s→40 tick 到货 + max 钳 + 单位表不补 e2e））
| 3.5 | 英雄循环：经验/升级/属性成长/复活 | 3.1、2.4 | ✅ v1 完成（2026-11-04，第三十八刀，三提交 5b83f20/0045cce/dd84e15）：**双向死亡同步链**（世界击杀 SimEvent::Died 带位置回灌 VM——victim 翻死 + 死亡事件点火，DotA 死亡系统自此看得见世界击杀；KillUnit/RemoveUnit/写非正生命/伤害打空四路死亡迁移统一 despawn 世界实体）+ **击杀 XP 管线**（melee 分摊：被杀单位 ulev 查授予表 25/40/65…假设档 → 击杀者玩家分摊圈英雄 floor 均摊余数给 id 序最小；授予走 grant_xp 与 AddHeroXP 同径含 Suspend 门）+ **门槛表换装兑现**（HeroTable 降字段 + set_hero_xp_thresholds；w3objdata 新 misc.rs 解析 war3mapMisc.txt——**DotA 实证 NeedHeroXP 200..32400 + HeroExpRange=0.0 即 DotA 关掉引擎邻近分摊、XP 分发归其脚本系统**，引擎如实惰性不双发；DamageBonus 四行与 3.6a 硬编码表逐列吻合记档）+ **等级/复活事件**（78/41、83/46 双通道，events 抽通用 fire_unit_event_pair）+ **三围成长**（ustr/ustp/uagi/uagp/uint/uinp/upra 进 FIELDS，Hamg 14/17/19+1.8/1.0/3.2 主INT 语料锁；HeroSeed 经 UnitInitialState 急建档，小数成长累加器 floor 累计）+ **ReviveHero/ReviveHeroLoc**（满血满蓝 + region 穿越同径 + 世界侧复用 on_unit_created 重生零新 trait 面）。桥缝两小件随刀带走（with_local_player 透传 + projectile_speed 真值，9c64588）。e2e 语义修正：main 后预置 132（脚本清理 dummy 旧记账虚增不再）、deaths_synced_total/units_spawned_total 观测。**余量**：三围→战斗数值换算（**数据半边已落**，第七十五刀：misc 八键探针定案 + DotA 语料锁——StrHitPointBonus=19/IntManaBonus=13/AgiDefenseBase=-1.0 均特调 ≠ 原版；消费半边 bridge spawn 派生属性 + sim 应用待 bridge 面空）、授予表社区两说终审挂 4.3 真机、英雄名（upro） | ✅ v1 完成 |
| 3.6 | PRD 伪随机 + 伤害类型/护甲减免表（社区公式完备） | 3.1、2.2 | ✅ 3.6a 完成（2026-11-03，**掷骰 + 减免表**；PRD 留 3.3 技能刀——消费方是暴击/闪避类技能）：w3sim 转录 ADR-0007 原版 PRNG（`rng.rs`，与 jassvm 同规格双副本、金标准 seed 12345→189832/638801/925099 双侧同锁）逐骰真分布掷骰（出手/发射时刻，消费序 = 攻击者 id 序；RNG 不进世界哈希——历史确定派生）；减免 = round(raw × 攻甲乘数表 × 护甲值公式) impact 时刻结算，公式 = 正甲 1-0.06A/(1+0.06A)、负甲 2-0.94^(-A)（迭代乘法，powf 在 §5.5 禁单）；**乘数表社区定案**（普通克中甲 150%/穿刺克轻甲 200%/攻城克城甲 150%/魔法克重甲 200%/混沌全通）；数据面探针定案 **ua1t（atkType1）/udty（UnitBalance.defType）**，语料锁 hfoo Normal·Heavy、hrif Piercing·Medium、Hamg Hero·Hero；**假设档**：取整方向 round-half-up、下限 1 钳制、内置类别缺省（英雄英雄攻/古树城甲）——待真机探针。哈希入 dice/sides/双类型（旧录像检查点连续第二刀失效） |
| 3.7 | 寻路挤压/让位 parity（整数 A* v1 已落；卡兵/拉野依赖碰撞怪癖） | — | ✅ v1 完成（2026-11-03，第三十五刀）：碰撞层三件套——**档位量化**（社区最铁实证 16≡31 同档：0-15.99→16/16-31.99→32/32+→48 软上限，圆近似）、**重叠分离相位**（world/collision.rs，移动拍后战斗拍前，SEP_TICK=8 假设档待校准——社区无公开数值）、**移动占用检查 + 代数滑移避让**（45°/90° 探针全代数无三角函数；被堵原地等待 goal 保留 = 卡兵手感）。Def.collision 入哈希（旧检查点三连失效）；内建近战射程 40→100（hfoo 实证口径——碰撞和 64 下 40 永够不着，v0 简化值被碰撞层证伪）。**v2 前半已落**（2026-11-04，第七十一刀）：**方形 AABB 档位**（tiered 值不变语义改半边长，边长 32/64/96/128 对齐社区铁证；最小贯穿轴分离/双轴占用判据）+ **ucol 桥腿真值闭缝**（lib.rs:783 声明缝一行闭，四十刀数据侧消费）——35 刀七件旧测全存活 + 方形差分锁；w3sim 61 绿。v3 已落盟友让位（八十刀：同队双遍解叠；初版 1.5× 越墙永困被墙测抓出改双遍）；v4 已落推挤让路（2026-11-06，第二百零八刀，接 realpush 链级事实一「泉水堵死」——复活英雄被 4 个 AFK 队友+泉体围死、goal 已受理 14000 tick 零位移；80 刀对称解叠只处理「已重叠」，围而不叠的包围圈对分离相位零触发，纯侧移滑移只会沿撞区边缘来回蹭）：移动拍直步被挡时 **push_through 推挤让路**（原版 unit pushing——只推同队且无 windup/cast 的静止者，敌方照旧阻挡+绕行；候选定序前向优先[窄走廊垂直出界被墙封死，前推是唯一出路]/左右垂直后备；推移量 = exit_t 全代数出撞区最小距离，限 PUSH_TICK=8 假设档；**shove 链式递归**[前推撞第三方时先推第三方——一列堵路单位被依次推着走，深度限界 5=泉水 4 队友实证+mover]；被推者落点占位检查**不豁免已重叠者**——推移不得制造/加深重叠，否则链式退化为推叠）。顺序：直步→推挤→滑移→停（先推后绕——90° 纯侧移滑移的「假进展」会使后置的推挤永不触发，首版实测教训）。开阔地卡兵/绕行行为零漂移（35/71/80 刀七旧测全存活）。测试 +5：走廊盟友推穿/敌方不推/推不进墙/链式传递/双跑确定。v5 余量：转身速率、(16,16) 偏移对世界物/射程效应、PUSH_TICK 真机校准。测试 +7：档位锁/分离/绕行非死锁/卡兵量化/零碰撞/墙界/哈希覆盖 + 双跑确定；47 w3sim + 下游 w3server/w3net/w3game 全绿（整局 e2e 不卡死） |
| 3.8 | DotA 迷雾语义（真视 v1.3 已有基础：哨岗/显影尘/宝石） | — | ✅ **v1·破隐交互**（2026-11-04，第六十刀）：攻击出手/施法受令破隐 + 重隐计时（CLOAK_FADE_TICKS=20 假设档）；挥击中止不破隐；隐身位+倒计时入哈希；server fog 集成（破隐窗口 UnseenTarget 放行/重隐同码拒）。**余量**：哨岗/显影尘/宝石（3.4 道具面；**真视考古已定案**（118 刀）：Atrv 四处零存在系臆传码——哨卫=UnitAbilities 挂 Adt1（Rng 图内 850/基表 1100 引擎被动；✅ **119 刀实现兑现**：with_abilities 提 Adt1 Rng → definition.true_sight（abilList 含 Adt1 判定）——view.rs 真视圈消费面现成，e2e oeye→1100 系合成值，**真图 850 由 120 刀语料锁**（map_overlay 直读图内表））、尘=AItb（Area 1050/Dur 12/Bdet；✅ **127 刀已落脚本可见面**：`GetUnitAbilityLevel(Bdet)` 回退世界 buff + `UnitRemoveAbility(Bdet)` 真驱散——尘的 0.02s 轮询层自此可工作；AoE 施加/揭示谓词 ✅ **129 刀已落**：`SpellProfile.area`（aare）→ cast Effect 相位 `apply_area`（半径平方 + 队伍过滤[无队位→敌方，尘语料锚] + 124 刀分类闸）——点施法/无目标施法自此不掉 buff；`Entity::is_revealed`（Bdet 码锚）→ view.rs 揭示消费（invisible+revealed 回普通视野口径，可见性 v1.4）；触发面（玩家物品使用命令）归 3.4）、宝石=纯脚本 dummy cast，详见快照段定案）、~~buff 临时隐身~~（✅ **111 刀已落**（提交前核号，110 被 4.3 驱动器落走顺延）：探针定案真图 order=windwalk 22 技、buff 码 14 自定义 → 码白名单不适用（slow 教训复现），判据 = ability 侧 order==windwalk；BuffEffect/Wire + invis 位，施加即时隐（无 fade 假设档）+ `Entity.invis_buffs` 侧面表（过期出表、空则 invisible 翻假且 recloak 收口——无源不复隐；多源任一在身保持）；破隐交互（3.8 v1）零改动复用；哈希同刀。sim 81 + bridge 26+12（e2e）；windwalk DataA（移速/背刺）~~记余量~~（**证伪**：a033c1a 备档——windwalk DataA 非移速面））、**昼夜钟/夜视 ✅ 已落**（第一百三十四刀：底表 MiscData 三键真值 **DayLength=480/Dawn=6/Dusk=18**（War3Patch 同值、DotA 未覆盖）入解析 + `World.time_of_day`（定率 0.0025 h/tick 推进、入哈希、脚本跳钟经 `SetFloatGameState(TIME_OF_DAY)`——**真图写法，DotA init 打 6.00**/`SetTimeOfDay` 落世界）+ `Entity::sight(night)`（**night_vision 3.1 起的死数据**——server view/audit 雾面自此夜用夜视）+ 桥泵回灌 VM TIME_OF_DAY 槽（92 刀「静止于最近 Set」假设档活体化；GetTimeOfDay/SetTimeOfDayScale 三 native 同刀）；开局 8:00 假设档待真机、Scale 纯记账）、~~fade 真值~~（✅ **第一百四十三刀已落**（world/jassvm 半边随 628693b 卷入 142，勘误见 PARALLEL）：底表 `InvisSpeed=0.4s`（两档同值，社区常量表交叉）→ `CLOAK_FADE_TICKS` 20→**8 tick** + `World.recloak_ticks` 可配（misc 解析/语料锁 + apply_misc 第五腿量化注入——图内覆盖支持）；cast/combat 两破隐点换世界字段；每技能自带 transition 字段的覆盖记余量） |
| 3.9 | w3game 客户端壳（crate 未建：w3render + input + w3net 客户端组装；M3 无头真客户端已验证，缺组装层） | — | ✅ v1 完成（2026-11-03，第二十三刀）：新 crate `w3game`——`NetBridge` 网络桥（tokio 后台线程 + 双 mpsc + ack 记账）、`run_headless` 无头 bot（自 w3cli 升格）、`window::run_watch` 组装入口（feature `window`）；**客户端解 w3sim 依赖**（竞技场几何改内置副本，锚点采样测试锁两份几何同步，`cargo tree -e normal` 零模拟核心）；w3cli 退薄转发。测试：5 lib + 3 真 TCP 桥集成；窗口 `--demo --shot` 冒烟实证「输入→命令→服务器→画面」全链 |
| 3.10 | 观战槽（M5 DoD「观察位」分解项） | 3.9 | ✅ v1 完成（2026-11-03，第二十七刀）：协议 `JoinSpectate`（上行 tag 3）+ `Welcome.spectator`（下行尾字节，ghost 位纪律）；观察位**不进 `Match::slots`**（`observers` 集 + `join_observer`，零新 RejectCode——命令自动 NotInMatch），视图 `all_ids` 全量无迷雾复用 `compose_view/filter_events` 零分支；传输 `SPECTATOR_COUNT=4`（id 6..=9）独立槽池；客户端 `connect_spectate`/桥/`--spectate`（WatchConfig Option 化）。测试：proto 9 + server 25+8 + net 11（迷雾差分/拒因/容量）+ game 4；真 TCP 冒烟：玩家 10 实体（雾）vs 观察位 16 实体（全量） |

M5 验收（DoD）：10 人 + 观察位打完一整局 6.83d；命令延迟 ≤150ms（**测量面已备**，第五十八刀：`w3game::latency`——点击→首个可能生效帧口径，run_headless/NetBridge 收尾出 count/均值/p50/最大，绝对值归真机验收）；泄漏测试绿（37 刀巡检 8/8）；录像可回放（`w3cli replay` + 55 刀 `desync` 对拍；**真图局 ✅ 第九十九刀**——`Setup::ScriptedDota` + 脚本重放驱动器，e2e 519 检查点全过、终局哈希/winner 对拍一致）。

### M5 收口：并行波次（2026-11-04 排期）

分项全 v1 之后，余额**约 10 刀**，集中在「调用端 + 效果落地 + 组局」。
按文件面切分，真正互不相交的并行槽位 **4–5 个**；⑦ 跨层宽刀独占。
**波次 = 开工顺序**，认领仍走 PARALLEL.md 占用表（本文只排面，不排人）。

| 波 | 任务 | 文件面 | 与谁冲突 | 验收 |
|---|---|---|---|---|
| ① | **3.11a `Order::Cast` 全链**（sim→proto→server→replay→客户端输入） | `w3sim/{entity,world,world/cast}`、`w3proto/order`、`w3server/{wire,session/ingest}`、`w3replay/{playback,testkit}`、`w3render/{input,app/input}` | **独占**（⑦） | ✅ **v1 已落**（第六十二刀；**归属勘误**：代码随 a28db20 误卷，信息缺档见 PARALLEL §六）：tag 5 + 五闸同码 `CastRejected`（tag 9）+ ingest 目标闸（雾外/隐身/不存在与攻击同码）+ 两处换算归一；**余**：真图英雄施法 e2e（等 AbilityCatalog 画像注入）与客户端技能按钮 |
| ① | 3.12 objdata 余量（三围加成键、护甲参数、商店库存 isst/isto/istr、w3t unam） | `w3objdata/src/*` + tests（只碰 lib.rs 缝） | 无 | ✅ **已落（2026-11-04，分析窗，第九十五刀）**：① `ItemData` 商店库存三件——元数据 + 真值双锁定案 **`isst`=stockStart（首发延迟）/ `isto`=stockMax / `istr`=stockRegen（补货秒）**（4CC 与字段名反直觉；1.27 级联实测 rat9/pams/gold 上限 1/2/3、补货 120s、首发 0）；② `w3t` 的 `unam` 覆盖 [`ItemData::name`]（ItemStrings 只做底，标准段/自定义段均改写）；③ `MiscData.DefenseArmor=0.06`（3.6a 正负甲公式常量的数据真值源）。**语料勘误**：War3Patch.mpq 的 `Units\MiscData.txt` 是 **44 键稀疏覆盖**（war3.mpq 底表 92 键）——按整文件级联读会丢 53 键（含 DefenseArmor），底表探针按加载序合并键（引擎内部机制记假设档）；顺带确认 1.27 底表 Str 25 / Int 15 / AgiDefenseBase -2。测试：28 lib + 3 item_data + 4 map_overlay + 8 unit_data 全绿，`fmt`/`clippy -p` 净。**余量**：`DamageBonus*` 攻甲倍率表换表消费归 3.6；库存三件的补货/商店消费归 3.4 |
| ① | 3.13 `six_clients` 竞态修复（刀 52 记档 flake） | `w3net/src/server.rs`、`w3net/tests/transport.rs` | 无 | ✅ **已闭——72 刀顺带根治 + 30 连跑验收**（2026-11-04，第七十五刀验收记档）：根因 = NoSuchUnit 迟到目标歧义（bot 按旧帧选目标、落地前目标已亡）曾被计入 `rejected_cmds` 硬拒桶，触发 `==0` 断言偶发红；72 刀分账（迟到族 → `apply_late_cmds` 桶宽松上限断言）后自然闭。**验收实证：six_clients 连跑 30 次零 flake**（10+20 两轮）；52 刀另一候选「来自未来的 ack」窗口未再现（无复现不修复，记档待再现时以分计数定位）。3.13 状态自 60 刀记档滞后至此清账 |
| ① | 4.3 驱动/回归（解析侧先行） | `w3replay/src/w3g/*`、`w3cli/src/cli.rs` | 轻微（cli 测试面） | 真语料逐局「恰好耗尽」（**卡语料**） |
| ② | 3.11b `Issue*OrderById` 路由（脚本施法入口） | `w3jassvm/interp/sim.rs`、`w3bridge` | 撞 ① 的 order 管线 | ✅ **已落**（串半边随技能 order 路由刀；整型半边 276 刀十变体；全表 277 刀 350 行；无串 id 直连 278 刀 120 行；**Aspb 容器展开 279 刀**——485 行容器展开入册/来源标记拆除）。**余量**：FF4 容器通配受理机制（A2WO 基座 Aroc vs 852625→AItb 矛盾未定案，归真机/深逆向）、Instant 队列语义/instantTargetWidget 即效、Build/Neutral 族；「真图脚本施法掉落→生效」e2e 归语料归位后验收 |
| ② | 3.7v2 碰撞形状（方形+(16,16)、盟友让位、转身速率） | `w3sim/world/collision.rs` | 撞 ① 的 `entity.rs` | 十字围杀 + 双跑确定 |
| ② | 3.14 客户端 UI 面（技能栏/物品栏 HUD、MDX 余量） | `w3render/src/app/*`、`viewer.rs`、`terrain_art.rs` | 不撞（① 只动 input/scene） | ✅ **HUD v1 已落**（2026-11-04，第一百刀）：`app/hud.rs` 底部命令栏骨架——头像框（阵营色）+ 自家英雄身份/HP 行 + 技能 4 格（QWER）/物品 6 格（1-6）**占位**（协议尚无技能册/物品栏下发，协议扩展后逐格点亮）+ 热键提示收进栏内；**链路状态行**（`LinkNote` UI 枚举 + `LinkProbe` 探针注入——w3render 不依赖 w3game，宿主壳映射 `LinkStatus`；4.1 会话 UX 窗口呈现闭环：reconnecting 黄/LOST 红/online 绿）。验收按口径走**窗口冒烟截图**：真服务器 `watch --demo --shot` 两轮 Vulkan 实拍 + 视觉核对（底栏/头像/格子对齐/无豆腐块）。**MDX 余量未动**（归 ⑧ 线）；**小地图已落**（2026-11-04，第一百零一刀）：`app/minimap.rs`——左下角方面板（复用地形贴图 + 实体点[ClientView 同权零泄漏：残影灰、自家金] + 相机视野框）；三套坐标换算收拢单测三件（世界 y 翻转往返/越界钳回/HiDPI 锚点——`panel_rect_physical` 是逻辑↔物理唯一换算点）；**点击路由**：面板内左键跳镜头、右键发移动令（同一条 submit 路径）、双键吞掉不落世界；`BAR_HEIGHT` 与命令栏同源。验收双证据：像素采样（边框/三色点/相机框逐色命中）+ 视觉复核（DPI 1.25 物理口径）。余量：~~法力条（协议无 mana）~~（✅ **已落（第一百三十五刀）**：EntityState +mana/max_mana 8 B——动态逐帧字段，与 131 的静态 rawcode 旁路消息恰成 §5 两形态先例；HUD MpText 法力蓝行点亮）、~~格子点亮挂协议扩展~~（✅ **已落（第一百五十四刀）**：`ServerMsg::HeroPanel` 按玩家定向变更才发——桥活体英雄扫描（owner∧is_hero，复活免疫）→ Pump::panels → Match 缓存对拍；HUD 格子以 4CC·lv/4CC 点亮，真图标归美术链）、~~真图标（美术链）~~（✅ **已落（第一百六十六刀——165 被 explode 窗 bc455be 落走，核号顺延）**：HUD 技能/物品格真 BLP 图标——数据源两件：objdata 新 `aart`（AbilityData Art1..4 分级字符串字段，底表 484/799、DotA 影子 2433/4373 带图标；级内缺席回退 1 级）+ 物品 `iico`（**ItemData.slk 没有 art 列**——图标在 `Units\ItemFunc.txt` 段内 Art=（Profile 面，与名字的 ItemStrings 同族；探针：底表 273/273、DotA 1020/1020 全带））；消费面 `w3render/app/icons.rs(新)`——`IconProbe = Arc<dyn Fn(i32,u8)->Option<Texture>>`（LinkProbe 同款宿主注入，w3render 零 MPQ 依赖）+ `IconCache` 懒解记忆化（**miss 也记账**防每帧归档查找）+ HUD 格 `ImageNode` 铺满点亮、文本让位（技能留等级/物品留充能，lv≤1/无充能留空）；抽取在 w3cli art 层 `hud_icon_probe`（GameData 目录 × 图内覆盖 + 游戏级联 ∪ 地图归档——DotA 自定义图标走图内 Imports）；接线 window.rs/render.rs 各 3-5 行（跨收敛窗续批面，用户授权）。**顺手修 154 遗留 B0001**：ability/item 文本查询对四个身份行缺 Without 互斥——彼时窗口特性红从未开窗，本刀冒烟首曝即修。语料锁：AHbz=BTNBlizzard/ANca=PASBTNCleavingAttack（被动前缀族）/rat9=BTNClawsOfAttack + w3cli 真档 e2e（AHbz 解码 64×64、DotA A0BF/I000 解出、等级回退、查无 None）；窗口冒烟 Vulkan 实拍：锚图（BTNStormBolt）铺满 Q 格实证 ImageNode 链 + AInv（图内表真无 Art）诚实回退文本。未学技能的真人位面板只有 innate AInv → 无图标可显属预期；~~DISBTN 禁用态~~（✅ **已落（第一百八十八刀 a2dd366——187 被十真人 17dd419 按提交序取走，铁律 9 勘误）**：未学技能格恒灰——`ability_tint`（lv==0 灰 tint 双向设置，原版「未学恒灰」语义；skill_points 的「+」亮起另列）+ w3cli `disabled_icon_path` 路径双替换数据面（`CommandButtons\BTN`→`CommandButtonsDisabled\DISBTN`，PassiveButtons 族如实 None）+ 真档 e2e（DISBTNBlizzard 级联解出 64×64）；DISBTN 真图优先于灰化的探针接线记余量——`IconProbe` 签名不动防连锁 window.rs）/头像框真图/商店行图标记余量）、小地图点选跳转/拖动平移/ping；~~聊天输入框~~（✅ **已落（2026-11-06，第二百一十一刀）**：真人链第 2 条 UI 半边——crate 级 `chat.rs` 纯状态机（ASCII、≤63B 对齐 `Order::Chat`；Enter 空则关不发）+ `app/chat.rs`（`KeyboardInput` 事件驱动打字、输入行渲染在命令栏上方、发送走 submit 唯一路径、打字吞键盘留鼠标=原版语义）+ `demo_driver` 聊天 stage（无人值守实证打字→`Order::Chat`→通道）；聊天开=`handle_input` 键盘段全吞含 Esc 退场。v1 范围用户确认：只输入+发送（下行广播另刀）、只收 ASCII（中文+IME 另刀）。窗口冒烟被主线程栈溢出破窗挡（HEAD 对照同炸、非本刀——见 PARALLEL 警示行①），状态机由单测 12 件全覆盖，视觉冒烟归破窗刀后补） |
| ③ | 3.11c buff 效果（abuf/ahdu → 世界）+ 3.8 余量（哨岗/显影/宝石） | `w3sim/world/buff.rs`（新）、`w3bridge/spell.rs` | 撞 ① cast、撞 3.4 item | ✅ **3.11c 已落**（2026-11-04，第七十四刀，M5 串行链头兑现）：`world/buff.rs` 域——cast 完成 Effect 相位按**目标**英雄性挑轨挂 `entity.buffs`（BPSE=眩晕白名单硬编码表，按 buff 码分类对 DotA 自定义技能继承免疫）+ 过期 timers 拍 + `BuffEvent` 旁路 vec + 眩晕门控三处（决策 Stand 清 windup/移动总闸/施法拒令）+ 眩晕打断在飞 cast（Endcast 同形）+ buffs 与画像表入世界哈希；wire 新 `BuffProfileWire`/`WorldBuffEvent` 默认空转（ADR-0004）；桥 with_abilities 双轨量化注入 + step 回灌拍（先于 spell dispatch——Effect handler 内 STUNNED 同拍可读）→ `set_world_stunned` → `IsUnitType(STUNNED)` 谓词接真值（classify :102 留言兑现，码 11 MPQ 原文三包铁证锚 corpus）。测试：w3sim 68（buff 七件：双轨/门控/打断/刷新/哈希/双跑）+ e2e 同拍闭环。**假设档**：同码刷新时长、无时长不挂、未识码挂而无门控；**余量**：~~减速/其余效果码~~（✅ **减速已落**（第一百零二刀，提交前核号）：**探针三定案**——① 真图 order=slow 共 36 技（3 基码 + 33 自定义），自定义 buff 码全变（B00P/Bfro…）→ 74 刀「abuf 不变天然免疫」论断对减速不成立，**分类判据改 ability 侧 order==slow**；② 系数源 = AbilityData.slk 字面列 **DataA1..4**（TFT 表；ROC Data11 形不接）——基表 Aslo=0.6 = 移速保留系数（TFT 女妖 -40% 移速铁证）；③ 元数据把 Data 系压平为 field=Data 短码族（sla1/spb1…）无法定位槽位列 → 底表**字面列名直读**（元数据旁路），w3a Data 覆盖不接记档。链路：objdata `move_factors`（防御非正/非有限值）→ jassvm wire 效果元组 4 维 → sim `BuffEffect.move_factor` + `Entity.slow` 态（cast Effect 相位施加、多施加取更深+刷新[假设档]、timers 递减过期、移动拍 ×保留系数折算步长、入哈希）→ 桥 order==slow 门控组装。**假设档**：自定义族 DataA 语义歧义（A0DX 0.2-0.5 像减速量表 vs 基表保留系数口径）挂真机终审；~~攻速减速（DataB）~~（✅ **109 刀已落**（108 被 ⑧ R4.3 落走顺延）：DataB1..4 字面列（DataA 同款旁路）→ `attack_factors`；wire 效果重构为 `BuffEffectWire` 结构 5 字段（type_complexity 钳）；`Entity.slow` 扩三形 (move, attack: Option, remaining)——两系数独立取更深、同拍过期；combat 消费：出手冷却/起手 windup/后摇 ÷ 攻速保留系数（动画整体缩放、与 agi 出生缩放同向复合；防御钳 (0,1]）；哈希同刀补 bits。底表 Aslo DataB=0.25 语料锁；sim 80（windup 10÷0.5=20、BAT 20÷0.5=40）/ bridge e2e 双系数 / dota 13/13）余量。验证：sim 79 / objdata 28+4（Aslo/ACsw 0.6 语料锁）/ bridge 23+12（with_abilities→cast→世界减速态 e2e + 非 slow 门控）/ jassvm 170+30 / dota 12/13（体量锚=磁盘回摆）、其余效果码、aeff 伤害数字、GetUnitAbilityLevel B 码册查询（DotA 哑技能自管不受影响）。3.8 余量（哨岗/显影/宝石）未动——道具消耗品效果走 UnitUseItem 管线另刀 |
| ③ | 3.5 余量：三围→战斗数值换算（StrHitPointBonus 等 misc 键） | `w3sim`（派生属性）+ `w3bridge` | 撞 ③ 的世界实体 | ✅ **全落**（数据 75 刀 6426758：MiscData 八键 + DotA 语料锁；消费 76 刀：桥侧 `attribute_derived` 同点换算——str×19→HP/int×13→MP/AgiDefenseBase+agi×0.14→甲/agi×AgiMove→移速，world definition 与 VM unit_initial_state 共用；apply_misc 第三腿；**w3sim 零改**。Hamg 口径单测 + e2e + dota 12/12 绿）。**regen/攻速键消费已落**（第九十六刀：misc 三键 StrRegenBonus/IntRegenBonus/AgiAttackSpeedBonus → 世界回复拍 `w3sim/world/regen.rs`（timers 后决策前；HP u32 小数余数走 `regen_acc` 累加器、同刀入哈希；死亡/满值不回复）+ 攻速系数 `1+agi×键` 同系数缩放冷却/攻击点/后摇（原版「动画加速」口径假设档）——每秒率 ×TICK 桥侧量化（ADR-0005）；出生三围烘焙，**升级成长落地前攻速/回复不随级变**；UnitData 基础 ureg/umpr 族~~未解析记假设档（非英雄零回复）~~（✅ **第一百三十二刀已闭账**：uhpr/umpr/uhrt 三键入 FIELDS——非英雄基值 0.25/s（hfoo/hrif）、**DotA 古树 etol/unpl 3/s**（终局节奏真实语义）、英雄 mana 基线 0.01/s；regenType=none 清零（hhou 实证）·~~night/blight 时段门未接线按恒开记假设档~~（✅ **第一百六十刀：night 门已落**——`World.night_regen` 侧表（桥 spawn 按 `RegenType::Night` 登记、入哈希、despawn 清位）+ regen 拍夜判门（HP 面；mana 无时段门）；**blight 门记余量**（荒芜台账在桥/服务端，world 无地皮查询面））；英雄回复公式补基线（基值 + 三围率——96 刀漏基线的修正）；w3sim 零改，regen 拍现成消费）。wire 八键（jassvm `AttributeBonusesWire` +3，原版缺省假设档 0.05/0.02/0.05——社区口径）；旧录像检查点再失效（先例隐身位）。验证：w3sim 77 / bridge 21+12 / dota 12/13（体量锚红 = 本地图副本再回摆 3026043 B 磁盘事实，非本刀，归换图者））。**余量**：~~升级成长跟随（派生同步链——96 刀烘焙位的活体化）~~（✅ **已落**（第九十七刀，提交前核号）：`on_hero_stats` 钩三处点火[advance_levels 升级批一次/事件前、Set 三围直写、revive 覆回]→ 桥按**当前**三围覆写目录基值走 `definition` 全链重算（单点事实源，含时序画像同系数重缩放）→ `World::apply_hero_growth` 定义换装 + 当前 HP/MP 随上限差量平移（war3 升级手感：加力当前同涨；缩值钳新上限；死亡不涨——复活全额重套）；VM 读数（MAX_LIFE/MAX_MANA/当前）同拍同步，升级事件 handler 读到的已含本级成长。**顺带闭 revive 缝**：hero 域 `seed` 改建档式——复活不再把三围抹回基值（96 刀前派生位无消费方的潜伏缝）。测试：w3sim 78 / jassvm 170+30（钩/直写/revive 保成长/非英雄不点）/ bridge 22+12（AddHeroXP 一级 e2e：双侧 724/360、冷却 24→23、回复重算）；⚠ dota e2e 因 C 窗 R5 在途破编译暂未跑，其落库后补跑记档） |
| ③ | **M5 DoD 组局**：10 人 + 观察位整局 | 全链路联调 | — | **架构定案 + 首批已落**（2026-11-04）：ADR-0010——脚本世界进 serve 的 World 归属（A 宿主注入 + D 世界共享句柄，w3server 不依赖 w3bridge）；首批 D ✅ 第八十刀（`ScriptedGame::world()` 读面，Rc<RefCell<World>> 共享 + 借用纪律锁，真图 dota 12/12 回归）；**A 首批 ✅** 第八十三刀（21dd41e：`Pump` trait 宿主注入 + `World` → `Arc<Mutex>` + `SyntheticPump` 合成直通，死锁四型实证全修，w3server 37+8 / w3net 16 / 真图 13 全绿）；**组局结构面全通**：D 80 刀 / A 83 刀 / 闭环 85 刀 / **serve --map 87 刀**（35d468f：真图 10 客户端快进整局 serve——tick>4000/两万帧/零硬拒；ScriptedPump + 装载链 + CLI --map）。**DoD 收口 ✅ 全过（2026-11-04）**：~~完整整局（GameOver 可达）联调~~（✅ **第八十八刀**：`dota_full_game_pump_v2_game_over` #[ignore] 长泵——进场链 10 英雄 → AI 全册开拔 → **winner=0 @ 10 分钟游戏时 / 188s 墙钟**；`hero_ai_step` v2 全册驱动（逐槽全部英雄，非每队首个）+ 选择圈兵线混入截断修正（id 序 = 创建序，每队前 5 = 英雄本体））+ **选人流程贯通** ✅ **第八十九刀**（59ba39d + 补 eec9285：`scripted_match_opts(heroes)`——进场链 + `set_hero_ai` 入组装、`ScriptedServeInfo` 回执（世界句柄/英雄 id/entry_tick）；e2e 十客户端连入、夜魇英雄位移 6093~6166 / 槽 8+9 阵亡的真实交战信号、零硬拒；选圈每队前 5 截断对齐 88 刀定案；~~`--heroes` 缺省化~~（✅ 121 刀：CLI serve 缺省 heroes=true——此前 heroes=false 无 AI 永不终局；同刀 --tick-ms/--burst 快进旗，156s 无头整局 + replay 对拍 539 检查点全过 = 99 刀用户故事 CLI 闭环））+ **四件套同局 ✅ 第九十三刀**（10b0546：归属链贯通（spawn owner 落位 + SetUnitOwner native + assign_hero 宿主认领——探针定案脚本世界所有权闸全关根因）→ `serve_map_dod_four_piece_full_game` e2e 166s：**10+2 陪打整局 GameOver over TCP**（12 端 winner 一致 + 败方古树归零）、10 bot 己方英雄 Move 零硬拒（所有权闸放行实证）、延迟 p50 6.2ms shape、同局 .w3r 落盘；两跑同一终局哈希 = serve 侧长程确定性自证。~~余量：真图局 .w3r 精确重放对拍~~（✅ **第九十九刀**：`Setup::ScriptedDota`（tag 3）如实标记——真图局录像此前按 per_team≥5 误标 SingleLane5v5、`play()` 造内置 arena 起点必炸；w3replay 对该形态明确拒收并指路宿主。w3cli `replay --map --game` 脚本重放驱动器（`replay.rs` 域）：组装链重建世界（装载 + config/main + 进场泵与实况同代码路径，起点哈希校验）→ 命令按录像 (player, seq) 经 `Match::submit_seq` 走同一道受理闸重注入 → 逐拍 `Match::tick` → 逐检查点对拍，**tick 基准 = 组装锚 3246 而非 0**。`dod_replay_parity_full_game` #[ignore] e2e（两跑 253s/260s）：TCP 整局落盘 .w3r → 无网络重放 **10 命令 + 519 检查点全过**、终局哈希/winner/tick 三对拍一致（终验局终局 13622，重放侧 131s）——**M5 DoD「录像可回放」在真图局收口**） |

**串行链（不可并行）**：`Order::Cast` → buff 效果 → 三围换算 → 10 人组局。
**真实外部时钟只有两个**：原版游戏探针（cast point/backswing/fade/取整方向）
与 4.3 录像语料（在他机）——代码可以先跑，验收不能。

## 第四批：M6 运营面（依赖 M5 稳定）

| # | 事项 | 状态 |
|---|---|---|
| 4.1 | 断线重连（快照恢复——DotA 时代最大痛点） | ✅ v1 完成（2026-11-04，第五十二刀）：w3net 槽位**按名保留**——Leave 不还池（座随对局烧死，DotA 同构：离线英雄留场不容冒名）、同名重连**原座重挂**走既有 `reset_outbox` 恢复钩子（Welcome 重发 + 强制关键帧 + seq 清零，离线期积压不继承）；异名新人拿不到离线座（防顶替）。真 TCP 集成测试 3 件：同名认座+重连首帧关键帧 / 异名不顶替+原主可回 / 观察位同座。**假设档**：LAN 无鉴权（同名即本人——与现行 Join 同口径）。**客户端半边已补**（2026-11-04，第九十八刀）：w3game `NetBridge` 自动重连——掉线三路发现（`w3net Client::is_open` 读死探针 / 发送失败写死 / `kill_link` 测试缝）→ 同名认座退避重试（`ReconnectPolicy`：250ms×2 顶 4s 默认无限——座位保留到终局，回来就是原座）；断线期命令 stash 补发不丢、重连 ack 归零（防对端重启后「来自未来」）；`LinkStatus`（Online/Reconnecting{attempt}/Abandoned）会话观测面，放弃后桥线程退出、frames 通道关闭；重连成功重发 Welcome + 强制关键帧，`ClientView` 经关键帧自愈零改动。真 TCP 集成 3 件 + 桥单测 3 + w3net is_open 1，重连三件 5 连跑零 flake。**余量收敛**：~~观战延迟窗下的重连带补偿~~（**证伪 + 回归锁**，2026-11-04，第一百一十一刀第二把 a8c6375：探针测试证实现架构已正确——离线观察位留在 observers 集使延迟环持续维护，重连关键帧落环前沿 = live−D 无未来泄漏、首帧关键帧亦验；零语义改动一件回归锁钉死「重连者不越过延迟前沿」不变式）；~~窗口 HUD 链路状态行~~（已随第一百刀 HUD v1 落）；**鉴权令牌已落 → 余量清零**（2026-11-04，第一百一十六刀 7e56f3c）：w3proto `JoinTok`（tag 4：name+16B 令牌，独立变体不动老布局）+ w3net names 台账 (名, Option<令牌>)——认座须令牌逐位相符（None==None 兼容 LAN 无鉴权；不符拒且分账 refused）；w3game 桥自动生成一次性令牌、**重连同令牌**（98 刀重连的座位保护闭环）；顺带闭环 113 刀记档的 `send_orders` 批上限对称缝（>64 发送前拦）。transport 四件 + w3game 重连回归全绿。**4.1（52 服务端 + 98 客户端 + 100 HUD 行 + 111₂ 延迟锁 + 116 令牌）全线收官** |
| 4.2 | 观战延迟流 | ✅ v1 完成（2026-11-04，第四十九刀）：`Match::with_spectator_delay`——观察位**共享流**环形窗、每 tick 投递 tick−D 历史帧（延迟只移时间轴不改内容，双胞胎对拍实证）；中途加入从加入点+D 起看（防信息倒灌）；终局先冲尾窗再发 GameOver（尾部一次性补发为 v1 假设档）；玩家流零影响、proto 零改动；`w3cli serve --spectate-delay <tick>` 挂线。测试 4 件（滞后窗+首关键帧/内容与直播逐字段一致/玩家实况 vs 观察位滞后/终局顺序）。**运行时调节已落**（2026-11-05，第一百二十五刀）：`Match::set_spectator_delay` 三语义——调小下一拍快进补发超额帧（帧序不变）、调大冻结到新窗填满（绝不越过 live−新 D 前沿，与 111 刀重连不变式同源）、调 0 先冲完积压再切直播；w3net `Control` 句柄（`Server::control()`，best-effort 控制通道，不阻塞对局）+ `Ctrl::SetSpectateDelay`，对局中途可调、不重建 Match/不影响玩家流。测试：w3server 三锚（降窗补发逐帧连续/升窗冻结恰 D1−D0 拍/归零冲刷积压）+ 真 TCP 冒烟（切直播后流不断）。**余量**：观战付费墙语义（M6 运营策略）、~~尾部节奏维持~~（✅ **第一百四十刀已落**：终局不再一次性倾倒尾窗——**玩家即时收 GameOver**，观察位转入逐拍放空（`tail_winner` 态，一拍一帧原节拍），环清空的下一拍收 GameOver——「终局消息不早于延迟流最后一帧」不变式保持、观战不跳切结算屏；放空期迟到/重连观察位 = 即时结局（冻结世界关键帧 + GameOver，不回放尾窗防时间倒灌）；D=0/无观察位行为逐位不变。测试：终局顺序锚改穿排泵 + 逐拍节奏恰 D+1 拍 + 迟到者即时结局两锚，w3server 49+8） |
| 4.3 | 6.83d 录像库批量回归（防行为漂移） | **本体 v1 已落**（2026-11-03，第三十六刀）：`w3replay::w3g::parse_timeline`——全块解压 + ReplayData 走读（TimeSlot/命令块包络/聊天/离场/校验/零垫尾），**真语料已寻获并入库**（彼机 Logs + 09Game + LastReplay 共 50+ 局 1.26 录像，`testdata/replays` 两局入库、全量冒烟走通、块节拍 100ms 自洽；**2026-11-04 用户澄清**：`D:/Game/Warcraft III-1.26` 属另一台电脑、刀 36 在彼机执行，`/testdata` 整目录 gitignore——两局语料从未抵达本机，`real_corpus_smoke` 现走缺席跳过分支；本机 war3 为 `testdata/WarcraftIIIFrozenThrone`（1.27.0.52240，无录像），解锁路径见 PARALLEL ⚠ 2026-11-04）。**格式文档三处野外坑实证修正**：0x22 Checksum 长度字段是 u8 恒 4（非 u16）、0x20 Chat 是 {u8 玩家, u16 长}（文档顺序相反）、0x17 LeaveGame 定长 14B + 0x1A..=0x1C 尾记录定长 5B + 末尾零垫尾。**动作长度表已落**（2026-11-04，第四十一刀）：`w3g::actions`——社区 action 文档 v1.01 §2.0 字段清单求和口径（文档头标 0x11..0x14 自相矛盾处按字段和定案，技能五形载荷 14/22/30/38/43）+ `parse_actions`/`walk_actions` 零拷贝走读 + 整局「恰好耗尽」语料锁（**在场即验** + 1.27 replay 目录探针）+ fuzz 靶扩全链（种子补真形命令流、真局在场即换靶）。**语料已抵达 + 表真语料定案**（2026-11-04，第一百零四刀）：两局真 1.26 已落 `testdata/replays`（NEVERMORE 49 万字节 / 愤怒小仙儿 3.6MB）——首跑即点名 0x6B（41 刀假设档首次被真局撞上）；探针三轮定案 **0x6B = 3×cstr + 4 字节值**（gamecache 同步记录——与 ADR-0009 决策 5 SyncStored 宿主同步流量对上；社区「2 字节长度前缀」说被证伪、首层 "U"/"A" 短串长度巧合假阳性亦记档）；`real_corpus_actions` **真语料首次全绿**：双局 11967 / 103706 动作逐块恰好耗尽（0x6B×276/×2747），其余 id 全部与 41 刀表吻合——长度表就此从假设档升真值档。**fuzz 深跑实抓 no-panic 破口已修**（2026-11-04，第一百零七刀）：MULT=20 真局变异体照亮 36 刀 timeline 缺口——TimeSlot 段端未钳流内（末块恰排满越界段时 Ok 带回越界 span，walk_actions 切片 panic；Chat 分支有同款校验而 TimeSlot 漏）；修复 + 合成流回归锁 + 深跑复跑绿——104 刀解锁深路径后守门首夜即抓，fuzz 机制价值实证。**驱动器 v1 已落**（2026-11-04，第一百一十刀）：w3replay `SelectionTracker`（逐玩家选区状态机——RTS 录像命令不带执行单位，归因到选区首个单位）+ **83 刀数值表字节序勘误**（ItemID 族 = `0x000D_NNNN` 非 `0x0D00_NNNN`——真局直方图铁证，16 位码口径顺带容纳 0x0208/0x022E 长尾）+ `w3cli/tests/w3g_driver.rs` #[ignore] e2e：真局命令流 → 归因 → 主单位（众数=英雄）重映射 → `submit_seq` 受理闸喂 6.83d 组装世界——**实测翻译 4169/接受 2509（60%）**，拒绝分解全合理语义（死亡期令/复活换 id/迷雾闸 31），**双跑同哈希 = 自回归基线落地**。v1 假设档（选区首单位/玩家字节 1 基/众数=英雄/目标仅十英雄内/技能 level=1/AI 并存）逐条记档于测试头。**4.3 三件（36 走读 + 41/104 长度表 + 110 驱动器）至此 v1 齐**；**批量回归 v1 已落**（2026-11-04，第一百一十九刀 6e244f1）：驱动扩**双局 10min 窗**（语料全驱动，上限 2 局控墙钟）+ **解析侧计数锁**（translated/unmapped/unsupported 四计数纯 w3g 解析面，精确锁值即管线回归锚——语料在场即锁/缺席跳过）；接受率/哈希有意不锁（sim 演进即漂移），逐局打印供跨刀人工比对。实测：NEVERMORE 闪电局（命令 5min 耗尽，翻译 4169/接受 2509）、愤怒小仙儿（11793/4887），双局双跑一致、两轮哈希逐位同。余量：对象 id 全量重映射（小兵/塔，110 探针测得窗内上限 ~2%）、物品槽族翻译、长尾 16 位码表、整局窗口、语料库扩容后的批量跑 |
| 4.4 | desync 工具 | **v1 已落**（2026-11-04，第五十五刀）：`w3replay::desync` + `w3cli desync <a> <b>`——双 W3RP 录像对拍（可比性预检 → 命令流逐条 → 检查点 → 前缀截断形），首个差异命令/首个哈希分叉钉到 tick；一致 = 零退出可当门禁。与单录像回放（`w3cli replay`）互补：录像 vs 录像（两服/两版本/干预前后）。**w3g 入对拍已落**（2026-11-05，第一百二十八刀，4.3 三件解锁后）：`diff_w3g`——原版 .w3g 命令流逐条对拍（可比性预检：版本/build/初始化种子/槽数——种子=房主运行毫秒，同局必同值；首个动作差异钉到 全局流序/玩家/时刻/动作 id+载荷快照；单侧独有玩家/命令流先尽形；聊天流仅信息位）；`w3cli desync` 按扩展名分派（.w3r 旧径零改动）。测试八锚（自差分/载荷篡改钉位/单侧多命令/玩家缺席/种子不可比/时刻漂移/坏文件拒收/真语料在场即自差分——本机语料缺席走跳过分支）+ CLI 双冒烟（同内容零退出/篡改钉位非零退出）。余量：同局双录语料实拍（两客户端各存一份——语料库扩容后补） |
| 4.5 | 一台多局/大厅 | **P1-a 已落**（2026-11-05，第一百四十八刀：w3net `intapi` 模块（feature 门控）——`GET /health` 存活/在管数 + `POST /sessions` 分配面（serde 请求回执 + AllocHook 回调注入 + **session_id 幂等台账**——重放回存档地址，组装侧零重入）；oneshot 五测（往返全字段/幂等单回调/失败映射状态码/坏 JSON 400/超时缺省 120s）。**落点勘误**：架构 §8 写 w3server，依赖方向 w3net→w3server 单向、组装 Match 必须住 w3net。后续：**P1-b ✅ 已落**（第一百五十刀：`POST /join` 房间令牌交换——jsonwebtoken HS256 本地验签零回调（RS256 公钥部署档记余量），claims{match_id,user_id,slot,exp} 对台账 roster，401/404/409 三态 + 回 cmd_addr 直连；TCP 侧直接带 JWT 认座归 P1-d）、**P1-c ✅ 已落**（第一百五十一刀：intapi/reporter——MatchReport/Heartbeat serde + Reporter 客户端：`POST /internal/matches/{id}/result` 有界指数退避（5 次 200ms×2ⁿ，5xx/网络错才重试、4xx 立断）+ 幂等（200-already 算成功）+ 心跳单发；**内网 HMAC-SHA256 签名头**（reqwest/hmac/sha2 feature 门控，mTLS 部署档记余量）；测试内起真 axum mock lobby 五件——验签/幂等/重试后成功/耗尽/错签 401 立断）、**P1-d1 ✅ 已落**（第一百五十六刀：w3net 终局观察面 `Server::with_on_over`（OverInfo{winner,tick,hash}，sim loop winner 首现一次性回调——**踩死 83 刀死锁四型①**：`if let` scrutinee 的 world() 守卫活到体内、体内再取锁自锁，拆语句修复）+ `intapi/host.rs` 宿主编排 `spawn_session`（bind 动态端口 → 回 cmd_addr → with_sim/with_replay_dir/with_on_over——终局→MatchReport[winner 队 outcome 映射]→Reporter 独立线程异步上报；装配与运行全在专属 current_thread 线程，地址经 std channel 回传，对调用方上下文无要求）。测试：终局态 Match（bots Push/Passive 预驱动——**工厂内断言踩坑记档**：bot 瞬态拒绝令 factory 在 sim 线程 panic 静默无终局，改忽略瞬态锁胜者）→ mock lobby 收报（winner/tick/哈希/签名头/幂等重放）+ 无 lobby 本地局零上报；intapi 16 + transport 22 绿）、**P1-d2a ✅ 已落**（第一百六十刀：**名册定槽 + 进房窗缺席上报**——`Server::with_roster`（lobby 名单定「槽位→名」：进房按名对槽/名册外拒/槽被占拒，先到先得废止——名册空保持旧行为）、`with_join_timeout`（到期未入册 → `on_absent(missing)` 一次回调，全齐静默）、`Reporter::absent` → `POST /internal/matches/{id}/absent`，host 从 AllocRequest 直传名单与窗口；真 TCP 三测：逆序入房仍按名单落槽+名册外拒/到期报 [0,5]/全齐零回调）、**P1-d2b ✅ 已落**（第一百六十一刀：`w3cli intapi` 子命令（feature `intapi`）——lobby 分配 → `host::spawn_session` 起对局（真图脚本组装 / builtin 3v3；真图工厂启动预检）→ 名册定槽进房 → 终局战报/缺席经 `Reporter` 回 lobby；`serve_blocking_notify`（动态端口回传）；e2e 以裸 TCP 模拟 curl：/health → POST /sessions 建房拿 cmd_addr → 双端按名册落槽（甲→5/乙→0）→ 名册外拒 → 快照下行 → 台账 1 局。**P1 五件全齐**，架构验收「手动 curl 建房打通一局」自动化等价落地）。**架构设计定稿**：[platform-architecture.md](platform-architecture.md)——Python(FastAPI/MySQL/Redis) 平台层 + Rust 对局层双系统拆分，数据面直连不穿网关、w3sim 零改动，P1–P5 分阶段） |

---

## 依赖关系与节奏

```
第一批（收官 M4）──→ 第二批（VM 剩余域，可独立小步）
                          │
                          ▼
              3.1 对象数据接线 ──→ 3.2 战斗 / 3.3 技能 / 3.6 减免表
                    │                    │
                    ▼                    ▼
              3.4 物品 / 3.5 英雄循环 / 3.7 寻路挤压 / 3.8 迷雾
                    │
                    ▼
              3.9 客户端壳 ──→ M5 DoD ──→ 第四批（M6 运营面）
```

- 第一、二批各条**相互独立**，可按调用密度/手感自由排序，延续一刀一提交。
- 第三批必须先做 3.1；其余可并行排期。
- **M5 收口按「并行波次」推进**（表见上）：① 四窗互不相交——`Order::Cast`
  独占宽刀 + objdata 余量 + w3net flake + 4.3 驱动；② 等 ① 交出
  `entity.rs`/`session/*` 再开（2.6 server 腿 / 3.7v2 / 客户端 UI）；
  ③ 串行链 buff → 三围换算 → 10 人组局。**窗口上限建议 4–5**：
  今日三窗已产生 5 次刀号撞车 + 1 次代码文件误卷（d700b5c 记档），
  第 5 窗起的边际收益被「等缝 + 核号 + flake 归因」吃掉。
- 横切关注（每批顺手盯）：性能预算（tick < 25ms 单核——真图 e2e 的 wall 时间
  即第一手信号）、泄漏测试保持绿、§4.1 体量门禁（**豁免表已清零**：39/42/43/44 刀
  连拆 w3render/w3proto/w3jass/w3replay 八个超限文件——纯重构零语义；2026-11-05
  **第一百二十三刀**收口 119 刀推破的两处——`w3jassvm/interp/sim.rs` 按职责拆
  wire/backend/native/hooks/api、`w3bridge/game/tests.rs` 按测试域拆七文件，
  `file_size_limit` 转绿）、fuzz（解析器 + w3proto；
  **v1 已落地**：`w3fuzz` crate——库内确定性变异手柄，无 cargo-fuzz 依赖，
  见第三十二刀；w3g 靶可扩真语料种子——`testdata/replays` 曾两局入库，
  **2026-11-04 起本机缺席**（语料在他机、/testdata gitignore 未同步，见 PARALLEL ⚠；
  **2026-11-06 复核仍缺席**——w3g 长尾码表刀因此顺延）。
  **A1 压缩面直靶已入册（第一百八十四刀，2026-11-06）**：huffman/adpcm/
  masked 全路由合成结构种子变异（ DataType 九表×五本体/双声道流头/八掩码
  含 0x41/0x81 组合；expected 有界 ≤4096 防巨额分配）——**入靶首跑即抓真
  bug**：adpcm 流头 BitShift（裸字节 0..=255）直达 `>>` 移位量、≥32 debug
  panic（107 刀先例复现），修为显式 Corrupt + 回归锁；MULT=20 深跑绿。
  真压缩扇区种子待块表/扇区检索面公开后升级（记余量）。
- **并行轨道⑧（美术 / 3D 渲染）**：计划见 [ART3D.md](ART3D.md)。
  `w3render` 只依赖 proto+formats，与 M5 文件面不相交——R0–R5 **已落**
  （真图 `w3cli map render3d` 出带森林的斜视 PNG；`w3cli render --3d` 出真模型
  单位的 3D 战场帧：地形贴图 + 圆影 + Stand/Walk/Attack/Cast 按动作码切换）。
  R4.6 起水面也用真帧序列（`Water.slk` 45 帧、深度→透明度两段线性）；
  R5.3 起岸线有白浪（`Water.slk` 的 `shoreDir` 三模型按水陆边界自动摆开，
  DotA 747 段：直线 503 / 内角 130 / 外角 114；顺带把 `PARTICLE_BASE_SIZE`
  16→1——268 个模型的量纲检验，粒子原来大了 16 倍）。
  R5.4 起水色按 `Water.slk` 的**四色 × 贴图 × 地图染色**合成（RGB 是贴图乘子、
  A 是不透明度，阈值 10/64/72 世界单位）；`.w3i` 的 `waterRgba` 是 **BGRA** 且受
  `flags` bit16 开关控制（40 张官方战役图佐证，见 ART3D §R5.4）。
  §5 三处契约全落（`EntityState` 动作码/朝向 21 B、`w3objdata` 的 `umdl`、
  实体 rawcode——第一百三十一刀：`ServerMsg::EntityTypes` 首见/关键帧前
  下行一次、增量帧零字节，`ClientView.rawcode(id)` 即渲染端选型键）。
  **R3 收口 + 消费闭环 ✅（第一百四十四刀）**：`render --3d --map` 真图局
  （组装链 + 观察位 + 惰性装载）逐英雄选模型——e2e 互异 rawcode 上画 29 /
  typed 154 档，视觉复核帧中央英雄贴地。十个英雄自此不一样。
  验收走无头出图（`cargo test -p w3assets`），不占 M5 的客户端 DoD 路径。
  **R5.7 起材质层旗标生效（第一百八十二刀）**：`Unshaded`(0x1)/`Unfogged`(0x20)
  补常量、`NoDepthTest`(0x40)/`NoDepthWrite`(0x80) 接上绘制路径——四档语料
  3381 模型 / 8417 层里 Unshaded **3130 层（37%）此前一律被光照压暗**、
  Unfogged 926、NoDepthTest 92（天空球 `BlizzardSky`/复活法阵 `Resurrectcaster`）、
  NoDepthWrite 78（`Waterfall`/`CircleOfPower`）；`Target::triangle` 六散参收成
  `LayerState`，肖像图与地形摆放两条路径同口径，`Default` 保持旧行为逐位等价。
