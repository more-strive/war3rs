# HUD-SESSION-W：session_hud 腿二→发射面会话级接入（纯消费写码窗，2026-12-07）

## 目标

按对局台账 R140（HUD-W5，提交 d1c8ceb5）沿留接口交付「session_hud 腿二→发射面会话级接入」
（HUD-W5 任务记录未决⑦）：把已落的 `game_hud::emission` 发射面（八件已验收入口）接入
`bin/game_client/session_hud.rs` 会话级帧路径，使活会话帧真的产出 quad/命中记录（观察面用
记录/op 承载，零像素栅格化）。接线只走已验收模型入口，不新造行为语义。

## 证据 ID（查库先行，命中即引零重复取证）

- **E-0333**（docs/evidence/e0333.md）：消费注记三 (e) 屏上发射边界清单（三件入口）＋消费
  注记五（R140 账目：emission 八入口落库、显式输入域逐条登记）＋消费注记四（H4 站面/readout
  值域）＋§Q1 四读数站（H4）＋§Q2 建帧契约（盖/FPS·mem 锚）；勘误 K3（读数站门＝OBSERVER 格）。
- **E-0255**（docs/evidence/e0255.md）：会话三腿链（session_hud 既有模型）＋资源读数链；
  e0333 K3 改判后的腿三工程判据。
- **E-0244⑤**：`glue::mousehit::rect_contains`＝`FUN_6f0bd460` 闭区间命中（emission ② 消费）。
- **E-0111/E-0217/E-0224/E-0234**：字形发射 `render::frameui`（菜单线转录单源，本面只接线）。
- **E-0140①/E-0222③**：锚点九宫算术引擎原语（emission::anchor_point_px 公式级换算基）。
- **E-0005**：ui_scale 缺省 800 单尺度（frameui 选型 6 沿守）。
- **既有源码承载**：crates/war3/src/game_hud/emission.rs（661 行，R140 已验收）＋
  resources/{build_contract,stations,hover,tooltip_frame,tooltip}.rs ＋
  tests/battle_hud_e0333e.rs（14/14 在库）＋ tests/game_hud_session_e0255.rs（6/6 在库）＋
  bin/game_client/{session_hud,windowed,frame_run}.rs。
- 证据无空洞，零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。

## 资源/REA 依赖

- testdata/WarcraftIIIFrozenThrone（War3.exe sha256 487622df…、Game.dll e04d1716… 开工双核过）；
- testdata/DotA v6.83d.w3x（会话链语料，e0255 同门——缺失 panic 不静默绿）；
- ResourceBar.fdf 语料档直读（War3Patch 生效档，sha16 `88a62703a9a8a023`——build_contract 已钉）。

## 实现范围（证据契约）

**接入形态**（模块头契约四段式落 session_hud.rs）：

1. **EmissionInputs**＝发射显式输入域（逐字段证据锚）：`host_px`（资源条宿主矩形——屏上锚
   未取证＝显式输入，R140 登记）、`ui_scale`/`y_scale`（显式输入；缺席域不参与计算）、
   `provider`（GlyphProvider——栅格域归 fontraster 门＝显式输入）、`texts`/`colours`（四帧
   文本/色——调用方按站面组合）、`fps_text`/`mem_text`（FPS/mem 站格式化产物——正文逐句
   56/78 条沿留＝显式输入）、`mouse`（命中测试输入）、`cost_rects`（成本渲染矩形——ctor
   锚链未转录＝缺口登记显式输入）、`texture_of`（纹理解析闭包）、`tip`/`host_428_px`
   （tooltip 已构建面与 CGameUI+0x428 锚帧——构建体链承载未接线＝显式输入）。
   `EmissionInputs::absent()`＝显式缺席域（产品路径缺省：几何/字形/鼠标/纹理域均未收口，
   零发射记录如实）。
2. **SessionEmission**＝发射记录（op 记录承载，零像素）：string_rects/text_quads/fps_quads/
   cover_rects/hover_ops/cover_hit/tip/gaps＋`is_empty()` 结构性零发射判定。
3. **HudSessionLink::emit(&mut self, inputs) -> SessionEmission**＝组合器（ctor 链序承载）：
   ①string_frame_rects→②resource_bar_text_quads＋fps_mem_text_quads→③cover_rects＋
   cover_hit_step（先离后进、槽序首中）→④tip_quads。跨帧态挂 link：`cover_hover`
   （CoverHover 命中序——命中变化才派发）、`bind_covers(handler)`（cover_bindings 一次性
   绑定面，H9 建帧期序）。缺席域逐段如实：几何缺席＝rects/rects 域段零记录；tip 域不齐＝
   gaps 登记（`tip_env_incomplete`）零 tip。
4. **数值面→texts 组合**（未决⑦指向）：`station_texts(readout) -> [Option<String>; 4]`＝
   腿二数值面按 H4 站文本式组合（gold/lumber＝`format_u32`（H4 已验收入口，×10 读侧 /10
   已由 resource_readout 承载）；UpkeepText 帧2＝维护档文案（档位域 13/14+阈值表+键名接入
   C2 未消费＝缺席）、SupplyText 帧3＝食物 "%u/%u"（states 4/5/6 未入 CONSUMED_STATES 拷出
   面＝缺席）。colours＝调用方显式（站面色未钉域）。
5. **HUD-EMISSION 结构化行**：`emission_line(&SessionEmission)`（对齐 HUD-WIRING 行形；
   变化才打印同 wiring 抑制）。
6. **挂接点**：windowed.rs `ClientApp::frame`（wiring 块后，逐帧触点）＋frame_run.rs
   `finish_run`（退出段快照同触点）——缺省域 `EmissionInputs::absent()`＝接入点在身、
   域未收口如实登记；零像素栅格化红线沿守（quad/纹理记录＝观察面承载）。

**有意口径（不猜面，逐条登记）**：

- 产品路径缺省域缺席（provider/纹理表/鼠标读数/宿主矩形均未收口——winit `last_cursor`
  私有且 game_input/** 归 INPUT-W3 在途窗文件面零触碰；渲染域归渲染线消费窗）＝零发射
  记录＋行如实，非引擎语义断言；
- texts/colours 与鼠标/宿主矩形/tip 面全显式输入——验收向量由套件以显式域全供给驱动；
- 离开先于进入/槽序首中/±0 不在建模集＝R140 已登记口径沿守不重裁决；
- DrawQuad/HitRect/HoverOp/TipEmission 全为已验收入口产物类型，本窗零新行为语义。

## 验收输入/预期（新套件 battle_hud_e0333f；预期值机械解析自证据钉值）

- 会话级发射全链：real_session（DotA 语料门）＋显式投影（e0255 同法）→ apply → emit
  （显式域：host_px、合成 provider、mouse、texts=station_texts+显式 colours）→ 断言
  string_rects 位型（套件内 oracle 复算＝e0333e 同形）、text_quads 几何/色（帧序 Upkeep
  CENTER 余 RIGHT）、cover_rects 位型、命中记录 hover_ops 序（Deliver 5→Tooltip）。
- 命中环跨帧态：帧1 mouse 入盖 → Deliver{5}；帧2 mouse 离界 → Deliver{6}＋env 清悬停面；
  帧3 同位不重派发（CoverHover 跨帧保持）。
- 数值面→texts：readout.gold=500 ⇒ texts[0]="500"（H4 站式）；食物/维护缺席。
- tip 环：tf::lazy_get＋replay_build（e0333e 已验收入口）造帧→emit 出 tip 记录（背景纹理
  记录/行 quad/gaps）；域不齐＝gaps 登记。
- 缺席域：absent() → is_empty()＋行 absent 面。
- 挂接观察：HUD-EMISSION 行文本断言。
- 同域回归：battle_hud_e0333e／game_hud_session_e0255／game_hud_render_e0209／
  render_frame3d／battle_hud_e0333 系＋mousehit_e0244＋frameui 系＋game_hud_e0209 系。

## 未决项（沿留登记）

1. 产品路径四域收口（字形供给/纹理解析/鼠标读数/宿主矩形屏上锚）＝后续消费窗（栅格域归
   fontraster 门；渲染域归渲染线）；INPUT-W3 在途窗收口后可接 winit 光标读数（零触碰其
   文件面）；
2. FPS/mem 站正文逐句（56/78 条，HUD-W3 登记）；维护档文案（键名接入＝C2 沿留）；食物站
   states 4/5/6 快照拷出面扩容（CONSUMED_STATES 读域单一源；OBSERVER 格 11 显式不猜维持）；
3. cost_rects 补钉（成本 ctor 锚链，取证窗）后内化；tooltip 构建体链产品承载（CGameUI
   +0x1cc 惰取域）；
4. R140 沿留 1–6 维持（本窗未触）。

## 验证结果（聚焦口径，收班时回填）

- 新套件 `battle_hud_e0333f` **5/5**（identity_pins 身份钉 1＋会话级发射全链 1＋命中环跨帧态
  1＋tip 全链（命中→构建体→replay→tip 记录透传）1＋缺席域与结构化行 1；预期值＝EV3 两摘要
  LF 归一 sha256 身份钉＋ResourceBar.fdf 语料档直读 sha16＋已验收入口 oracle 基＋套件内笔位
  oracle；首跑全绿——unused import 一处测试侧自纠）。
- 同域回归（隔离树定向实跑）：`battle_hud_e0333` **28/28**＋`e0333b` **12/12**＋`e0333b_pins`
  **0/0**＋`e0333c` **16/16**＋`e0333d` **18/18**＋`battle_hud_e0333e` **14/14**＋
  `game_hud_session_e0255` **6/6**＋`mousehit_e0244` **14/14**＋`frameui_e0216` **6/6**＋
  `frameui_slotquad_e0222` **2/2**＋`frameui_texture_e0223` **9/9**＋`game_hud_e0209` **8/8**＋
  `game_hud_render_e0209` **2/2**＋`game_hud_world_e0209` **3/3**＋`render_frame3d` **8/8**＋
  `game_client_entry` **11/11**（bin 子进程面——finish_run 新 HUD-EMISSION 行不断言面零破）
  ＋lib `game_hud::` **19/19**（903 filtered）。
- `cargo check -p war3 --all-targets` EXIT=0（Finished 1m25s）；触及件警告面＝
  `battle_hud_e0333f.rs`/`windowed.rs`/`frame_run.rs` 零警告；`session_hud.rs` 新增测试
  承载面（bind_covers/hover_env_mut/is_empty/station_texts）在 e0255 目标（`#[path]`
  include、该测试未消费）下 dead_code 警告＝HEAD 既有 cfg_attr 面（with_observed_slot/
  result_applied 同款在案）——e0333f 全消费，如实登记非新形态。
- rustfmt 四触及件 clean（session_hud.rs CRLF 保持——rustfmt 翻 LF 后恢复）。
- **全量未跑（多窗口令 2026-12-05）**；主目录 lib 编译被 INPUT-W3 在途件
  `game_input/selection_commit.rs`（SweepState 缺 path 字段中间态）挡——全部取数走隔离树
  （git archive HEAD=3d048bbc＋本窗四文件叠加、独立 target、testdata Junction）。

## 账目

e0333.md 消费注记六（直列 CRLF 追加）＋EVIDENCE E-0333 行开发 token（BLOBFILE 自提交时
HEAD 字节构造）＋TRACKS TR-BATTLE R142 段（BLOBFILE 同法）＋对局台账 R142 节（BLOBFILE
同法）＋任务记录（本档，工作树直列）。号位史：开工（HEAD=3d048bbc 末节=R141）认领 R142。
