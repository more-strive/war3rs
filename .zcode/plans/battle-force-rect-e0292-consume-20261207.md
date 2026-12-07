# E0292-W DestroyForce/RemoveRect 延迟关系解除请求登记消费刀任务记录（2026-12-07，对局线）

## 目标

消费 E-0292 定谳＋E-0245 §4/§5＋JGAP-EV Q2 勘正：`DestroyForce`（0x6f1df620）与
`RemoveRect`（0x6f1f2dd0）由「体未转录」结构化拒改落已证行为——正常 JASS native 分派
（`TickExecCore::try_call`→collections 臂）＋一次性延迟关系解除请求登记（幂等静默）。
纯消费写码窗：零新 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。开工基
`10a20a7c`。

## 开工核

- `python -I scripts/window_stage.py sentinel --fix`＝SENTINEL: clean。
- 语料双哈希核对（testdata/WarcraftIIIFrozenThrone）：`War3.exe`
  `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll`
  `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 与任务书/基准表一致。
- 号位：R134 Q8VER-W、R135 JGAP-Q1-W、R136 EV4-W、R137 JGAP-Q2-W（DestroyTrigger，
  提交 `8224e7c2`＋登记 `2023ac28`）已落；本窗认领 **R138**（初稿拟 R137 与 JGAP-Q2-W
  撞——其先提交保号，本窗让号改 R138）。
- 并行窗现势（作业期间动态）：开工时 JGAP-Q2-W/EV4-W 两窗在途（collections.rs 注释、
  trigger_host.rs 等）；作业中 JGAP-Q2-W 提交 `8224e7c2`（R137）＋`2023ac28`（登记批）
  收班，EV4-W 先行提交 `b15b927c`（R136）。JGAP-Q2-W 收班后在工作树留下 domain.rs/
  nested.rs 交接编辑（发生器 DestroyForce→GetTournamentScore，为其提交基上的未提交
  增量），其中 nested.rs 编辑残缺（`let src = "\`＋`type trigger` 行被吞＝Rust 源
  泄漏进 JASS 串的编译残片形）；本窗按其完好 domain.rs 同款意图补全该两行并连同提交
  （产源记入账目）。

## 证据 ID 与依赖（查库先行，命中即引；零新 job）

- **E-0292 定谳**（`docs/evidence/e0292.md`，契约闭合 2026-11-19）：vt+0x5c 全族=
  「延迟关系解除请求登记槽」非立即销毁槽；槽23 薄壳 `0x6f0385d0`（`MOV EDX,[ECX+0x10]/
  MOV ECX,[ECX+0xc]/CALL FUN_6f037350` 代理桶查→`CMP [EAX+0xc],0x2b61676c` lga+ 门→
  `JNZ 0x6f10a830` 真体）→真体 `[桶+0x20]==0` 幂等门→`CSiRequest<VPrRelation>` 构造
  （FUN_6f10aa60，RTTI 串 `0x6fb7f040` 直证）→桶+0x20=请求；**无立即句柄除名/容器
  回收/表清/排程取消**；真回收=PrRelation 请求泵（桶+0x38 链读者=未决①，沿留）；首销
  毁后重复 Destroy* 全静默（桶+0x20 已设→解析门 null——观察面一致）。
- **E-0292 §④ 派生表槽23 继承直证（本窗 raw 复核）**：raw
  `out-20261119002324-e0290n-fr-slot23-djx4.json`（content[].text JSON 解析）——
  `read_bytes 0x6f97066c`(=CForce vt `0x6f970610`+0x5c) 与 `read_bytes 0x6f970df0`
  (=CRectWar3 vt `0x6f970d94`+0x5c) 双读 `bytes_hex="d085036f"`＝LE **0x6f0385d0**
  双成立；同 raw `open_binary` subject.digest=e04d1716…（基准同）。E-0245 增补
  （JGAP-EV）补 CTriggerWar3/CGroup 两类同槽直读＝族性继承第五/六类。
- **E-0245 §4/§5**（`docs/evidence/e0245.md`）：DestroyForce 0x6f1df620／RemoveRect
  0x6f1f2dd0 调用形状＝解析→vt+0x5c 间接跳（jumptable 警告=Ghidra 恢复失败非语义）；
  Force 容器=AGILE 域代理 +0x78 位掩码（CreateForce 0x6f1ddfa0 三件套）、Rect 对象
  布局 {+0x24 minY,+0x28 minX,+0x2c maxY,+0x30 maxX}（Rect 0x6f1ef590 min/max 双对
  折叠）。**JGAP-EV Q2 勘正**（同档增补节）：§4/§5「销毁=vt+0x5c」读法已按 E-0292
  勘正为「延迟关系解除请求登记」，Destroy* 本体不清任何表。
- **产品先例**（同族消费注记三则）：DestroyTimer（e0292.md 消费注记）／
  DestroyGroup/RemoveLocation（消费注记二）＝`destroy_requested` 一次性旗标（幂等
  静默）不除名容器；DestroyTrigger 由并行 JGAP-Q2-W 按同形落码（在途）。
- **原始输入核验（本窗实测）**：e0290n 两 read_bytes 逐字节对合 §④ 表；e0290a
  （0x6f0385d0 asm 10 条）与 §③ 逐条对合（CMP/JNZ 锚）已在档闭合。

## 证据契约（写码前登记）

- **权威面**：e0292 §③（槽23 薄壳逐句）＋§④（CForce/CRectWar3 槽23 直读）＋定谳
  1/2（登记语义＋重复静默）＋消费契约（产品形=命中置旗、miss 静默、不除名、null
  slot）＋消费注记一/二（先例形）；机械转录＝解析门（产品=BTreeMap 键命中域）→
  一次性置位（幂等=重写 true 零增量副作用）→静默 void。
- **契约条目**：
  1. 分派沿守：两臂已在 collections.rs collections 域 match（正常 native 入口单
     一源），本刀只改臂体，分发零改动。
  2. 解析门产品形＝键命中（`forces`/`rects` BTreeMap）：null（0）／未知句柄／跨域
     句柄（force↔rect↔filter 等句柄基分域）→miss→**静默 void**（`Ok(null_slot())`）
     ——引擎解析门三重门失败返 null 同形。
  3. 命中→`ForceRecord`/`RectRecord` 新字段 `destroy_requested: bool` 一次性置位
     （GroupRecord/LocationRecord/TimerObject 同形承载）；幂等＝重写 true 零增量
     副作用。
  4. 零容器除名/零成员清/零边界改：Force 位掩码+filter 域、Rect 四字段全不动；
     已请求对象后续读侧（IsPlayerInForce/GetRect*）仍命中=泵未跑行为；真回收=请求
     泵＝E-0292 未决① 沿留，本刀交付截至请求登记。
  5. **Rect 几何更新保留旗标**（任务书条件条款）：RectRecord 与 world_runtime 几何
     体共享且 `MoveRectTo/MoveRectToLoc/SetRect/SetRectFromLoc` 四站整记录替换——
     四站置位前从旧记录拷旗；`move_rect_to` 构造器天然携旗（`destroy_requested:
     r.destroy_requested`），`clamp_and_fold_rect` 构造 false（引擎核无销毁态语义，
     旗由分派层保留）。旗标权威位置唯一=记录字段（force/rect 各一）。
  6. save/restore：rects/forces 无 wire 序列化面（在档核查）＝不建模持久化（运行态
     会话状态，沿守不扩面——R136 DestroyTrigger 契约条目 5 同口径）。

## 验收输入与预期（全部先于代码登记）

| # | 输入（try_call 正常入口） | 预期 |
|---|---|---|
| a | CreateForce→ForceAddPlayer→DestroyForce(f) | `Ok(void)`；`forces()[f].destroy_requested==true`；mask 原样；IsPlayerInForce 照常命中 |
| b | DestroyForce(f) 重复 | `Ok(void)`；旗标仍 true、其余零变化（幂等静默） |
| c | DestroyForce(0)／未知句柄(0x99)／跨域句柄（rect/filter 句柄） | `Ok(void)`；对象表零变化 |
| d | Rect(...)→RemoveRect(r) | `Ok(void)`；`rects()[rb].destroy_requested==true`；GetRect* 四读照常 |
| e | RemoveRect 重复／null／未知／跨域（force 句柄） | 同 b/c |
| f | RemoveRect 后 MoveRectTo/SetRect/MoveRectToLoc/SetRectFromLoc | 四字段按既有核更新且 `destroy_requested` 保持 true |
| g | RectFromLoc／GetWorldBounds（共用分配入口 alloc_rect_crate）创建→RemoveRect | 旗标登记同形 |
| h | 旧拒绝断言（jass_tick_exec_e0211_e0231 析构槽二名段） | 撤 Err 断言；改落 a–g 断言面 |
| i | battle_boolexpr_e0211/walkform.rs `forgroup_member_run_error_walk_continues_trampoline_always_one` | 拒面发生器 `DestroyForce(ff4)`→`GetTournamentScore(null)`（presentation.rs:380 无条件结构化拒臂：锦标赛分走查 visitor FUN_6f24d610 体未逐＝E-0278 面③界外深体，近期无消费窗认领）——「首跳 Err、后继两跳 Ok」覆盖不变 |
| j | 共享审计联动（空参探针） | DestroyForce/RemoveRect 分类 ArmedReject→ArmedOk（族锁只锁有臂数＝两族计数不变；审计文件预期零改动，只跑优先） |

**并行窗交接注记**：JGAP-Q2-W（R137，已提交）将其提交基上的 domain.rs/nested.rs
拒面发生器换到与本刀 walkform.rs 同款稳定拒面 `GetTournamentScore(null)`（其注释
「`DestroyForce` 亦已同形翻面〔Force/Rect 对齐刀〕」＝对本刀的显式衔接）；两窗独立
选型收敛同名，交接零冲突。本窗代其补全 nested.rs 残缺行并连同提交（见开工核）。

## 实现范围

- `tick_exec/records.rs`：`ForceRecord`/`RectRecord` 增 `destroy_requested` pub 字段
  （证据注记）；两记录均 derive Default（RectRecord 已有）＝构造站零散初值。
- `tick_exec/native/collections.rs`：`DestroyForce`/`RemoveRect` 臂＝类型域门静默
  void＋一次性旗标（替换原 `Err(unsupported)`；JGAP-Q2-W 在途一行注释被本刀臂体
  连同替换）；`Rect` 臂构造字面量补 false。
- `world_runtime/player_trig_geom/geom_region.rs`：`clamp_and_fold_rect` 构造补
  false；`move_rect_to` 携旗；分派层 `SetRect`/`SetRectFromLoc`/`MoveRectTo`/
  `MoveRectToLoc` 保留旧旗。
- `script_runtime/misc_ui_flow_natives/world_aux.rs`：`GetWorldBounds` 构造补 false。
- 测试：`jass_tick_exec_e0211_e0231.rs` 断言段替换＋a–g 覆盖；`battle_boolexpr_e0211/
  walkform.rs` 发生器替换＋注释。
- 其余 Force 写站（get_mut 字段级）与 RegionAddRect/SetBlightRect（记录值传递）零
  波及（本窗逐点核）；save/restore 无面（契约条目 6）。

## 未决项（沿留，非阻塞）

- **E-0292 未决①**：`CSiRequest<VPrRelation>` 处理泵（桶+0x38 链读者）——真回收
  执行者；本刀只登记请求，泵面归后续取证/写码循环。
- 行为面扩散观察：melee/停点系若含 `DestroyForce`/`RemoveRect` 调用（四族消费注记：
  BJ 层 InitNeutralVictims 等带），拒→静默后此类函数不再中途拒停；本窗定向清单外，
  全量口径归收班/验收级。
- domain.rs/nested.rs 发生器衔接归 JGAP-Q2-W 收班（见交接注记）。

## 验证结果

- `cargo check -p war3` EXIT=0（22 条既有警告均在未触及文件；触及文件零警告）。
- `jass_tick_exec_e0211_e0231` **20/20**（旧析构槽二名 Err 断言撤销；断言段改落验收
  a–g：首调登记＋掩码/读侧保持＋重复幂等＋null/未知/跨域（rect/filter→force、
  force/filter→rect）静默＋RectFromLoc/GetWorldBounds 共用分配入口登记同形＋
  MoveRectTo/SetRect 旗标保留＋四字段更新）。首跑暴露本窗断言期望笔误
  （SetRect x1=-5 折叠后 min_x=-5 非 -6——期望值笔误非产品行为）当场修正。
- `battle_player_trig_geom_e0327` **7/7**（C5/C6 MoveRectTo/SetRect 族沿守绿）。
- `battle_boolexpr_e0211` **80/80**：walkform 新夹具
  （GetTournamentScore(null)＝presentation 臂无条件结构化拒，native_table.rs:1029
  `(Hplayer;)I` 可编译）首跳 Err/后继两跳 Ok 覆盖不变；domain.rs（JGAP-Q2-W 交接
  编辑完好）绿；nested.rs 交接编辑残缺（缺 `let src = "\`＋type 行）补全后绿。
  过程注记：第一次套件跑恰逢并行窗在途编辑中途态（nested 读数断言红＝cbad 仍
  DestroyForce 静默形的混合态），复跑前先修复残片再验证。
- `native_coverage_audit_e0211` **15/15** 只跑零改（DestroyForce/RemoveRect
  ArmedReject→ArmedOk；族锁只锁有臂数＝两族计数不变；全表分类和=表长锁不变）。
- rustfmt：触及八码件 `rustfmt --edition 2021 --check` clean（jass_tick_exec 两条
  超宽断言行 format 化；CRLF 七件纯行尾核过零污染；nested.rs/documented 修复段
  不另行 format）。
- 定向套件＋触及面 check 全绿；**全量未跑（多窗口令 2026-12-05）**。

## 收班

提交 `65ce2bfd2b5f`（files changed=13 回读核对＝六码件＋两测试件＋e0292 注记四＋
EVIDENCE/TRACKS 两行＋台账 R138 节＋本任务记录 150 行；EVIDENCE/TRACKS 走
`路径=BLOBFILE` 通道——HEAD blob 混合行尾，`git show HEAD:` 字节＋单行替换构造、
构造后与工作树逐字节断言一致；四共享文档提交后 worktree==HEAD 字节核对通过）。
提交态四套件复跑全绿（80/80＋7/7＋20/20＋20/20 顺序中 jass_tick_exec=20、
audit=15——见验证结果）。SKIP-WORKTREE-SYNC 两件（EVIDENCE/TRACKS）＝工具以
提交前基点比对工作树的预期告警，提交后字节核对归零。EOL-NORMALIZE 六件＝CRLF
检出形按入库形归一（R137 批同法）。提交时工作树余三未跟踪件均他窗新开窗计划
（hud-w5/uanim-ev4/hud_w5_corpus_probe），零卷入。全量未跑（多窗口令 2026-12-05）。
