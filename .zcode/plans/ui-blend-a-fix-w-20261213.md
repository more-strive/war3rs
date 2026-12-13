# UI-BLEND-A-FIX-W 任务记录（render 台账第 83 轮，2026-12-13）

## 目标

消费 tr-render 待取证⑨在档面（E-0223 未决⑤a 延伸，第 115 轮 LMCREATE-W 登记）：带纹理
BLEND quad 的 α 通道自混渗漏——mode 2 管线 α 通道沿档 2 单式写 α＝`a²+d(1−a)`，经产品两
段合成（UI 画入透明目标→`quad::with_blend` `(ONE, ONE_MINUS_SRC_ALPHA)` 叠场景）后每个
半透像素渗漏 `a−a²`（最大 25% @a=0.5）的 3D 场景。修法＝把第 115 轮合成纯色载体管线
（`SOLID_FILL_BLEND_MODE=0xff`＋α `(ONE, ONE_MINUS_SRC_ALPHA)` 覆盖累加）推广到带纹理
BLEND quad，并重制受影响锚。

## 证据 ID 与依赖（查库先行，零 REA job 零新 E-ID）

- **E-0223 消费注记六（2026-12-06 LMCREATE-W）**：载体管线先例＋沿留登记原文「带纹理
  BLEND quad（文字反锯齿边、贴图 α 边）仍沿档 2 单式写 α＝`a²+d(1−a)`，经两段合成后每
  个半透像素渗漏 `a−a²`（最大 25% @a=0.5）的 3D 场景——与本载体管线同式可修，但会改注
  记五语义锚（α=128→191）与全 UI 边缘像素锚，须渲染线单刀重制锚（未决⑤a 延伸）」＝本
  窗消费对象；α 因子定性「不是原版状态取证值（原版单段 GL 直写不透明帧缓冲，无目标 α
  合成语义），是产品两段合成架构下 RGB 等价的充要条件（目标 α＝覆盖度 `1−Π(1−a_k)`）
  ——产品内建承载注记」＝本窗延伸同一框架到带纹理 quad。
- **E-0223 消费注记五（2026-11-20 w47）**：mode 2 语义锚（α=128→α 通道自混 191＝
  `255·af²+255·(1−af)` GPU 实测自洽；α=0/2 discard；α=255 直写；双路径逐位）＝本窗重制
  的锚面；RGB 方程 `src·a+dst·(1−a)` 与 alpha test `GL_GREATER 4/255` discard＝保持不变
  面。
- **E-0234 六表族**（`blend_pair_e0234`/`alpha_test_ref_e0234` 单源）：档 2 RGB 对
  `(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`＋alpha test ref 4＝**引擎真值面，本窗不动**；α 通
  道因子不在引擎取证值域（同注记六定性）。
- **E-0223⑤**：mode 生产端 {0,2} 枚举域、纹理不透明位→0/含 α→2（menuflow
  `refresh()`/`append` 等价判据承载）＝mode 分派面，本窗不动。

## 证据契约（写码前钉死）

1. **RGB 通道**：`(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)` 加法（E-0234 `blend_pair_e0234(2)`
   零桥钉值）——修后逐字节不变。
2. **alpha test**：`out.a <= 4/255` discard（E-0234 `alpha_test_ref_e0234(2)`）——修后
   逐字节不变（discard 判据用片源 α，与目标 α 写法正交）。
3. **α 通道**（产品内建承载，注记六框架延伸）：`(ONE, ONE_MINUS_SRC_ALPHA)` 加法＝目标
   α 累计覆盖度 `a_s+a_d(1−a_s)`；数学必要性＝两段合成 `T.rgb+scene·(1−T.a)` 与原版单
   段 GL `src·a+dst·(1−a)` 对任意场景相等的充要条件是 `T.a=覆盖度`（注记六在档推导）。
4. **载体档（0xff）**：blend 状态与修后 mode 2 全同（RGB 对同、α 对同、alpha test 同）
   ——哨兵值与分派表保留（生产端语义分层：载体=顶点色承载半透、mode 2=载荷 α 承载半
   透；E-0085② 枚举域哨兵不在 `0..5`）。

## 验收输入/预期（机械重算）

### A. `render_direct_e0216::blend2_mode_semantics_e0223_e0234`（α 阶梯 4×1，底
(10,20,220,255) 不透明 mode 0，前景 RGB=(200,40,80) mode 2，af=128/255）

| 锚 | 修前 | 修后（预期） | 依据 |
|---|---|---|---|
| col0（α=0） | (10,20,220,255) | 同左 | discard 不变 |
| col1（α=2） | (10,20,220,255) | 同左 | ≤4/255 discard 不变 |
| col2 RGB | exp(200,10)/exp(40,20)/exp(80,220)±2 | 同左 | RGB 对不变 |
| **col2 α** | 191（自混 `255af²+255(1−af)`） | **255**（`128+255·127/255=255`，覆盖累加不透明底全盖） | 本刀 |
| col3（α=255） | (200,40,80,255) | 同左 | 直写不变 |
| 双路径 | 逐位恒等 | 同左 | 同管线选择两路径 |

**新增空底臂**（前景 quad 单独入透明目标）：col2 RGB=(100,20,40)±2（`src·a`）、
**α=128**（修前单式=64＝判别锚：64≠128 唯一区分覆盖累加与自混）；col3=(200,40,80,255)、
col0/col1=清屏 (0,0,0,0)。

### B. `menu_lmcreate_widgets_e0325::t6` 对照臂（mode 2＋不透明 solid_white 载荷＋顶点 α=0.6）

| 锚 | 修前 | 修后（预期） |
|---|---|---|
| 叠底 al2 | ≈194（`255(0.36+0.4)`） | **255**（`0.6+1×0.4`） |
| 空底 a02 | ≈92（`255·0.36`） | **153**（`255·0.6`＝载体档同值） |
| `(255−al2)>55` | 绿（渗漏演示） | 翻转 `<3`（零渗漏确认） |
| `al > a02+55` | 绿 | 绿（255>208；语义句改为「档 2 归一载体语义」） |

对照臂语义重述：修前对照臂演示「档 2 单式渗漏」；修后档 2 与载体档 α 语义归一，对照臂
改证「带纹理 quad 修后同载体覆盖累加」（修前值 194/92 留注释作历史记录）。

### C. 单调安全面（预测绿，实测核验）

- `frameui_e0216` SP/OK 包络锚：α_new ≥ α_old（同 dst 同 src）；采样点邻域含透明纹素
  （dst=0）时 α_new=src_a 恰落 [min,max] 包络内；α>0 覆盖计数单调不减（上界=矩形并集
  不变）。
- `frameui_texture_e0223` 按钮锚：内域 α=255 单调保持；角透明=discard 不变；RGB 步差
  断言不涉 α。
- 其余全谱（HUD ALPHAKEY mode 1 走不透明管、`texture_modes: Vec::new()` 套件、载体档
  T6 主臂、世界/地形/模型、字体 mode 0）＝不触 mode 2，零影响（已逐一 grep 排查）。

## 实现范围

- `crates/war3/src/render/frameui/backend.rs`：`blend2` α 分量
  `(SrcAlpha, OneMinusSrcAlpha)`→`(One, OneMinusSrcAlpha)`；文档注记五处同步
  （SHADER_FS_PLAIN_BLEND 档注、FramePipeline 结构注、pipeline_blend2 字段注、建管注
  、载体注「未决」句收口）。
- `crates/war3/src/render/frameui.rs`：`DrawList::texture_modes` 档注＋
  `SOLID_FILL_BLEND_MODE` 档注「渲染线未决」句收口（延伸登记）。
- `crates/war3/tests/render_direct_e0216.rs`：blend2 测试锚重制＋空底臂新增＋档注更新。
- `crates/war3/tests/menu_lmcreate_widgets_e0325.rs`：t6 对照臂重制。
- 账目：`docs/evidence/e0223.md` 消费注记七（纯 LF 追加）＋render 台账第 83 轮节＋
  `docs/tracks/tr-render.md` 前沿行＋本件。

## 未决项

- frameui_e0216 SP/OK 包络锚单调论证为推导面（包络含不透明纹素时 α_new 可能触上界
  255≠包络 max）——以实测为准，红则按包络语义重制（预期 C 类）。
- 引擎侧 α 写法证据（UI 批 flush 体 AlphaMode→GL 状态 setter）＝E-0223 未决⑤a 本体
  维持沿留（零体）；本窗只消费注记五/六已登记的方程面与产品承载框架，方程面零猜测。

## 验证结果

定向（全量未跑〔多窗口令 2026-12-05〕）：

- `cargo check -p war3 --lib --features render` EXIT=0（8s 级增量）。
- `render_direct_e0216` **21/21**（blend2 语义锚 191→255＋空底判别臂 α=128；班中两笔
  自身笔误：空底臂 quad 纹理下标 1→0〔TextureMissing 实报＝WARP 活跃证明〕；rustfmt
  折行归一当场应用）。
- `menu_lmcreate_widgets_e0325` **6/6**（t6 归一臂 255/153；载体主臂零变化）。
- `frameui_texture_e0223` **9/9**（真档按钮面 EdgeFile α 边＝单调安全实核）。
- `frameui_e0216` **6/6**（SP/OK 包络面 mode 0 零涉；零 skip）。
- `game_hud_render_e0209` 2/2、`render_frame3d` 13/13、`font_pixels_e0235` 3/3
  （`--features render+fontraster` 门内）、lib `frame_composition` 2/2。
- **继承红三件非本刀因果如实登记**：`render_game_frame` 2 红＋`render_world_hud_combined`
  2 红＝`std::env::temp_dir()` 根写拒绝 code 5（2026-12-10 环境护栏既知，R245/R200/R289
  同报；setup 阶段写盘红在渲染前）；`game_host_chain_e0212_e0209` 编译红＝PlayRequest 增
  `game_type_flags`（R191 `218ceacb`）未同步该套件（R200 台账已载同族移交欠账）。
- rustfmt 触及四件幂等 CLEAN（render_direct/lmcreate 首跑 DIRTY 应用后复检 CLEAN）。
- 行尾守恒：backend.rs w/crlf 检出形（blob LF、i/lf）＝checkout 原形保持；frameui.rs/
  render_direct_e0216.rs/menu_lmcreate_widgets_e0325.rs/任务记录＝w/lf CR=0；e0223.md/
  台账盘面纯 CRLF 追加（CR==LF 断言内置）；tr-render CR=0、恰 2 行变更（L8 待取证⑨收口
  注记＋L11 前沿行手术）断言内置。

## 账目

- `docs/evidence/e0223.md` 消费注记七（盘面 CRLF 追加 +3280B/blob 经 clean LF）。
- `.zcode/plans/worldrender-parity-ledger.md` 第 83 轮节（同形 +3570B）。
- `docs/tracks/tr-render.md` 前沿行手术：第 83 轮置顶·第 82 轮降前序（`⓪当前前沿——`→
  `前序 w44 第82轮＝` 剥头保体）·滚动链原样·L8 待取证⑨句收口注记。
- 本件（LF 新件）＝探针/账目脚本留 `.local/ui-blend-a-fix-w/` 不入仓。
