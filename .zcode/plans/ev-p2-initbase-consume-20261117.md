# ev-p2-initbase-consume 写码窗任务记录（2026-11-17·E-0245 四族容器消费刀）

## 目标

**E-0245 消费**：tick_exec 增补联盟/槽状态/Rect/Force 四族容器臂（+Filter/科技/四读侧/槽布局），推进
Booty Bay main 自停点 SetPlayerAlliance@0x6f1f6030；界外依赖九项逐项处置（可证者消费、不可证者登记
不为凑码 1 硬跳）；NativeBridge 默认方法（E-0242 先例）；JASS 闭包全位置扫描红线（勿只按停点链推）。

## 证据 ID

- **E-0245**（docs/evidence/e0245.md §1-§11；消费注记 §12 本刀新增）；TRACKS TR-BATTLE 已闭合挂号行。
- 链上消费：E-0211 增补T（恒等族）/V（宿主单例+GetCameraMargin）/W（玩家写域）/X（音频+相机界）/
  Y（单位面）；E-0239（AGILE 借出链五次互证）；E-0231 事实K（TimerStart/0x15 重入）；E-0211S
  （code-id 缓存同表二次互证）；E-0229（fourCC 哈希族互证/科技等级 objdb 依赖接口）。

## 资源/REA 依赖

- 纯消费零 REA job。语料闭包扩扫=零桥只读解析：`evidence/parsers/ev-p2-initbase-consume-closure.py`
  （复用取证窗 Arch/解析原语；`function F` 引用边内联+四族全位置引用清点）→
  `evidence/summaries/ev-p2-initbase-consume-closure.txt`（480 行 sha256 267a7b99… 双跑同哈希）。
- 三 j 语料=War3Patch 覆盖序（common.j 9cb04da1…/blizzard.j d290865b…/BootyBay war3map.j e040822d…）
  与 E-0245 §0 登记同值。

## 未决项（消费新发现+沿留）

- **⑩null 字面量语境型（K⑥ 注入方未决——本刀 main 阻塞点）**：main 停于 ForceEnumPlayers(ALL_PLAYERS,
  null) 的 null 实参压栈（VM 0x13 FUN_6f7f30c0 槽有效性==0→码 6；返回码域在档 E-0211 §4）。引擎 null
  发射=FUN_6f7e9b80 `0x0c,b=节点+0x10（语境型）`（e0211k 摘要 §发射序）——注入方=K⑥ 未决⇒产品暂发射
  0 型，压栈门如实拒（码 6 非静默）。**main 完成码 1 解锁前置=K⑥ 补证**（编译器窗）。
- **⑪编译器静默丢弃面（归编译器窗）**：640/951 函数未入编译单元（LivingPlayerUnitsOfTypeIdFilter/
  GetRandomSubGroup 族/SetPlayerMaxHeroesAllowed 等缺席）且 unsupported 零注记——禁静默红线缺口；
  最小重现该函数可编译（语料语境触发）。Filter e2e 钉值 ×6/源 7 承载。melee 八链主函数全在场。
- 沿守：e0245 §10 未决①-⑧（析构槽⑦=DestroyForce/RemoveRect 结构化拒锚在档）；GetPlayerState/
  GetPlayerTechMaxAllowed/ForceEnumPlayersCounted 无体证据走 catch-all 结构化拒。
- 界外九项（§9）逐项处置照档全登记不实现（boolexpr/过滤器求值、DNC 激发、联盟通知、游戏结果支、
  共享控制刷新、观察者判定、UI 刷新、objdb 科技容器底、+0x270/+0x47/雾旗/版本写方+FUN_6f215590）。

## 实现范围

- `crates/war3/src/script_runtime/tick_exec.rs`：FORCE/FILTER/RECT 三句柄基+ForceRecord/
  FilterFuncRecord/RectRecord 三容器记录+MapHostState 六显式输入面（slot_states/session_controllers/
  game_speed/fog 双/version/item·unit_type_slots）+TickExecCore 七容器域与读写面+二十四 native 臂
  （联盟双名/SetPlayerState/槽状态双读/四读侧四名/Rect+四读/Force 五名/Filter/科技二名/槽布局二名/
  DestroyForce+RemoveRect 结构化拒）+模块头 E-0245 节。
- `crates/war3/tests/jass_tick_exec_e0211_e0231.rs`：新增 initbase_four_family_containers 单测+
  两处旧 Unsupported 钉值换新停点 SetFloatGameState（0x6f1f4da0）。
- `crates/war3/tests/world_entry_script_e0231.rs`：§6 main 码 6 引导+四族钉值（联盟 14 键/Force 17/
  Filter 6/门后未达面如实）；§7 bin needle 更新（ok code=6/fires=0）+注释带消费口径。
- evidence/parsers+summaries 扩闭包两新档；docs/evidence/e0245.md §12 消费注记；TRACKS 消费行。

## 验证结果

- 冻结 worktree 隔离验证（共享 lib 被他窗 popupface 在途红挡；CARGO_TARGET_DIR 隔离）：
  jass_tick_exec **16/16**、world_entry_script **8/8**（bin --script 真档双跑 stdout 逐字节相等）、
  trigger_events 10/10、trigger_journal 25/25、world_entry 10/10、tick_runtime 5/5、chain_live 10/10、
  jass 族七套件 87 测、lib **300/300**、rustfmt 触及三叶 clean。
- 勘误候选零新增（W/S 两条归属窗不动）。melee 带下一刀取证面=71 名清单在扩闭包摘要（SetFloatGameState
  写方域/Location 域/ForGroup 族/CreateBlightedGoldmine 等）。
