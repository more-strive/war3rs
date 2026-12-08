# HUD-W6 纯消费写码窗（E-0333 增补（HUD-EV5）交付面消费；2026-12-07）

- 轨道：TR-BATTLE（对局 HUD 线）；台账号位：开工（HEAD=0ad73cbe，台账末节 R150）备认领 R151；班中 R151（UANIM-W5 ab47abdc）/R152（JGAP-Q6-W 92a6e3e5）/R153（FXENV-EV6 1130636d）/R154（TIMER-W2 e094d30d）/R155（Q8B-EV2 4b3aae5c）五窗相继先落保号，本窗五轮让号实取 **R156**（构造前重读 HEAD=4b3aae5c 末节=155 核定）。
- 纯消费：零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。
- 多窗并发（2026-12-07 本班）：JGAP-EV Q6 / TIMER-W2 / FXENV-EV6 在途——本窗文件面＝`crates/war3/src/game_hud/**`＋`crates/war3/src/bin/game_client/session_hud.rs`＋触及套件＋`docs/evidence/e0333.md` 消费注记；他窗在途件（blight_core/save/content.rs/tick_exec timers/e0313 job）零触碰。

## 目标

消费 `docs/evidence/e0333.md`「增补（HUD-EV5，R149，提交 dda6e66c）」四件交付面：
1. **K11 勘误修面**：emission 图标 0 锚 y 旧值 −0.0040234（位型 0xbb83d70a，EV3 摘要错值、全镜像 .text imm32 恰 0 站）→ 真值 −0.0040000001899898052（位型 0xbb83126f，`0x6f384af1` 原始字节 `c7 44 24 04 6f 12 83 bb`）。
2. **E6 契约 cost_rects 六站内化**：成本渲染 ctor 锚链（R140 结构化缺口）就 static §2E 六站补钉内化——渲染1/渲染2/icon0/icon k>0 已建模，成本渲染[k] (slot3, rel=icon[k], id5, x=0.003125, y=0) 新增；`TipQuadEnv::cost_rects`/`EmissionInputs::cost_rects` 显式输入撤出。
3. **E4 契约 session_hud 文本域接真正文**：FPS 站 `FUN_6f3b0bc0`（节流三段＋`" FPS: %-4.1f"`＋f64 负值 +2^32 修正＋÷100.0f）＋mem 站 `FUN_6f3b18e0`（`"mem (MB): %5.2f/%5.2f"` 格式化缓冲死值＝**写帧实参空串 0x6f950d90、mem 正文恒不显示引擎原版怪癖照录**）——站模型落 `game_hud`，session_hud 文本域由站产出驱动。
4. **ToolTipBorder bg 描述体实例面**：`FUN_6f0c30a0` ctor（双 sstr 槽＋+0x38 缺省 0.025）＋调用侧覆写（[+0x2c]=0xff／[+0x30]=1／[+0x38]=0.01 终值／[+0x40..4c]=0.0019×4 四角内缩）→`FUN_6f0b9e10`→[tip+0xcc]，接 E-0223④ 九宫通用形（EdgeFile 8 等分条／双边名 ToolTipBorder·ToolTipBackground；帧树走查序沿留）。

## 证据 ID 与依赖

- 主证据：`docs/evidence/e0333.md` 增补（HUD-EV5）节（R149，dda6e66c）——落码契约 E4/E6＋勘误 K11＋F 节布防旗＋D 节 FPS/mem 站＋E 节 bg/锚链。
- 摘要（双锚，LF 归一 sha256 钉入套件）：
  - `evidence/summaries/e0333f-hud-ev5-static.txt`（267/267）sha256 `aaecf7d7f5b4e4f952c9b7187a7da4e3b653a22a1e6feab3b7fdf515798a5500`；
  - `evidence/summaries/e0333f-hud-ev5-emu.txt`（76/76）sha256 `f27590c26942f556b5d3bd5849b1d767b4060a9c2e16f09d0053c12f6a283ea3`。
- 既有承载：R140（d1c8ceb5）emission.rs/build_contract.rs；R142（187feccc）session_hud.rs 接线面；E-0223④ 九宫通用形（`render::frameui::backdrop_border_pieces`/`edge_file_band`）；E-0333 EV3 摘要（e0333c-*）既有钉。
- 二进制哈希核对（开工）：War3.exe `487622df…5e0f2`＋Game.dll `e04d1716…0c3a` 均吻合（testdata/WarcraftIIIFrozenThrone）。

## 证据契约与验收输入/预期（写码前定）

- **①K11**：`tooltip_frame::ICON0_ANCHOR_Y`/`_BITS` 修真值；验收＝套件位型断言 `ICON0_ANCHOR_Y.to_bits()==0xbb83_126f`＋emission/e0333e 注记同步；icon0 位置 oracle 用常量复算（自动跟随）。
- **②E6**：成本渲染[k] 矩形＝`rect_from_point(3, anchor_point_px(5, COST_ANCHOR_X·s, 0, icon_rect[k]), 0, costs[k].height·s)`（宽 0＝ctor costs[].width=0 承载、格高＝RenderCell.height 显式输入字段既有惯例）；六站全量入 ctor 锚链单源（construct 增成本渲染[k] 锚记录）；验收＝icon1 位置从内化链推 oracle＋缺口 `cost_render_ctor_anchor_chain_untranscribed` 撤出。
- **③E4**：站模型（新 `game_hud/resources/fps_mem.rs`）行为向量＝emu §7A–7E/§7F–7H（首调双写／Δ∈[250,10000] 仅正文／Δ<250 全静／Δ>10000 双写／负计数 −5→42949672.0 位型／双块 0.378906·0.251953 位型／负累加 4095.0 位型／2.0f 节流门／空串写帧）；f64 修正表 [0.0, 4294967296.0]（`0x6f9517c0`）；mem 写帧实参恒空串。运行期源（`FUN_6f154d30` tick／`FUN_6f0e3510(7)` 帧计数／`FUN_6f154da0` 浮点时刻／`FUN_6f819184` 块遍历）体未转录＝显式输入。
- **④bg**：`TooltipBg` 终值面断言（ctor 缺省 scale=0.025→覆写终值 0.01 位型 0x3c23d70a／alpha 0xff／+0x30=1／insets 0.0019 位型 0x3af9096c×4）；九宫发射＝背景中块（insets 内缩矩形，ToolTipBackground）＋8 边片（EdgeFile 条带，ToolTipBorder）按直发轨位门序 BR→TR→BL→TL→B→T→R→L（E-0223④ 在档）；缺口 `tooltip_border_nine_slice_e0223` 撤出。

## 实现范围

- `crates/war3/src/game_hud/resources/tooltip_frame.rs`：K11 常量修值＋ctor 锚链增成本渲染[k] 站＋`TooltipBg` 描述体（ctor 缺省＋调用侧覆写终值＋附着）＋TipFrame.bg 数据面。
- `crates/war3/src/game_hud/emission.rs`：cost_rects 内化（撤显式输入）＋背景九宫发射＋注记修值。
- `crates/war3/src/game_hud/resources/fps_mem.rs`（新）：FPS/mem 站模型。
- `crates/war3/src/game_hud/resources.rs`：模块声明行。
- `crates/war3/src/bin/game_client/session_hud.rs`：fps/mem 文本域接站产出（源显式输入域）。
- 套件：`battle_hud_e0333e`（K11 断言＋E6 内化改写＋九宫断言改写）、`battle_hud_e0333f`（触及面＋新测试 T6 K11/E6、T7 E4、T8 ④、身份钉增两 EV5 摘要）。

## 未决项（沿留，不猜）

- 成本格高/测宽/字号运行期真值＝显式输入（RenderCell.height 既有惯例）；
- FPS/mem 运行期源四体（tick/帧计数/浮点时刻/块遍历）＝沿留；
- 帧树走查序（槽 9 walk）＝E-0216/E-0223 域沿留（发射序＝直发轨位门序承载）；
- mem 站时刻槽初值＝构造清零面承载（BSS 初值未钉）；
- 会话产品路径四域收口（字形/纹理/鼠标/宿主矩形屏上锚）＝R142 沿留维持。

## 验证结果（收班实测）

- 主目录共享 target 定向实跑：`battle_hud_e0333f` **12/12**（原 5＋新 7：ev5_identity_pins／k11_fix_and_cost_chain_internalized／fps_mem_conversion_bit_patterns／fps_station_throttle_vectors／mem_station_throttle_and_empty_frame_quirk／session_fps_mem_text_from_stations／tooltip_bg_descriptor_instance_face；预期值全机械解析自两 EV5 摘要不手抄）＋`battle_hud_e0333e` **15/15**（原 14＋k11_icon0_anchor_y_truth；T7 九宫改写/T8 内化链改写/T9 缺席改写）；同域回归 `battle_hud_e0333` 28＋`e0333b` 12＋`e0333b_pins` 0＋`e0333c` 16＋`e0333d` 18＋`game_hud_session_e0255` 6＋`mousehit_e0244` 4＋`frameui_e0216` 6＋`frameui_slotquad_e0222` 2＋`frameui_texture_e0223` 9＋`game_hud_e0209` 8＋`game_hud_render_e0209` 2＋`game_hud_world_e0209` 3＋`render_frame3d` 11＋lib `game_hud::` 19/19——全绿零红。
- `cargo check -p war3 --all-targets` EXIT=0（触及件零新警告；warning 均他窗域既有件）。
- rustfmt 八触及件全过（tooltip_frame/emission/fps_mem/resources/session_hud/e0333e/e0333f/e0333c；CRLF 四件 fmt 后恢复保持、LF 四件保持）。
- LNK1104：--no-run 八轮收敛（他窗共享 target 并发＝逐轮失败名单浮动 4→2→1；本窗套件直跑零阻）。
- 本窗自纠（零产品语义错、字节面）：①K11 十进制字面量分组形 `-0.0040_0000_1899_8980_52` 抄丢一位 0（e0333e 位型断言红暴露，落 0xbb831273）——隔离 rustc 探针（.local/hudw6-literal-probe）机械对拍：不分组 `-0.0040000001899898052` 舍回 0xbb83126f 正确，三处字面量统一翻正；②FPS 换算链 python 对拍首跑失配＝f64 除法伪影（引擎=divss f32 除），Rust f32 链复跑 7A/7E/7H 三向量位型全中。
- **聚焦口径，全量未跑（多窗口令 2026-12-05）**；fontraster 门内套件未触及（零 font 域改动，不适用另跑）。
