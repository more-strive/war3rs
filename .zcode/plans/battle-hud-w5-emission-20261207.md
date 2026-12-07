# battle-hud-w5-emission-20261207（HUD-W5 纯消费写码窗；对局台账 R140）

## 目标

消费 `docs/evidence/e0333.md`「消费注记三（2026-12-06 HUD-W3 纯消费写码窗；对局台账 R123）」(e) 屏上发射边界清单三件（HUD-W3 明示的「屏上发射窗」入口）：

1. **①String 帧矩形→CSimpleRender 绘制→字形 quad**：语料锚 `FDF_ANCHORS`＋写站缓冲 `write_text`（`game_hud::simple_render`）既有承载上接线出 quad；
2. **②盖＝可点区域接入命中测试**：`CoverGeometry`＋`CoverBind`（`game_hud::resources::build_contract`）；
3. **③tooltip 帧按 `final_layout` 出 quad**（`game_hud::resources::tooltip_frame`）。

屏上 quad/帧域按证据契约落模型与发射面；像素只做确定性数值统计，禁视觉模型/OCR/截图观感推断；渲染观察面用 op/quad 记录承载（先例＝HUD-W3 四模块与 SPLAT-W2 FrameOutcome 站清单）。

## 台账号位

R140（号位史：开工认领 R138（当时台账末节＝R137）；班中 HEAD 两度前移——65ce2bfd E0292-W 先提交保号 R138、9a57c1f8 JGAP-Q4-W 保号 R139，本窗按先落保号/后到让号改 R140）。

## 证据 ID 与查库记录（查库先行、命中即引零重复取证）

- 主证据：E-0333（`docs/evidence/e0333.md`）——增补（HUD-EV2，R107）契约 C1–C6（HUD-W2 已消费，直接引用不重取）；增补（HUD-EV3，R117）Q1/Q2/Q3（HUD-W3 已消费，本窗消费其屏上发射入口清单 (e)）；消费注记一（R106）/二（R111）/三（R123）/四（R133）；勘误候选 K1–K10 处置面。
- 同域既有单源（零重转录）：`game_hud::simple_render`（写站 FUN_6f0c1020 五步＋`text()` 缓冲读面）；`game_hud::resources::build_contract`（FDF_ANCHORS/盖几何 COVER_WIDTH_BITS 0x3d933333·COVER_HEIGHT_BITS 0x3c99999a/绑定 (5,6)/FPS·mem 锚）；`game_hud::resources::stations`（H4 读数站文本/色域——发射面文本输入域）；`game_hud::resources::hover`（H9 enter/leave＋handle 三门——Deliver op 先于 handle 门面为既有已验收模型序，e0333 `h9_cover_hover` 同形）；`game_hud::resources::tooltip`（C1 build/TooltipOp）；`game_hud::resources::tooltip_frame`（TipFrame/replay_build/row_set/final_layout/handle 四门）；`glue::mousehit::rect_contains`（E-0244⑤ FUN_6f0bd460 闭区间谓词——菜单线单源）；`render::frameui::text`（E-0217/E-0224/E-0111/E-0234 字形发射面 GlyphProvider/text_markup_quads_e0224_anchored/font_pixel_height_e0224——菜单线单源）；`fdf::layout::anchor_x/anchor_y`（E-0140①/E-0222③ 九宫点求值——发射面像素算术的对拍 oracle）。
- 字形/文本发射链证据归属菜单线，本窗只接线不重转录；CSimpleRender 侧发射链逐句同一性＝(e) 入口清单登记面（沿留注记）。
- FDF 语料档 `UI\FrameDef\UI\ResourceBar.fdf`（War3Patch 生效档，sha16 `88a62703a9a8a023`，1584B）——本窗新消费语料面：三 INHERITS 帧 JUSTIFYRIGHT／Upkeep JUSTIFYCENTER＋Width 0.07578125／全四帧无 FontJustificationV（⇒ Top＝构造清零面 0，E-0224②）；新增常量 `FDF_JUSTIFY_CENTER_SLOT`/`FDF_JUSTIFY_V_UNDECLARED` 入 `build_contract`（语料档直读钉定，套件独立复核）。

## 资源/REA 依赖

零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID（纯消费）。语料档经 `war3::mpq`（War3Patch.mpq）运行期直读（套件内）。消费摘要＝`evidence/summaries/e0333d-hud-ev3-{static,emu}.txt`（LF 归一 sha256 `990e88da…`/`cb76e98f…` 身份钉入套件 `identity_pins`）＋`evidence/summaries/e0333c-tooltip-static.txt` §6（语料键值行机械截取）。

## 实现范围（落点）

- `crates/war3/src/game_hud/emission.rs`（新，660 行）：
  - **锚点像素算术**：`FrameAnchor`（own/rel 点＋相对偏移）、`anchor_point_px`（E-0140①/E-0222③ 公式级 y-down 像素换算：列 id%3、行 id/3、y 取负折返）、`rect_from_point`（own 点＋宽高→矩形）、`argb_to_rgba`；
  - **(e)①**：`FrameText`＋`frame_text_quads`／`resource_bar_text_quads`（四 String 帧：FDF_ANCHORS TOPRIGHT 单点形→矩形；Upkeep Center＋宽 0.07578125、余 Right、宽未声明＝矩形宽 0 承载＋折行宽无穷；垂直 Top；色＝H4 域输入）＋`string_frame_rects`＋`fps_mem_text_quads`（FPS/mem 同族：锚 slot0↔bar id2、高 0.015625、色 0xc0ffff40、对齐缺省左/顶）；
  - **(e)②**：`cover_rects`（盖锚 own slot2↔文本帧 id2、尺寸位型钉×尺度）、`CoverHover` 状态、`cover_hit_step`（`rect_contains` 闭区间命中→先离旧盖（码 6）后进新盖（码 5）经 `hover::enter/leave` 派发）、`cover_bindings`（CoverBind 三字段）；
  - **(e)③**：`TipQuadEnv`/`TipEmission`/`tip_quads`（tip 矩形＝惰取锚 own8↔+0x428 点 8 y=0.1625＋final_layout 宽高；背景单 quad＋Tool­TipBackground 纹理解析；渲染1＝ctor 锚 own0↔tip 点 0；渲染2/3＝final_layout 重锚（V1/V2/V4 rel 链）；显对游标＝cost_flags 同式；图标0＝ctor 锚 y=−0.0040234＋边长 0.009375²＋皮肤名表游标；图标 i>0＝ctor 锚 own3↔成本[i−1] 点 5＋0.00625（成本矩形＝显式输入）；成本文本金色 0xfffed312；纹理缺席＝missing 记录＋抑制；缺口登记面 gaps）。
- `crates/war3/src/game_hud.rs`：emission 模块声明。
- `crates/war3/src/game_hud/resources/build_contract.rs`：追加语料常量 `FDF_JUSTIFY_CENTER_SLOT`/`FDF_JUSTIFY_V_UNDECLARED`（发射面消费）＋模块文档接线注记。
- `crates/war3/src/game_hud/simple_render.rs`／`resources/tooltip_frame.rs`：模块文档「屏上发射不在本模型」句补接线指针（行为零改动）。
- `crates/war3/src/bin/game_client/session_hud.rs`：「屏上文本发射无帧域承载」句按落码实况更新（发射面已落、本链仍透数值面、接入归后续窗）。
- 套件 `crates/war3/tests/battle_hud_e0333e.rs`（新，14 测）。

## 有意口径（不猜面，逐条在档）

- **成本渲染 ctor 锚链未转录**（增补 Q3 只钉 x 位型 `COST_ANCHOR_X`，slot/rel/id/y 未载）→ 成本渲染矩形＝显式输入 `TipQuadEnv::cost_rects`；缺席＝缺口记录（成本文本与 icon i>0 不出位）。
- **槽序非空间序**：盖矩形命中扫描序＝槽序（Gold/Lumber/Upkeep/Supply）首中承载；槽序相邻盖不搭接经数值断言（Upkeep 在 Supply 右侧——套件逐对断言）。
- **离开先于进入**（命中变化时先离旧后进新）＝移动序列工程承载，事件次序未单证（登记）。
- **Deliver op 先于处理器门面**＝既有 H9 已验收模型序（e0333 `h9_cover_hover` 同形：偏好关/惰取空向量均 [Deliver] 无 Tooltip）——本面沿守不重裁决。
- **字形供给＝显式输入**（GlyphProvider；栅格域归 fontraster 门）；纹理解析＝显式输入闭包；`ui_scale`/`y_scale`＝显式输入（E-0005 缺省 800 单尺度沿 frameui 选型 6；`DAT_6fbbd358` 写方未接线）。
- 无 Width 声明帧（三 INHERITS）：矩形宽 0 承载（仅锚点边有效）、折行宽无穷——语料如此（JUSTIFYRIGHT 只需右沿）；Center 需 Width（Upkeep 已钉）。
- 背景单 quad 承载（ToolTipBorder 九宫分解＝E-0223④ frameui 帧树面沿留）；ResourceBar.fdf 的 Texture 语句（GoldIcon 等 CSimpleTexture 族）非 (e)① 清单——沿留；绘制序＝ctor 链序承载（槽9 走查序对 TipFrame/资源条面未消费）。
- ±0 位型不在锚算术对拍建模集（+0.0 归一后位型对拍——e0333 建模边界同款）。
- 屏上零像素栅格化（quad/纹理记录＝观察面承载，GPU 呈现接线归渲染线消费窗）。

## 未决项（沿留登记）

1. 成本渲染 ctor 锚链 slot/rel/id/y（EV3 摘要未转录——投取证窗补钉后可内化 `cost_rects` 显式输入）；
2. CSimpleRender 侧屏上绘制链逐句同一性（GxuFontUtil 执行器与 CTextFrame 链同族面＝(e) 登记级；槽9 对 CSimpleRender 的绘制序）；
3. 资源条本体（ResourceBarFrame）的屏上锚（宿主矩形＝显式输入；CGameUI 装配写方未取证）；
4. FPS/mem 站正文逐句（56/78 条未转录——HUD-W3 已登记，格式化文本域仍沿留）；
5. ResourceBar.fdf Texture 语句（GoldIcon/LumberIcon/SupplyIcon）与 ToolTipBorder 九宫分解的发射面（E-0216 槽11/E-0223④ 域——非本窗清单）；
6. tooltip 成本实参调用方语义（EV3 未决⑧维持）；`[CGameUI+0x1ac]` 字段与偏好 0x2a 的运行期来源（显式输入域）；
7. session_hud 腿二→发射面的会话级接入（数值面→texts/colours 组合）＝后续消费窗接口。

## 验证结果（聚焦口径，全量未跑（多窗口令 2026-12-05））

- 新套件 `battle_hud_e0333e` **14/14**（identity_pins 身份钉 1＋锚算术引擎原语往返 1＋own 点矩形三臂 1＋语料档直读/常量复核/String 帧矩形 oracle 1＋四帧字形几何/色 oracle 1＋markup 染色 1＋FPS/mem 1＋盖矩形/命中矩阵 1＋命中步进派发（进/驻留/换盖先离后进/离界/三门面）1＋CoverBind 钉 1＋命中→构建体→replay→quad 全链（黄金支 V1 宽位型＋行 quad 几何）1＋V1 精确复现（三行行集宽高位型）1＋V2 成本形（高位型＋图标链＋金色）1＋纹理缺席面 1；预期值机械解析＝EV3 两摘要（LF 归一 sha256 钉）＋EV2 tooltip static §6 键值行＋ResourceBar.fdf 语料档直读（sha16 钉）＋build_contract 位型钉；锚点算术 oracle＝`fdf::layout::anchor_x/anchor_y` c 系往返；像素几何＝套件内独立 oracle）。
- 同域回归（主目录定向实跑；LNK1104 两轮 `--no-run` 循环收敛后复跑）：`battle_hud_e0333` **28/28**＋`battle_hud_e0333b` **12/12**＋`battle_hud_e0333b_pins` **0/0**＋`battle_hud_e0333c` **16/16**＋`battle_hud_e0333d` **18/18**＋`game_hud_session_e0255` **6/6**＋`mousehit_e0244` **14/14**＋`frameui_e0216` **6/6**＋`frameui_slotquad_e0222` **2/2**＋`frameui_texture_e0223` **9/9**＋`game_hud_e0209` **8/8**＋`game_hud_render_e0209` **2/2**＋`game_hud_world_e0209` **3/3**＋lib `game_hud::` **19/19**。
- `cargo check -p war3 --all-targets` EXIT=0（触及件零新警告；session_hud 的 dead_code 警告＝HEAD 既有 `cfg_attr(not(test))` 面）。
- rustfmt 七触及件（emission.rs/game_hud.rs/simple_render.rs/build_contract.rs/tooltip_frame.rs/session_hud.rs/battle_hud_e0333e.rs）；CRLF 件 rustfmt 后 CRLF 保持（字节核过）。
- `evidence_index_format` **4/5＋1 红**＝E-0269 行开发 token 段 54 字超限（9a57c1f8 JGAP-Q4-W 已入库行，非本刀文件面；R135 先例同法如实登记——本刀新增行合规）。
- **全量未跑（多窗口令 2026-12-05）**。fontraster 门内套件未触及（零 font 域改动，不适用另跑）。

## 账目

`docs/evidence/e0333.md` 消费注记五（直列）＋EVIDENCE E-0333 行开发 token（BLOBFILE 自提交时 HEAD 字节构造，锚唯一预验）＋TRACKS TR-BATTLE R140 段（BLOBFILE 同法）＋对局台账 R140 节（BLOBFILE 同法）＋任务记录（本档，工作树直列）。
