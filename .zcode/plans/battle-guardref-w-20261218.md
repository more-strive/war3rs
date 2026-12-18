# BATTLE-GUARDREF-W 任务记录（2026-12-18·BATTLE-GTLNOTE-W 同会话第 1 次续棒·升行为级）

## 身份与开工对账

- 窗口：war3rs battle 线写码窗（ZCode 派工体系，GLM-5.3-Flash）。续棒令面路由＝R529 节沿留⑤「FUN_6f6608c0 域产品收敛＝guard.rs 承载精化＋R525 净效果面处置」（E-0278·明言归写码窗）。
- 开工 fetch：初 fetch TLS 瞬态失败；本地 HEAD 2b869125（=origin/main 快照）→班中 CARRY6 窗同目录落库 e5329cc3（battle 台账 R537·零 crates 零 guard/selection 面）叠顶＝现 HEAD=e5329cc3。**R537 已被占**＝本刀取 **R538**（现读零占）。
- 基准哈希：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 动前实跑一致（python hashlib 直读，路径不入命令位）。
- 工作树他窗在途：仅 `evidence/parsers/probe_render_sdb2_ev.py` 一件 ??（RENDER-SDB2-EV 域）＝零触碰零卷入；**无 guard.rs/selection 域 M 件＝不让位**（避雷清单②条件未触发）。
- 查库先行：guard.rs/ability_flags_20/flags_20/6f6608c0 全 crates 检索＝本面（承载精化＋净效果处置）零在档未消费（R537 沿留⑨「R529 沿留②–⑤原样」＝⑤仍开·R529 原文明言「收敛处置归后续写码窗」）。

## 目标

消费 e0278.md R529 增补注记（BATTLE-CARRYCHK-EV 勘正笔）定谳①②③④＋R525 勘正退役面：

1. **Part 1·guard.rs ability_flags_20 承载读法精化**（注记/doc 级＋行为零改）：键控表条目域＝订单记录＝CAbility 族实例（FUN_6f044150 返回＝[脚本体+0x54]）；旗 bit1 语义（写站钉值逐条转写）；「选区掩码走查」旧命名源勘正（selection 误读链）；同链 units.rs/tick_exec.rs 措辞精化。
2. **Part 2·R525「净效果置位」产品面处置**：引擎创建链尾站 FUN_6f6608c0(unit,1) 走订单记录链＝CUnit 构造句柄对 −1/−1→掩码 −1→链关 je＝零写站 no-op（定谳④）——产品创建期供给不再以「引擎创建漏斗等价」名义承载，重述为**产品显式缺省供给**（非引擎等价声明；单位可点选＝引擎可观察事实；真供给机制＝R529 沿留⑤未取证，供给源换装归其取证窗）。置位行为与 flags_5c 门沿守（创建期恒 0＝惰性）＝用户面（点选/开局选集）零回退。

## 证据 ID 与依赖

- E-0278 增补注记（R529 BATTLE-CARRYCHK-EV 勘正笔）定谳①②③④⑤＋旧承载评价＋边界（e0278.md「## 注记（2026-12-18 BATTLE-CARRYCHK-EV 取证窗…）」节）。
- R525 落码面（MOUSE-SELECT-W b9db7b9b）：UnitRecord.flags_20＋create_unit_world 净效果置位＋pick.rs 可选门。
- E-0328 §2.1（SelectUnit 可选旗门）／E-0250 事实J（CAbilityMove RTTI）/E-0264+E-0259（bit0 IsUnitHidden）。
- 零新 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 证据契约（写码前落；钉值逐条取自 e0278 R529 定谳机器读数）

1. **钉值①（写站·订单记录域）**：`or dword ptr [esi+0x20],2` @0x6f6608ee（字节 `83 4e 20 02`）；flag=0 支 `and ~2` @0x6f660936；基址 esi＝FUN_6f044150 返回＝[脚本体+0x54]＝订单记录＝CAbility 族实例（RTTI `.?AVCAbilityMove@@`＝e0250 事实J join）＝非单位本体字段（定谳①②b/c：与单位可选旗域无机器 join）。
2. **钉值②（链关）**：条目掩码对 `[脚本体+0x1dc]&[+0x1e0]`→cmp −1 双出口 je（0x6f6608d8/db／0x6f660919/1c）；条目自身 {+0x24,+0x28} 兼下一句柄对；vt+0xc8/c4 通知＝沿留。
3. **钉值③（单位可选旗域独立维持）**：读方＝SelectUnit 0x6f1f3d10 `test byte ptr [esi+0x20],2` @0x6f1f3d6e（FUN_6f1d1550 返回记录域）；写方＝SetSelectable FUN_6f67a8c0（CUnit vt slot40 直写·E8/E9=0）＝定谳③。
4. **钉值④（创建链 no-op）**：FUN_6f88e130 尾段 `push 1; call FUN_6f6608c0(unit,1)`（0x6f88e1e0=6a 01／0x6f88e1e2 E8）→CUnit ctor 句柄对 −1/−1（0x6f643998/0x6f6439a2）→掩码 −1→链关 je 出口＝解析体零调用零写站＝**引擎创建链不置可选旗**（定谳④）＝R525「净效果置位＝引擎等价」主张退役。
5. **验收输入/预期**：
   - 行为零改：ability_flags_20 键控表承载语义/写站序列/门序零改动（Part 1 纯 doc）；创建期供给置位与门沿守（Part 2 重述不改行为）。
   - `cargo check -p war3` EXIT=0。
   - guard 同域定向套件 `battle_recycle_guard_e0278` 全绿（行为面零改兜底）。
   - selection 域回归：`dota_initial_selection_e0328`＋`dota_tavern_select_e0328`＋`world_pick_projection_e0335` 全绿（创建期供给行为沿守兜底）。
   - 触及件 rustfmt --check 幂等。

## 实现范围（文件边界＝crates/war3 guard/selection 域＋共享档本窗行）

1. `crates/war3/src/script_runtime/tick_exec/native/units/guard.rs`：三处 doc/注释精化（承载域＝订单记录·写站钉值·命名勘正）。
2. `crates/war3/src/script_runtime/tick_exec/native/units.rs`：ABILITY_FLAG20_SELECT 常量 doc＋GuardFlagsWalkRecord doc 精化（[能力+0x3c]→[订单记录+0x3c]）。
3. `crates/war3/src/script_runtime/tick_exec.rs`：guard_flags_walks 字段 doc 一行精化。
4. `crates/war3/src/script_runtime/tick_exec/records.rs`：flags_20 与 ability_flags_20 两字段 doc 重写（R529 定谳①②③④逐条对齐·退役主张清除）。
5. `crates/war3/src/script_runtime/tick_exec/state.rs`：create_unit_world 创建期供给块注释重述（定谳④对齐＝产品显式缺省承载）。
6. `crates/war3/src/world_entry/pick.rs`：可选门/供给锚 doc 精化。
7. `crates/war3/src/bin/game_client/world_build.rs`：开局选集测试注释两处措辞精化。
8. `crates/war3/tests/dota_initial_selection_e0328.rs`＋`dota_tavern_select_e0328.rs`：缺口 C doc 段重述（R529 勘正后叙事）。
9. 共享档：`docs/evidence/e0278.md` 消费回执注记节＋`docs/EVIDENCE.md` E-0278 行开发列（迁最旧段入 e0278「索引行迁移」节后加 GUARDREF token·守列字数）＋台账 R538 节＋`docs/tracks/tr-battle.md` 前沿行置顶。

范围外（零触碰）：guard.rs 行为逻辑（键控表写站序列/门序/记录结构）；flags_20 置位行为与门；flags.rs/nullctx/table/player AI 域；TRACKS.md 总览行；他窗在途件。

## 验证结果（实际输出）

1. rustfmt：触及九件 `--edition 2021 --check`——八件 OK 幂等；`tick_exec.rs` DIFF＝**HEAD 既有偏差**（purchase mod 排序，hunk 在 147/156/182/192 行＝DOTA-PURCHASE-W 时代存量），本刀编辑段（725 行）不在 diff 内＝本刀段格式干净，照先例登记不代修。
2. cargo check：`cargo check -p war3` → Finished dev profile in 7.48s，EXIT=0（增量零整库重编）。
3. 定向四套件（guard/selection 域，后台实跑）：`battle_recycle_guard_e0278` **13/13**＋`dota_initial_selection_e0328` **4/4**＋`dota_tavern_select_e0328` **5/5**＋`world_pick_projection_e0335` **3/3**＝25/25 全绿 EXIT=0（日志 .local/battle-gtlnote-w/guardref_suites.log）＝Part1 行为零改＋Part2 供给沿守双兜底成立，用户面（点选/开局选集）零回退。
4. evidence_index_format：`cargo test --workspace --test evidence_index_format` → **5 passed; 1 failed**＝唯一红 `E-0264 开发列整格 119 字超 100`＝HEAD 既存红与本刀无关（28e52203/fdd7bf53/d4723596/8eeb82d4/b9db7b9b 五窗同判例连续移交·归其域窗零代修）；本刀 E-0278 行=单段上限套件（全行遍历）通过＋整格以同式机械复刻核 **75≤100**（补丁脚本断言：整格 75·三段 14/30/29 全≤45·CR 守恒 397；最旧段「落码待验（25 臂+审计 116/0；TypedUnitCount w36）」按索引瘦身二迁 e0278.md「索引行迁移」节【开发列·】行）。日志 .local/battle-gtlnote-w/eif_r538.log。
5. 全量未跑（多窗口令）。

## 未决项

- 可选旗 bit1 运行期真供给（类型表装载期／运行期 slot40 触发语境）＝R529 定谳⑤沿留，归取证窗；供给源换装（产品缺省→引擎等价源）待其闭合后随域消费。
- CAbility+0x20 bit1 语义名＝R529 边界沿留未定名；订单记录 {+0x24,+0x28} 语义分层＝沿留。
- R537（CARRY6）沿留①–⑨承原样（ctor callee 四名/0x89f 域/AI 带四体等）＝归取证窗。
- 全量未跑（多窗口令）。
