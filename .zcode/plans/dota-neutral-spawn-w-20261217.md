# 2026-12-17 DOTA-NEUTRAL-SPAWN-W 任务记录（DOTA-TRIG-W 续棒②）：野怪刷新与营地世界态链

## 目标

`docs/DOTA_STATUS.md` §7 顺序 5「验证地图玩法」首件＝§5 行「野怪刷新、追击、脱战、
回营、拉野、叠野」（待验证）的**世界态侧**三子项：营地查询、刷新时刻、单位生成。
零产品代码改动；AI 驱动行为面不取（E-0330 G 系沿留归 AI 线）；三路出兵/防御塔/
spell/e0213/audio/render 面不取（续棒令避让）。

## 对账

- 续棒开工 `git fetch` 后现顶＝origin/main＝94b9e2a8（上一刀 e762aae6 在库；
  CASTSHOP-W/TAIL442-EV 已落）。盘面 M 件（battle 台账/e0211/e0310/tr-battle）＝
  TAIL 续棒窗在途、`dota_lane_probe_tmp.rs`＝他窗件——零触碰。
- 本刀文件面：新套件 `crates/war3/tests/dota_neutral_spawn_e0330.rs`＋任务记录
  ＋DOTA_STATUS §5/§8＋e0330.md 消费注记（BLOBFILE）。
- 基准哈希沿用开工核（Game.dll e04d1716…／War3.exe 487622df…／DotA f7bbaad8…；
  套件语料门同钉）。

## 证据 ID（查库先行，零新取证零 REA job）

- **E-0330 增补一 Q1.3**（GetCreepCamp `0x6f88fad0→0x6f88f940` 选择核：ignore＋
  `min<=level<=max`＋空中旗＋滞回 `0xc8/0x1388`；G01 空表/G03 全滤返 0）＝
  `world_runtime::ai::tactical::select_creep_camp`；native 臂
  `script_runtime::ai_natives::GetCreepCamp`（营地事实源=`AiWorldState.creep_camps`）。
  过滤核与臂的合成 core 行为已由 `battle_ai_e0330` G 组钉住（查库命中即引，
  本刀不重测）。
- **E-0330 委派沿留**（营地数组 `[0x6fbf17e4]/[0x6fbf1834]` 填充方未转录；
  AiTacticalWorld 反馈接口交接）＝营地事实显式供给口径的依据。
- **E-0330 G10 ④**（AI 空上下文 `[0x6fbf1854]==0` 无守卫直解引用＝引擎崩溃面；
  产品结构化拒）＝本刀首轮红的勘正来源（臂调用前置 `current_slot=Some(0)`，
  battle_ai_e0330 G 组同法）。
- **E-0231 事实J/K＋E-0211 增补Q**＝开局窗口回调驱动面（`dota_trig_callbacks_e0211`
  同台架同窗口）。

## 脚本侧依据（war3map.j 机械解析；解析件在 .local/dota-trig-w/scan_creeps.py）

- 玩家 12 绑定站：L7444／L92700 `set DO=Player(12)`（两站）。
- owner-12 **保留型**创建站：KEEP 59 站（`SetUnitPosition(CreateUnit(DO,<id>,
  x,y,0))` 形，L23611–23716 R5O..RKO 函数群，每站一只）＋ASSIGN 6 站（`set N0=
  CreateUnitAtLoc(Player(12),<id>,BFO,…)` 形）——静态站数≠产品只数（循环展开
  多对一），只作类型存在性对照；逐类型只数＝产品实跑读数（回归锁）。
- 39 个保留型类型中 36 个与产品窗口活性类型集一一在档（KEEP 35＋ASSIGN 1＝
  n0LC）；H0ES/n00L/u01G 三类型不在窗口活性集（ASSIGN 型，创建时序不在窗口内
  或即建即删——登记未决）。
- 预载面（`RemoveUnit(CreateUnit…)` 形 67 站）不入活性集（removed 旗）。

## 实现范围

新套件 `dota_neutral_spawn_e0330.rs` 3 测（零产品改动）：

1. `dota_initial_neutral_spawn_types_match_script`——布怪面逐项：36 类型只数表
   钉值（n00S 12／n026 26／n0HW 6／n0HX 3／n0LC 8／n0LD 16／nbdk 14／nbdo 4／
   nbds 2／nbwm 7／ncen 12／ncnk 12／ndtr 24／ndtw 12／nfpc 11／nfpu 11／nfsh 4／
   nftb 20／nggr 8／ngh1 4／ngns 27／ngst 16／njg1 14／njga 7／nkob 18／nkol 12／
   nkot 6／nogm 22／nomg 11／nowb 16／nowe 8／npfl 8／nsat 27／nsth 11／nstl 27／
   nwlg 24——和=470）；main 期基线 1 只 n00L（ASSIGN 站创建面）；owner-12 终态
   471＝布怪 470＋基线 1；36 类型脚本侧保留型创建站锚逐项在档；DO=Player(12)
   绑定站≥2。
2. `dota_neutral_spawn_single_wave_in_window`——刷新面现状读数：逐帧 owner-12
   活性整表钉值（前 8 帧基线 1、第 9 帧起回调布怪逐帧递增、第 24 帧 471）；
   逐帧差分全非负（窗口内零移除/零死亡）。「每分钟刷野」＝引擎 melee 刷野
   系统未取证未建模——窗口外刷新行为不在断言面（登记未决）。
3. `dota_get_creep_camp_arm_on_real_session`——GetCreepCamp 臂真实会话接线：
   布怪真句柄构造营地事实（显式供给；`current_slot=Some(0)` 上下文在场）→
   空表返 0（G01）／滞回带内命中返最近营地真单位句柄／等级域全滤返 0（G03）／
   `want_air=false` 滤空中营地。

## 读数（三轮逐项相同；严格语料门）

| 项 | 读数 |
| --- | --- |
| owner-12 终态 | 471＝布怪 470（36 类型）＋main 期基线 1（n00L） |
| 布怪递增序 | 前 8 帧基线 1，第 9 帧 35→第 24 帧 471（整表钉值） |
| 布怪期间 | 逐帧差分全非负（零移除/零死亡） |
| GetCreepCamp | G01/G03/命中/空中滤四臂在真实会话全过 |

## 自检勘正（首轮红三轮全自身口径错）

1. owner-12 判据：`owner==12` 过滤含 main 期 1 只 n00L（上刀续棒 1 的
   「新增＝句柄>基线最大句柄」判据把它排除在 470 之外）——本轮改「基线+增量」
   双段断言（终态 471＝基线 1＋布怪 470）。
2. 单波读数：首版钉「末 12 帧恒 471」错——布怪持续到末帧才完成；改「逐帧
   差分全非负」（可钉的零移除面）。
3. GetCreepCamp 臂：漏 `current_slot` 上下文供给（G10 ④ 空上下文结构化拒）——
   battle_ai_e0330 G 组同法补 `Some(0)`。

## 未决项（登记不猜测）

1. **营地结构**（每营地构成/等级/归属聚合）：引擎营地数组填充方未转录、
   DotA 营地等级表未取证——本测不聚合营地、不钉营地数；GetCreepCamp 的
   level/is_air/distance 均为测试显式值（非引擎语义断言）。
2. **刷新时刻**（原版每分钟刷无人营地）：引擎 melee 刷野系统未取证、产品未
   建模——本测只钉窗口（0.39s）内现状读数；引擎刷野体转录归世界模拟域窗。
3. 36 类型的语义分类（野怪/系统占位）＝脚本注释与对象表未查证——按类型名
   机械对拍，不猜。
4. 脚本侧 3 个保留型类型（H0ES/n00L/u01G）的窗口外行为未核。
5. 预载面 67 站的即建即删行为只钉了活性集口径（removed 旗），未逐站核。

## 验证结果

- `cargo test -p war3 --test dota_neutral_spawn_e0330`：**3 passed／0 failed／
  0 ignored**（严格语料门 `WAR3_REQUIRE_DOTA_CORPUS=1`；~140s；TMP 重定向
  `.local/dota-trig-w/tmp`）。三轮逐项同值（per_frame 表/类型表/只数逐项相同）。
- 同域回归（定向六套件，多窗口令，EXIT=0 全绿）：battle_ai_e0330 56／
  battle_misc_ui_flow_e0328_bridge 14／dota_neutral_spawn_e0330 3／
  dota_tick_e0231 1／dota_trig_callbacks_e0211 5／game_client_dota_entry_e0211
  1——全部 0 failed。
- `cargo check -p war3 --test dota_neutral_spawn_e0330`：EXIT=0 零警告。
- rustfmt `--edition 2021` 单文件过；文件纯 LF。
- 全量未跑（多窗口令）。

## 账目

- `crates/war3/tests/dota_neutral_spawn_e0330.rs`（新）。
- `docs/DOTA_STATUS.md`：§5 野怪刷新行改「部分接通」（世界态侧布怪面逐项在档；
  刷新时刻/营地结构登记未决），§8 加核对记录。
- `docs/evidence/e0330.md`：尾部消费注记（GetCreepCamp 臂真实会话面＋营地
  事实供给口径）。
- 本记录。
- 工作件（scan_creeps.py、patch_spawn.py、各轮日志）在 `.local/dota-trig-w/`，
  不入仓。
- EVIDENCE.md/TRACKS.md 索引 token、tr-battle 前沿行、对局台账零触碰；他窗
  在途件（TAIL 续棒窗 M 件、lane probe_tmp、Codex M 面）零触碰零卷入。
