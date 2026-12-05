# ATTRPUB-W 任务记录：E-0264 增补⑥ 属性提供者发布体消费刀（2026-12-06）

对局线纯消费写码窗。零 REA job、零 War3.exe 启动／attach、零新取证。

## 目标

消费 `docs/evidence/e0264.md` 文末「增补：UPRES-EV 取证窗对未决①②④⑤⑥⑦⑧⑨⑩的收窄」节 **⑥（死亡期双属性「清零」翻案＝属性提供者发布体）**：FUN_6f67fc20（生命侧）／FUN_6f67fd40（法力侧）同构双体的门序与落点，落纯核模型＋与 UnitAttrState 死亡位的退订衔接。

## 证据 ID 与依赖

- **权威面**：E-0264 增补节 ⑥ 原句（逐字照办）。
- **验收向量**：`evidence/summaries/e0264b-emu.txt` §3「属性发布体 FUN_6f67fc20（生命侧）／FUN_6f67fd40（法力侧）」——生命侧 6 例＋法力侧 3 例的门序／实参／落点；预期值从摘要与探针源**机械解析**，不手抄。
- **转录依据**：`evidence/parsers/probe_e0264b_emu.py` §3 段（可复跑，不改）。
  - 探针 sha256 `72322e67ed1dee7c6cb0f083d5741a8dfc30927cda7c595745c4341649db9f04`；
  - 摘要 sha256 `2043292d00a01a110a0248aa2b883ed40d10e540092ed48161b66c413f9bdb27`（双跑同哈希）。
- **上游只引不重取**：E-0240（伤害→生命值静态链；KillUnit≡SetLife(0.0)；HP 唯一写点=治疗槽）、E-0318（unit_attrs 域契约与套件 battle_unit_attrs_e0318）、E-0264 原面⑤对 +0xb0/+0xd4 的旧读法「死亡期双属性清零站」（被 ⑥ 推翻——只在本档消费注记定性，不改原面文字）。

## ⑥ 门序事实（自摘要 §3＋探针 §3 机械析出）

- 门＝死亡位（`[u+0x5c]&0x100`）→ **只退订**（FUN_6f3c64f0(&句柄字段)，句柄字段清零——hp-dead 例钉 r[3]==0 且退订替身不写内存⇒清零是发布体自身行为）；
- 生命侧另 `[u+0x20]&0x40` ∧ 符号非负（生命值 f32 [u+0xb0] 符号位判读）；门失败同落退订支（hp-no40／hp-neg 例）；
- 法力侧另 上限>0（FUN_6f03ae60 读 `[u+0xc0/0xc4]` 句柄对→`[prov+0x84]`；cap=0 → 退订，mp-cap0 例）；
- 有节点（[u+0xb4]／[u+0xd8] 句柄非零）→ FUN_6f045670(节点,&值) 推送，句柄保持（hp-push 例 ECX=句柄值本身）；
- 无 → FUN_6f03af40／FUN_6f404e60(容器 [u+0x98]／[u+0xb8],&out,&值,0x6fbb81d4) 建节点，句柄存回 [u+0xb4]／[u+0xd8]（hp-create／mp-create 例）；建节点体内部经 FUN_6f0454d0 入容器表（本体未取证=沿留）。

## 实现范围

- `world_runtime/unit_attrs/provider_publish.rs`（新）：门序双体纯核（`publish_life`／`publish_mana`＋共用核）；`AttrPublishEnv` trait 承载四原语（退订 FUN_6f3c64f0／推送 FUN_6f045670／建节点 FUN_6f03af40・FUN_6f404e60——容器表登记 FUN_6f0454d0 归建节点体内，本体不在本刀）；场偏移／门位／VA 常量锚；死亡衔接入口 `death_unsubscribe`。
- `mod.rs`：`pub mod provider_publish;` 声明＋`UnitAttrRecord` 两句柄字段（`life_attr_node`=CUnit +0xb4／`mana_attr_node`=CUnit +0xd8 显式输入镜像，0=未建）。
- `state.rs`：`kill_unit` 只加退订衔接行（死亡只退订、不清生命／法力值——值域归 E-0240 生命链，衔接不触碰）。
- `tests/battle_attrpub_e0264.rs`（新）：§3 九例机械对拍（案例表自探针源 regex 解析；门序规则自摘要 §3 两行）；kill_unit 衔接验收。

## 产品现状核对（红线 (c)）

- 现产品**无**「死亡清零生命／法力」行为与注释：`UnitAttrRecord` 无生命／法力值字段（值域归 E-0240 生命链与 hero 域）；`attack_chain/death.rs` 死亡处理器七步模型无 FUN_6f67fc20/fd40 两站记载；全 src 无该四原语 VA 引用（regen.rs 的 0x6f03af40 是回复事件派发壳同址引用，与本刀发布语义分立、不改）。⇒ 按任务书「没有就只落模型与衔接」执行：零行为改动，只落模型＋衔接。
- `kill_unit` 既有行为（vt_124 步迹＋SetLife{0.0} 事件，E-0240 契约）保持不动；衔接为**追加**死亡退订两站（原版退订站=死亡处理器 FUN_6f656da0 调 FUN_6f67fc20/fd40，E-0264 面⑤＋增补⑥；产品侧衔接点=kill_unit 死亡入口，归档注记）。

## 不在本刀（沿留／洞登记）

- 容器表与句柄解析本体（FUN_6f037350／FUN_6f03af40／FUN_6f404e60 内部未逐；FUN_6f0454d0 容器表登记体未取证）；
- `[u+0x20]&0x40` 位与「符号」的语义命名（只按位与符号描述；-0.0/NaN 按符号位判读，语义命名沿留）；
- 法力侧值类型：E-0264 面⑤原读「+0xd4 int」（增补⑥未改类型记载；执行台 §3 未钉 MP 值内容）——模型按 i32 承载并注记；
- 发布值的消费方接线（HUD／血条域——game_hud/portrait.rs 已有 FUN_6f03ae60 上限读引用，归其域）；
- 句柄非零但解析失效（悬空句柄）行为：执行台 9 例未覆盖（替身恒回非零），模型按句柄字段非零即推送，沿留。

## 未决项

（消费中发现即登记：地址＋所需输入输出。开工时无新增——⑥ 的 9 例对拍面向闭合，无证据空洞。）

## 验证结果

（定向口径；**全量未跑〔多窗口令〕**。隔离树＝`git archive HEAD`（基 d968a28c——开工基 d5d8787a 期间 UPRES-W d968a28c 落库，按换基配方整树重建重验）＋本窗文件面＋testdata Junction、独立 target `.local/attrpub-w-20261206/target`；逐轮日志 check.log/check2.log/test2..test5.log/guard.log 在 `.local/attrpub-w-20261206/`。）

- **首跑红**（test2，2026-12-06）：本套件 3/5——①E0 摘要钉值红＝助手漏调 common::sha256 直 hex 文件本体（自伤）；②E1 case1「句柄存回」红＝误比 env.created 计数器（自伤）；e0318 T15 红＝衔接四跳拓宽既有锚（预期内，按证据改锚）。check 首轮 EXIT=101＝测试 parse_int_expr Result 错型 E0308（自伤，修后零错）。
- **末态绿**：
  - `battle_attrpub_e0264` **5/5**（E0 证据钉值与权威 token／E1 九例机械对拍〔落点 5 退订/1 推送/2 建节点〕／E2 kill_unit 衔接五跳步迹＋句柄清零＋值域零触碰／E3 未登记单位不建档／E4 缺省与锚常量）；E0 期间另修＝摘要 §3 首行分隔实为半角 `/ `（Read 渲染示全角，字节比对勘定）＋sha256 钉值走 LF 归一（git archive 对文本件按 autocrlf 出 CRLF——e0318 sha256_lf 同例）。
  - 同域定向 15 二进制 **195/0**：battle_unit_attrs_e0318 7（T15 锚按 ⑥＋衔接依据改：步迹 1→5＝两侧发布体站＋退订原语站，首跳 vt_124 契约与实参不变；句柄 0 分支恢复原 is_empty——桥层拒 0 不达 kill_unit，衔接不达）／battle_unit_anim_e0332 19／battle_unit_anim_integrate_e0332 12／receive_damage_e0240 19／damage_native_e0240 12／native_coverage_audit_e0211 15／tick_runtime_e0231 25／battle_state_e0211_e0231 11／jass_tick_exec_e0211_e0231 18／world_entry_e0231 10／save_restore_p2 8／battle_misc_ui_flow_e0328_bridge 13／battle_player_trig_geom_e0327 6／jass_rng_core_e0253 15／evidence_index_format 5。
  - 合计 **16 二进制 200/0**（sum_results.py 机械汇总）。
  - `cargo check --workspace --all-targets` 零错（check2.log EXIT=0，新基增量 46.99s）。
  - 单文件 rustfmt --edition 2021 过（provider_publish.rs／mod.rs／state.rs／battle_attrpub_e0264.rs／battle_unit_attrs_e0318.rs）。
  - 落库态守卫：evidence_index_format 于隔离树叠落库 docs 后复跑（guard.log，见下）。

## 账目与提交

- e0264.md 文末追加**消费注记四**（UPRES-W 注记三已随 d968a28c 先落，按任务书顺延四；盘面==HEAD 纯 LF，二进制追加）。
- 台账 `battle-parity-ledger.md` 追加 **R109** 节（开工时末节 R108；提交前重核末节与 HEAD 未动）。
- TRACKS.md 三处（TR-BATTLE 概览行 ⓪ 前沿句／台账末节索引对局行／TR-BATTLE 节挂号句）自 HEAD blob 字节替换重建。
- EVIDENCE.md 只动 E-0264 行开发列（追加「；ATTRPUB-W 消费⑥＝发布体纯核＋死亡退订衔接」）；**盘面是旧底稿事故形**（工作树 diff 呈删除 UPRES-W 已入库行——回退已收口内容，按通道 C 判碎片不触碰、不代修、不卷入），自 HEAD blob 重建走 PATH=BLOBFILE。
- 提交通道＝`python -I scripts/window_stage.py commit`（sentinel --fix 先行；EVIDENCE/TRACKS 用 PATH=blob 临时件）。
