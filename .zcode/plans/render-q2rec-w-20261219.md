# 任务记录：RENDER-Q2REC-W（render 台账 R230·消费落码窗）

- 日期：2026-12-19（GLM-5.3-Flash 派工窗）
- 模型：GLM-5.3-Flash；调度基点 HEAD=3709dd571（RENDER-Q2WIRE-EV＝台账 R229）

## 目标

消费 E-0291 取证注记三（R229＝3709dd571，RENDER-Q2WIRE-EV）已闭合的「q2 类型 5
记录生产方写方域」取证，把产品承载落 `crates/war3/src/render/drawpass/batch.rs`
同域（R227/R228 前例形态：锚常量＋计划级纯数据函数），零码外取证零新 REA job。

## 证据 ID 与依赖

- 主面：E-0291 取证注记三（e0291.md）；摘要 `evidence/summaries/render-q2rec-prod-ev.txt`
  （sha256 1dd9755b…4850 双跑同哈希）；探针 `evidence/parsers/probe_render_q2rec_prod_ev.py`
  247/247。
- 随刀勘正母本（查库命中·零新 job）：raw `evidence/raw/out-20261118102644-e0274d-submit-sort-zb0y.json`
  ——比较器 FUN_6f1378d0 伪码键域 `*(int *)`（有符号）＋视距²域 `*(float *)`；
  E-0274 事实④既有 prose 只写「键升序」未钉符号性。
- 既档 join：e0268（ctx+0x970 旗域；pass 分派 case7=FUN_6f714040 水体；tile 地面
  pass ctx+0x110/0x114 同对域）、e0300 事实④（FUN_6f737960=层环单层绘制；水体提交
  FUN_6f714040 经 FUN_6f726500 读球心）、E-0234 事实⑥（0x6f13ac00 定谳·不触）。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致。

## 实现范围

1. `batch.rs` R229 段（模块头续笔＋常量＋计划）：
   - 追加体域：`FN_Q2_APPEND`/`Q2_APPEND_EXTENT`/`Q2_APPEND_RET_STA`/`Q2_BAND_CAPACITY`/
     `Q2_BAND_GRANULARITY`/`Q2_VIEWPOINT`/`FN_Q2_GROW_QUERY`/`FN_Q2_GROW_BAND`/
     `Q2_APPEND_CALLERS`（E8 恰 5 站）/`Q2_APPEND_KIND_SOURCES`（kind 谱 {0,1,2,3,4}·无 5）/
     `Q2_RECORD_BASE_REFS`（带基 abs census 恰 4 站·0x6f9449b0 沿留站登记不展开）。
   - 生产体域：`FN_Q2_PROD_TYPE5`/`Q2_PROD_TYPE5_EXTENT`/`Q2_PROD_TYPE5_RET_STA`/
     `Q2_PROD_KEY_STAGING_STA`/`Q2_PROD_KEY_WRITE_STA`/`Q2_PROD_TYPE5_WRITE_STAS`（六域写站表）/
     `Q2_PROD_TYPE5_CALLER_STA`（唯一 caller 0x6f7140ba）。
   - 水层域：`FN_WATER_LAYER_PASS`/`WATER_LAYER_PASS_EXTENT`/`WATER_LAYER_GATE_STA`/
     `WATER_LAYER_COUNT_OFF`(0x30c)/`WATER_LAYER_CELL_COUNT_OFF`(0x110)/
     `WATER_LAYER_CELL_TABLE_OFF`(0x114)/`FN_CELL_WORLD_POS`/`WATER_LAYER_GETPOS_STA`/
     `WATER_LAYER_KEY_STA`/`WATER_LAYER_KEY`(0xffffff9c=−100 有符号读)/`WATER_LAYER_FN_PUSH_STA`/
     `FN_WATER_LAYER_SHELL`/`WATER_LAYER_SHELL_EXTENT`/`WATER_CELL_WATER_INSTANCE_OFF`(0x90)/
     `FN_WATER_LAYER_DRAW`（e0300 事实④既档 join）。
   - 计划：`Q2Type5Record` 六域布局（0x18 步全幅＝kinds 0..4 四域面零写站对偶）＋
     `walker_projection()`（4 dword 投影·+0xC=fn 直字段分域）＋`q2_type5_produce`＋
     `WaterLayerSubmissionStep`＋`water_layer_submission_plan`（旗门 None→层环
     [ebx+0x30c]−1 倒计 js 退×cell 带→键恒 −100/fn=转发壳/ecx 参=cell/edx 参=层序）。
2. **随刀勘正＝`drawpass.rs q2_compare` 键符号性**：R6「q2_compare 键升序⇒水层先于
   一般键提交」只在键域有符号序下成立；raw e0274d 伪码键域 `*(int *)` 实读＝有符号，
   与本实现原 u32 无符号读形相抵（无符号序 0xffffff9c 居末＝水层反而最后）——勘正为
   有符号键序 `(a.key as i32).cmp(&(b.key as i32))`；视距²域非负浮点与位序同构，产品
   保持位序读形（raw 为 `*(float *)`·等键序=U3 承原样）。任务书范围边界「q2 记录 4
   dword 排序面已落不扩」按**勘正**（非扩张）执行：修正由本刀消费面（R6 水层键序断言）
   直接证伪的既有读形，勘正母本 raw 为 E-0274 既档、零新取证；小键域零行为差（原
   内建测 q2_ordering 及同域套件全数复跑绿）。
3. 测试：`tests/drawpass_batch_e0291.rs` 增 r229_* 六测（追加体锚钉/生产体＋水层 pass
   锚钉/生产计划/水层计划/视距²越界 panic/键序闭环端到端）。

## 范围边界（不触）

- q2 记录 4 dword 排序面不扩（仅符号性勘正·见上）；case1/case3 已落不重做；
- 门值语义＝运行期他机（R229 沿留①·不实现）；
- 0x6f9449b0 非对齐域读站＝Q2BAND 域窗（另窗面·census 常量里原样登记不展开）；
- 五登记体子对象带业务名＝Q2BAND 域窗；
- 视距² xmm 逐站舍入序不在 R229 机读面＝计划显式入参（`view_dist_sq` 位型）承载，
  位精确域窗沿留。

## 验证结果（实际输出）

- `cargo test --workspace --test drawpass_batch_e0291`：**25 passed; 0 failed**
  （R228 基线 19＋r229_* 六测；rustfmt 后复跑同读数）。
- 同域回归五套件：drawpass_e0274 5/0＋drawpass_lays_e0288 9/0＋model_mesh_segments_e0285
  11/0＋menu_queue_bands_e0303 5/0＋menu_band_order_e0274 10/0＝**40 passed; 0 failed**。
- `cargo test -p war3 --lib drawpass`：**13 passed; 0 failed**（含 q2_ordering——符号性
  勘正小键域零行为差直证）。
- `cargo check -p war3 --lib`：EXIT 0。
- 触及三件 `rustfmt --check`：CLEAN（首轮 --check 红三笔＝格式串花括号转义/漏
  FN_WATER_LAYER_DRAW import/Q2Type5Record 未用 import——当场修·记忆坑族复证）。
- **全量未跑〔多窗口令〕**。

## 对账

- 开工 fetch 后 HEAD==origin/main==3709dd571（调度基点一致·零前移）。
- 台账末节现读第 229 轮；「第230轮」pickaxe 全库零命中；「RENDER-Q2REC」全库零命中
  ＝任务面未被并行窗/Codex 消费。
- sentinel clean；盘面他窗在途件（e0273.md/tr-glue.md/sdbhost20 两件幻影 M＋
  CINEWIRE-EV3 三件未跟踪）零触碰零卷入。
- 并行避让：RENDER-Q2BAND-EV（同批·0x6f9449b0 cc-run 域窗＋五登记体子对象带·e0291.md
  取证注记四＋台账取号可能撞——先落库保号后到让号·e0291.md 只写本窗消费注记节）；
  BATTLE-CINEGATE-EV4／MENU-MAPLIST-EV 面零交集；Codex 窗零触碰。

## 未决项（沿留移交）

1. 视距² xmm 逐站舍入序＝位精确域窗（R231 起按需取证窗）。
2. 0x6f9449b0 非对齐域读站全形＝Q2BAND 域窗（同批并行窗认领）。
3. 五登记体子对象带业务名＝Q2BAND 域窗（同上）。
4. 转发壳 ret 形态/水层 pass ret 站不在 R229 机读面（extent 内·ret_cc15）＝沿留。
5. case1 发射器门值 float 业务语义＝运行期他机（R229 沿留承原样）。

## 账目

- crates/war3/src/render/drawpass/batch.rs（R229 段）
- crates/war3/src/render/drawpass.rs（q2_compare 勘正）
- crates/war3/tests/drawpass_batch_e0291.rs（r229_* 六测＋头注释）
- docs/evidence/e0291.md（消费注记三·BLOBFILE）
- docs/tracks/tr-render.md（前沿 R230 置顶＋可写刀行 token·BLOBFILE）
- .zcode/plans/worldrender-parity-ledger.md（R230 节·BLOBFILE）
- docs/EVIDENCE.md（E-0291 行开发/增补列·mixed blob 行级替换·BLOBFILE）
- 本记录（新件·工作树形）
- 工作件：.local/render-q2rec-w-r230/（blob 构造脚本＋blobfile＋日志·不入仓）
