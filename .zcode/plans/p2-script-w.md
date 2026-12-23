# P2-SCRIPT-W＝world_entry_script_e0231 两例前存失败独立裁决与修复（2026-12-23）

任务书直派：修复「世界入口脚本套件的两处失败」（.zcode/plans/natural-map-start-chain-20261223.md
登记的 world_entry_script_e0231 8/10 前存失败）。主写
`crates/war3/tests/world_entry_script_e0231.rs`；产品文件（entity_store.rs、
world_entry、脚本编译器、war3_game、HUD）只读。零新 REA job、零 War3.exe
启动/attach、零运行期探针、零视觉判读。

## 基准身份（开工实测 Get-FileHash SHA256，与 docs/EVIDENCE.md 基准身份表比对）

- War3.exe `487622DFEE2DCDB994FA71EA590E60BD165B6183164DEDE8DACC2F8C7EE5E0F2`＝在档一致。
- Game.dll `E04D1716603C075EB0C8E1E21CF1093A664ADC5249EFAB396BFA08D7B09D0C3A`＝在档一致。
- 本窗不触 DotA v6.83d.w3x（未用，免核）。

## 复现（开工实测）

`cargo test -p war3 --test world_entry_script_e0231 -- script_selection_reaches_hud_from_the_correct_store_and_player bin_script_lane_double_run --nocapture --test-threads=1`：

1. `script_selection_reaches_hud_from_the_correct_store_and_player`：line 465
   `assert_eq!(first.entity, other)` 红＝`EntityId(2147483648)` vs `EntityId(0)`。
2. `bin_script_lane_double_run`：缺行 `words=45222`，bin 实跑
   `script: lane=installed words=46870 symbols=2241 notes=670`（symbols/notes
   与旧钉全同，唯 words +1648）。其余钉行（<init>/config/main ok code=1、
   fires=0、game_ticks_pumped=15、sess=WaitWorld、playable=false）全部在。

## 例 1 裁决：产品 ID 域分离（正确产品面）× 测试仍锚「跨仓同号」旧构造

- 根因：26a5e633b（2026-12-17 DOTA-TAVERN-MENU-RETURN-W）引入
  `EntityStore::for_script_units()`（id_base=1<<31·index_of 统一换算）＝脚本单位
  与地图预放置实例共用场景选集而**不相交产品 ID**（crates/war3/src/entity_store.rs:154）。
  84722c835（选集同步刀）写的本测试靠 `EntityStore::new()` 仓与脚本仓**双双 0 基
  撞号**构造「跨仓误取可见性」；ID 域分离后脚本仓首实体=2147483648、普通仓首实体=0，
  旧断言 `first.entity == other` 结构性失效。产品面正确（任务书：不可为造同号恢复
  产品 ID 冲突），改测试。
- 新构造（等价覆盖不删）：
  - 域钉值：`first.entity==1<<31`（for_script_units 基+局部序号 0）、
    `second.entity==(1<<31)+1`、`other==0`（普通仓 0 基）——**同一局部序号 0
    在两域指向不同实体**（负例：`assert_ne!`）。
  - HUD 查找次序双向钉值（world_data 解析序：placed 仓先→miss 落脚本活性集；
    `selection_from_script` 只查脚本）：①克隆快照 selection 改 `[other]`（placed
    域 id 0）→placed 路径解析（obj_id=u901、unit=None、vitals=None）；
    ②真选集（脚本域 id）→带 decoy 仍落脚本路径（obj_id=u001、unit=Some(first)、
    vitals 在场）——任何「按局部序号误投影进普通仓」的跨仓误取都会命中 u901
    （owner 0/handle 101/无 vitals 面）而被 owner/obj_id/vitals 断言抓住。
  - 换选差分改走真实两域实体：`diff_world(placed_data → selected)`＝
    removed=[other]、added=[first.entity]（placed 域 0 → 脚本域 1<<31 的真换选，
    比旧「同号换解析域」更强）。
  - 其余流程全保：加选拒（可选旗缺省 0）保留宿主选集、错玩家注入
    `select_unit(0, …)` 与终局槽位断言（selected_units(0)==[second.handle]、
    selected_units(1) 空＝ClearSelection 只清本地玩家槽）、计时回调换选、
    生命更新 selected_vitals_changed、RemoveUnit 清选、清选负例。

## 例 2 裁决：252e43467 K⑥ 实参转换扩面漏更本测试 words 钉

- 根因：252e43467（2026-12-17「接通悬崖主体、HUD 上栏与 JASS 实参转换」）把
  E-0211 增补K⑥ 的 real←int 转换从赋值入口扩到**调用实参入口**——callee 形参
  real 且实参非可折叠字面量（或 Slot0）时发射原位 `0x17`（NodeCast，
  FUN_6f7e9510）＋每条 2 字（emit=op 字+imm 字）。该窗更新了
  game_client_script.rs 同源钉（69588→71758=+2170=1085×2、70658→72986=+2328=
  1164×2）但漏更本测试 `words=45222`。symbols=2241/notes=670 不变＝函数/记录面
  零变化，与「纯发射增指令」一致。
- words 变更来源穷举（b93351948..HEAD 触及编译器仅 3 笔）：
  1. e48f76ebf：alloc 256 位图耗尽结构化拒（本语料编译成功＝未触，字数中性）＋
     顶层 `constant function` 跳过——本语料（war3.mpq scripts\ 被覆盖份
     common.j/blizzard.j＋Booty Bay war3map.j）`constant function` 出现数由探针
     机械数（预期 0；非 0 即另立基差）；
  2. dc74e6b8f：compiler 拆三子模块纯搬家（探针以「旧编译器在同语料现编译
     ==45222」直证零字数漂移）；
  3. 252e43467：唯一发射变更（0x17 实参转换）。
- 预期推导（非抄 stdout）：`expected = 45222（b93351948 K⑥ 钉）+ 2 × N`，
  N＝本语料新编译流中 0x17 指令数（旧编译器 0x17 发射位=0——旧档 grep 实证）。
  探针复刻 bin 精确语料（boot::load_script_unit(war3.mpq+地图档) 同一装载核）
  双编译器对拍，读数见下节。
- 保留面：两次独立启动逐字节一致、全部钉行、语料门不变；规模检查不删。

## 探针读数（crates/war3/tests/p2sw_words_probe.rs 临时件，跑后已删）

探针复刻 bin 精确语料（`boot::load_script_unit(war3.mpq+BootyBay.w3m)` 同一装载
核）＋双编译器对拍（现编译器 vs `git show b93351948:` 提取件，两模块均
`#[path]` 零依赖自持）：

- `chain_hash=0x7f53602d`＝§6 冒烟钉值同值（语料身份未变）。
- 语料字节：common=113,082／blizzard=296,643／map=21,075；`constant function`
  语料出现数=0（e48f76ebf 对本语料字数中性实证）。
- 旧编译器同语料现编译=45222（b93351948 K⑥ 钉基直证）／0x17 计数=0（旧档
  grep＋直方图双证：调用实参位旧编译器零 0x17）。
- 新编译器=46870 words；操作码直方图差**仅两族**：`0x17: 0→826`（252e43467
  实参位转换，每条 2 字=+1652）、`0x25: 94→92`（两处负整字面量 real 实参改走
  K⑥ `parse_rhs_expr(Some(KIND_REAL))` 折叠：旧形 0x0c(b=4)+0x25 两条→单条
  0x0c(b=5)，每处 −2 字=−4；首个分歧指令下标 5588＝0x0c b=4→b=5 直观印证）。
- symbols 2241=2241／notes 670=670（新旧全同＝函数/记录面零变化）。
- 全账：**46870 = 45222 + 2×826 − 2×2**（断言链绿：直方图差恰两族＋0x17 增量
  恰 826＋0x25 减量恰 2＋总账恒等）。

## 修复面（crates/war3/tests/world_entry_script_e0231.rs 单件）

1. `script_selection_reaches_hud_from_the_correct_store_and_player`：
   - ID 域分离钉值替换旧「跨仓同号」断言（first=1<<31／second=(1<<31)+1／
     other=0／assert_ne 同局部序号异实体）；
   - HUD 查找次序双向钉值：克隆快照 selection=[other]（placed 域）走 placed
     路径（obj_id=u901/unit=None/vitals=None）；脚本域 id 带 decoy 落脚本路径
     （obj_id=u001/unit=Some/vitals 在场）；
   - 加选拒负例改经 SetSelectable 产品面显式置 false（R525 创建期供给后缺省
     可选＝引擎创建链尾站 FUN_6f6608c0 R529 定谳④零写站 no-op·产品显式缺省
     承载；旧「缺省 0 被拒」面已退役），拒后恢复 true＋slot 0 错玩家注入×
     choose_first 主流程全保；
   - 换选差分改走真实两域实体（removed=[other]/added=[first.entity]）。
2. `bin_script_lane_double_run`：words 钉 45222→46870＋推导注记（双跑逐字节
   一致/其余钉行/规模检查全保）。

## 验证结果（本机实测；多窗口令＝全量未跑）

环境：`TEMP=TMP=D:\code\GameCode\war3rs\.local\p2-script-w\tmp`（反斜杠形子目
录）；cargo `/d/c-migrated/cargo/bin/cargo`；`WAR3_REQUIRE_DOTA_CORPUS="1"`。

- `cargo test -p war3 --test world_entry_script_e0231 -- --test-threads=1`：
  **10/10**（0 failed/0 ignored；含两修复例＋其余 8 例零回归）。
- `cargo test -p war3 --test world_entry_e0231`：10/10；
  `--test chain_live_e0231`：10/10；`--test game_client_script`：7/7（含
  生效链 71758/Plunder 72986 同源钉全绿）；`--test jass_compiler_e0211`：43/43。
- `cargo check -p war3 --test world_entry_script_e0231`：Finished 零错误。
- `rustfmt --edition 2021 --check` 触及单件：CLEAN。
- 探针断言链全绿（读数见上节）后临时件已删。
- **全量未跑（多窗口令 2026-12-05）**。

## 未决项 / 下一步

1. 本窗零产品码改动——两例均为测试面锚更新（例 1 产品 ID 域分离/R525 可选旗
   创建期供给为**正确产品面**；例 2 为 252e43467 漏更钉值）。若后续证据推翻
   R529 定谳④（创建链 no-op）或 for_script_units 域分离，本测试随面重锚。
2. E-0211 增补K⑥ 实参位转换的 **0x25 折叠面**（负整字面量 real 实参走
   parse_rhs_expr 折叠）未单独立证——本窗由直方图差＋首个分歧指令机械对拍
   承载；如需逐指令级对账归 252e43467/编译器属主窗。
3. natural-map-start-chain-20261223.md 未决项 6（两前存失败归属处理）就此
   闭合；其余 5 项（事件生产端/register_tick_handlers 极性/槽位注入/
   WorldStartHost 读值源/stopmap TriggerJournalOp 复核）沿留原样。

