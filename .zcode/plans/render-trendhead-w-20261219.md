# RENDER-TRENDHEAD-W 任务记录（render 台账 R224·消费落码窗·2026-12-19）

## 目标

tr-render 可写刀行两件未落码面：
1. **E-0288 趟容器头公式**（索引「未开发（容器头公式可写）」）——对账认定已被
   2026-12-10 render-lays-e0288 窗消费（`e0288.md` 消费注记在档：
   `render/drawpass/lays.rs`＋套件 `drawpass_lays_e0288` 9/9；EVIDENCE.md E-0288
   开发行已记「三体等价核+四站同址门+LAYS 带落码 12-10」）。本窗**零重做**，
   仅对账翻面（tr-render 可写刀行同步翻「已落」）。
2. **E-0291 装配**（索引「待消费（装配材料齐）」）——本窗落码消费。

## 证据 ID 与依赖

- **E-0291**（主契约）：事实① flush 薄编排（FUN_6f139800 六行＋计数复位对
  {0x6fbc6bac,0x6fbc6bbc}＋帧驱动三站 callers {0x6f1c2c70,0x6f3681c0,0x6f737690}）；
  事实② q2 walker（FUN_6f138210：预算 min(.,10000)＋0x18 步指针表 0x6fbd0828
  ＋qsort FUN_6f1378d0＋六 case 分发 {0..5}＋每记录尾 FUN_6f13a9b0）；事实③
  批式装配链（FUN_6f13a390：材质对象 param+0x38→趟环 0x2c 步跳过环→首可见趟
  FUN_6f137bd0 色算→local_8+3 门→FUN_6f13ac00+FUN_6f138ee0→段环
  {[EDX+0xc8]/[EDX+0xcc]/游标 [EDX+0xe0]，每段 {FUN_6f0e3550→游标+=count×2→
  FUN_6f13a830→FUN_6f0e3640}→尾 FUN_6f0e3670}）。
- raw：`evidence/raw/out-20261119002526-e0291b-walkers-hl1x.json`（FUN_6f138210
  1014B／FUN_6f13a390 1169B 伪码逐句＝转录母本）；e0274a raw（FUN_6f137bd0
  754B 色算体核对）。
- 复用既档消费面（引用不重证）：`drawpass::pass_color`（E-0274 事实③）/
  `drawpass::q2_compare`（FUN_6f1378d0）/`drawpass::batch_mergeable`
  （FUN_6f13ac70）/`drawpass::draw_order_bands`（E-0291 事实① walker 序，11-28
  追刀⑥已落）；`FUN_6f13ac00` 定谳=E-0234 事实⑥（12-03 纯纹理通道装载器，
  e0291 未决①闭）；设备三提交=E-0268 槽 27/29 族。
- Game.dll sha256 e04d1716…0c3a（证据契约面；本窗零取证零启动）。

## 实现范围

- 新建 `crates/war3/src/render/drawpass/batch.rs`（纯数据零 wgpu）：
  - 事实①：锚面（FN_FLUSH/FN_BATCH_STATE_RESET/FLUSH_RESET_COUNTERS/
    FLUSH_CALLERS）。
  - 事实②：`q2_budget`/`q2_dispatch`（六 case＋case5 虚调 Q2_CASE5_SLOT_OFF=
    0xc）/`q2_walk_plan`（先预算截断后排序；越界类型码 `case=None` 留步——
    伪码 switch 无 default 但复位尾在 switch 外恒调）/域锚常量。
  - 事实③：`first_visible_trip`（跳过环＋越界断言）/`trip_color_of`
    （pass_color 组合形：条目 dword0 [B,G,R,A]×标量 +4/+5/+6 [×B,×G,×R]→
    RGB 配对一次落位）/`batch_alpha_gate`（local_8+3）/`BatchEmissionStep`
    （SubmitIndices/DrawVisibleTrips/Slot29Submit/TailFlush）/
    `batch_draw_plan`（全链＋三早退支）/`draw_path`（batch_mergeable 复用）/
    域偏移锚常量。
- `drawpass.rs` 挂 `pub mod batch`（2 行）。
- 新套件 `crates/war3/tests/drawpass_batch_e0291.rs`（锚钉值/q2 计划序+预算
  截断+越界码留步/跳过环/越界断言/段环游标×2+发射序+三早退支/路径分派/
  菜单双模型语料单段计划+分派/恒等白锚）。
- **零行为接线**：产品 wgpu 路径以预建索引缓冲/单部件 draw_indexed 承载单段
  语料同形发射；批式计划=数据面单一源，设备层窗按需消费。
- **读法精化（登记）**：e0291.md 事实③「FUN_6f13ac00(索引流+趟*0x2c)」基址
  标签经 raw 复读=趟数组基+首可见趟×0x2c（首可见趟记录指针；iVar5 在该两站
  后才重赋值索引流基）。历史节原文不回改，消费注记正引。

## 对账与世系（含撞号让号）

- 开工 fetch 后 HEAD==origin/main==4aff0b16d＝调度基点（零前移）。
- **撞号让号（先落库保号、后落让号）**：班中收尾前 fetch 发现
  RENDER-SDBHOST14-EV 同会话续棒三先落库保号 **1b6cac48c（台账 R223）**并已推
  origin/main——其面＝SDBHOST 宿主取证（R222 沿留①②③闭合：0x6f0a1f40 E8
  11 站宿主面全表＋0x6f0cab80 E8 7 站宿主面＋层三 own-body 三件），与本窗面
  （E-0291 装配落码）**零交集核证**（其 crates/ 零触碰、EVIDENCE.md 零触碰、
  e0291.md 零触碰、其沿留移交五件全为宿主 own-body 面与本刀零重叠）。本窗
  **让号 R223→R224**，本地 ff 到 1b6cac48c 后在其上重建账目。
- 件名谱 batch_e0291 全库空闲；EVIDENCE.md E-0291 行未被任何在途窗触碰。
- E-0288 面=12-10 窗已消费→对账翻面零重做；E-0291 面=查库确认未消费
  （EVIDENCE 开发行仅「刷新序落码 11-28」；e0291.md 无消费注记）。
- 盘面他窗在途件（MENU-CSCREENS-W：glue/evtrt.rs、glue/mod.rs、
  menuflow/sp_profile.rs M＋glue/bnet_state.rs、glue/credits_launch.rs、
  glue/evtrt/realm_mode.rs、menu_cscreens_e0273.rs 等新件；sdbhost20 两件幻影
  M）零触碰零卷入。

## 未决项（沿留移交 R225 起）

1. q2 类型码 1..4 四体 own-body（FUN_6f198c00/6f19dff0/6f19bc20/6f13a0b0）
   ＝e0291 未决2，按需域窗。
2. case5 虚调精确间接深度＝asm 不在档，零新 job 不复核（U2）。
3. 引擎 qsort 等键序＝产品稳定排序为确定性选择，非证据钉值（U3）。
4. 段表 mode 域消费点＝设备域槽 27 族既档（FUN_6f13a390 环内不读，U4）。
5. 设备三提交 GL 调用形＝计划步承载（E-0268 既档引用，设备层窗按需，U5）。
6. e0274 未决①②（段数组/趟记录写方、filter→blend、帧字节数组求值域写方）
   承原样。

## 验证结果（只认实际命令输出；全量未跑〔多窗口令 2026-12-05〕）

- `cargo test -p war3 --test drawpass_batch_e0291`：**9 passed / 0 failed**。
- 同域回归：`drawpass_e0274` **5/5**＋`drawpass_lays_e0288` **9/9**＋
  `model_mesh_segments_e0285` **10/10**＋`menu_queue_bands_e0303` **5/5**＋
  `menu_band_order_e0274` **11/11**。
- `cargo test -p war3 --lib drawpass`：**13 passed / 0 failed**（含本刀 lib
  测试 3 件；首跑红 3 笔＝测试字面量 u8 推导编译期溢出 deny——u32 化修复，
  机器读数为准）。
- `cargo check -p war3 --lib`：EXIT=0。
- `rustfmt --check` 触及三件（batch.rs/drawpass.rs/drawpass_batch_e0291.rs）
  绿；drawpass.rs blob=LF 盘面=LF 零行尾污染（diff 2 insertions）。
- `cargo test -p war3 --test evidence_index_format`：**6 passed / 0 failed**
  （触 EVIDENCE.md 加跑；首跑红=HEAD 既有两笔超限红——E-0264 开发列 119>100
  ／E-0335 增补列 186>160，**非本刀面**：按门处方「较早的段迁详情档，格内留
  最新段」机械勘正，被裁段在 e0264.md（消费注记八 L354/UPRES-W 全文）与
  e0335.md（INPUT-W 六件/EV3/W3/W4/battle_input_e0335）全在档，MOUSE-SELECT-W
  12-18 最新段保留；超限归因=CMDBAR-CORE-W（eef65c9ca）后续 token 增长与
  MOUSE-SELECT-W（b9db7b9b2）段追加；本刀 E-0291 行开发列 37 字合格；勘正
  后 6/6 绿）。
- 零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零
  unicorn/执行台。

## ff 后复跑（基点 1b6cac48c·全部实跑）

- `cargo check -p war3 --lib`：EXIT=0（12.70s）。
- 六套件同跑：`drawpass_batch_e0291` 9/9＋`drawpass_e0274` 5/5＋
  `drawpass_lays_e0288` 9/9＋`menu_band_order_e0274` 11/11＋
  `menu_queue_bands_e0303` 5/5＋`model_mesh_segments_e0285` 10/10＝**49/0**。
- `cargo test -p war3 --lib drawpass`：**13 passed / 0 failed**。
- `rustfmt --check` 三件 CLEAN。
- `evidence_index_format`：6/6（见上）。
