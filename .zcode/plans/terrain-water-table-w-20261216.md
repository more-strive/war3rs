# 任务记录：TERRAIN-WATER-TABLE-W（audio 台账轮 47 取号→转对账核转收班·2026-12-16）

## 目标（原任务书）

消费 audio 台账轮 46（AUDIO-WATER-SLK-EV，269194a9）沿留移交「消费接口」件＝按名解析与列位映射＋真拼径形＝terrain_water_table.rs 注记级对齐落码（e0134.md 增补 AUDIO-EV23 与 E-0300 增补二十二 §5 现读为准）；零行为重写、只做证据对齐的注记与命名勘正；EVIDENCE.md 与 TRACKS.md 索引 token 零触碰；零 REA job。

## 收班形态：范围已被并行窗消费（吸收形态）→ 对账核转零行为收班

按「任务书范围可能已被并行窗消费」先例（[[war3rs-briefing-stale-scope-consumed-check]]）与同日 af5f684b（AUDIO-ALERT-EV 对账核转收班窗）先例收班：**零行为改动、共享档零触碰、零新台账节**，只落本任务记录。

### 消费定谳（git log 269194a9..af5f684b 逐笔核对）

本窗任务面在班中被 **TERRAIN-WATER-TABLE2-W 四刀**全量消费落库（audio 台账轮 48–51）：

| 提交 | 轮 | 消费面 |
|---|---|---|
| `bcdf7388` | 48 | Water.slk 消费接口注记级对齐写码窗＝消费轮 46 消费接口件（按名解析与列位映射·真拼径形＋缺省值语义）＝**本窗主面** |
| `f65e1d46` | 49 | shore_sprite.rs 岸波模型名上游拼径链注记＝真拼径形岸波精灵装载消费面 |
| `68ec5ac5` | 51 | terrain_water_table.rs 岸波串列组装载链与列号公式注记＝清 R45 消费接口① |
| `b64a10b6` | 52 | lut_anim.rs 三方向旗注记＝清 R45 消费接口② |

另有 **5582c23e**（AUDIO-TAIL-EV，台账轮 53）裁定 EV22② fmt 截写勘误候选成立（引文 '%s\%s\%s' 8B 为真形 '%s\%s\%s%1d%s' 13B 严格前缀）＝本面勘误候选闭账。

### 吸收事实（本窗工作树的去向，如实记录）

本窗开工后曾在工作树落成注记级对齐（terrain_water_table.rs 91 行注释级插入＋render_terrain_w13_e0300.rs 存量红补齐 6 字段）并验证全绿（当时基 269194a9）。班中 TERRAIN-WATER-TABLE2-W 在**同一工作目录**续作：其落库版 `crates/war3/src/render/terrain_water_table.rs`（602 行·blob 582→602）以本窗工作树注记为基座逐字吸收（模块头「按名解析与列位映射＋岸波拼径真形」节、字段列位注 [N]=引擎列名表序＋语料 X 位逐字段钉、值域全表、Dee 支恒落空注均与其 landed 版逐字同构）并续加拼径链节／岸波串列组装载链节／语料 X28..X33 对照等扩展；本窗 w13 初始化器补齐（含注记行「存量红补齐（TERRAIN-WATER-TABLE-W 2026-12-16）」）亦被其落库版收编（HEAD `crates/war3/tests/render_terrain_w13_e0300.rs:536` 在档可核）。收班时工作树两文件与 HEAD 逐字节一致（`git diff HEAD` 零输出）＝本窗**零未落库残留**。三共享档 BLOBFILE（台账轮 47 节/tr-audio 前沿行/e0134 消费注记）因班中批量落库（台账已至轮 56）**作废未提交**，构造件留 `.local/terrain-water-table-w/` 不入仓。

## 证据 ID 与资源/REA 依赖

- E-0134 增补 AUDIO-EV23（269194a9）：定谳①–⑤（表头 join 与按名解析／真拼径真形／真拼径可达性／shoreDir 值域与 numTex 语料／值域全表）。
- E-0300 增补二十二 §5（CRLF blob 异类只读）：语料列位锚；E-0300 增补二十一/二十（EV21 S1·ev49-b）：CWaterDB 49 列名表基准。
- REA 依赖：零（桥未用·零 job·零取证）。

## 实现范围（收班后实际状态）

- 本窗最终落库改动：**仅本任务记录**（新件·纯 LF）。crates/ 共享档零触碰（收班时盘面两 .rs 文件＝TERRAIN-WATER-TABLE2-W landed 版＝吸收本窗注记后的版本）。
- landed 版对本任务面的覆盖核验（grep 实证）：terrain_water_table.rs 在档「表头 join（51 列＝{waterID@X1, InBeta@X51} 表外·三段错位）」「站 0x6f6e4dc9 push 0x6fa5308c／真拼径可达性 NO-HIT 翻案」「值域全表（height {−0.6×2…}·texRate {12×7,15×11}·revX=revY=1 全行往复恒开）」「Smin_A 列位注」全套在位；w13 存量红补齐 6 字段在位。

## 未决项

- min/max/rate/rev/四色列的语料 X 位仍未在档（EV23① 只钉四段错位样例与两表外列）＝后续取证窗补位时回填 landed 版注记（本窗不领）。
- R46 沿留①–⑤ 与台账轮 56 沿留（①–⑤ 全为 e0281/动画/Storm 域取证件或原样接转）＝下一棒按台账末节沿留自任接续；本窗无独立可闭写码面。

## 验证结果（只写实际输出）

本窗自身改动已全部经并行窗吸收落库，收班前以 landed 树复跑同域三套件核稳态：

- `cargo check -p war3 --lib` EXIT=0（5.99s）；`cargo check -p war3 --bins` EXIT=0（基于 269194a9＋本窗注记工作树，时点在吸收前）。
- `cargo test --workspace --test render_terrain_water_e0300 --test render_terrain_w13_e0300` EXIT=0：w13 **7 passed/0 failed**＋water **11 passed/0 failed**（首跑 w13 出一笔 E0063＝存量红〔s/d 四色=747180ef、rev=598019ff R319 引入后未跟进，两窗验证均未跑 w13〕，补齐后全绿）。
- `cargo test --workspace --test render_shore_light_ribb_w17` EXIT=0：**5 passed/0 failed**。
- `rustfmt --edition 2021 --check` 两触及文件 EXIT=0；行尾：terrain_water_table.rs 纯 LF、w13 纯 CRLF（各自纯形）。
- 收班态（HEAD=af5f684b landed 版）：`git diff HEAD` 两文件零输出＝零残留。
- **全量未跑（多窗口令 2026-12-05）**。

## 账目与行尾口径

- 共享档（EVIDENCE.md/TRACKS.md/台账/tr-audio/e0134）本窗**零触碰**（轮号与消费注记均归 TERRAIN-WATER-TABLE2-W/AUDIO-TAIL-EV 各窗；索引 token 归收班窗）。
- 新件：本任务记录（纯 LF）。工作件（blob 构造脚本/陈旧 blob/测试日志）留 `.local/terrain-water-table-w/` 不入仓（陈旧 blob 已删，防后窗误用）。
- 基准哈希：本窗零 REA job 零二进制分析，未触碰 War3.exe/Game.dll。

## 开工对账与避让（时间线）

1. 开工 fetch HEAD=269194a9＝调度基点＝origin/main 同点；台账末节（HEAD blob）轮 46＝取号轮 47；前棒 AUDIO-WATER-SLK-EV（sess_f1fc0d55）ListSessions+ReadSession＝idle 已卸出零复活撞车；同台账在途 AUDIO-ALERT-EV（sess_fe31cf7b）证据档互异零触碰。
2. 班中 origin 批量前移 269194a9→af5f684b（二十三笔：TERRAIN-WATER-TABLE2-W 四刀＋AUDIO-ALERT2-EV 续棒链＋AUDIO-TAIL-EV＋e0281 域链等）；提交前硬闸重 fetch 现读台账真身末节轮 56＝触发「范围已被并行窗消费」先例转对账核转。
3. 收班避让：盘面 M 件（battle/menu 台账、e0109/e0134/e0169/e0223/e0245/e0279/e0317/e0321/e0333、tr-battle/tr-prefs/tr-storm）与未跟踪件（battle-tail-ev／prefs-fill-ev 系）＝他窗在途，零触碰零卷入。
