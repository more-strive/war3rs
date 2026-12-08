# 并行开发派工档（2026-12-08 第一批，6 窗满编）

- **派工基点**：`HEAD = 3f9e7d0a`（`main == origin/main`，工作树 clean，零在途窗）
- **三本台账现行末节**：
  - 对局台账 `.zcode/plans/battle-parity-ledger.md`：**R195**（`9813d88d` INPUT-FHDRV-EV2）
  - 菜单台账 `.zcode/plans/menu-parity-ledger.md`：**第 131 轮**（`3f9e7d0a` PKG-W 出包窗第八班）
  - 世界渲染台账 `.zcode/plans/worldrender-parity-ledger.md`：**w44 第㉝轮**（`76130f5b` SPLAT-EV2）
- **证据末号**：`E-0336`（索引 334 条）；本批六窗均为**纯消费写码窗**（零新 E-ID、零 REA job；共享 REA 桥当前冷态未预热）。
- **并发上限**：6 窗（用户令 2026-12-05，含用户自开窗；模型一律 `account:bigmodel-individual-coding-plan/GLM-5.3-Flash`）。
- **文件面互不交叉核定**：
  1. `SPLAT-W5`：`crates/war3/src/render/{frame3d,frame_splat,splat_draw,terrain_cliff_fallback/**,terrain_fog_lut,mod}.rs`（＋新子模块）＋`docs/evidence/e0300.md`＋世界渲染台账
  2. `MENU-FONT-W`：`crates/war3/src/menuflow/**`＋`render/atlas/providers.rs`＋`render/frameui/widgets.rs`＋`font/face_load.rs`（不碰 `render/mod.rs`）＋`docs/evidence/e0334.md`（＋`e0275.md` 消费注记）＋菜单台账
  3. `UANIM-W7`：`crates/war3/src/world_runtime/unit_anim/**`＋`script_runtime/tick_exec/native/units.rs`＋`script_runtime/unit_attrs_natives/q5_q6.rs`＋`docs/evidence/e0336.md`＋对局台账
  4. `TIMER-W5`：`crates/war3/src/tick_consumers.rs`（＋可选同级子模块）＋`tests/{jass_tick_exec_e0211_e0231,tick_runtime_e0231,trigger_journal_e0211_e0231}.rs`＋`docs/evidence/e0231.md`＋对局台账
  5. `BLIGHT-W6`：`crates/war3/src/world_runtime/player_trig_geom/blight_core*`＋`tests/battle_blight_core_e0278.rs`＋`docs/evidence/e0278.md`＋对局台账
  6. `INPUT-W5`：`crates/war3/src/game_input/**`＋`tests/battle_input_*.rs`＋`docs/evidence/e0313.md`＋对局台账（严禁触碰 `render/`）

---

## 第一批任务书（6 窗）

### SPLAT-W5：世界渲染线·纯消费写码（消费 E-0300 增补十五 SPLAT-EV2 落码契约 S-EV2-1/2/3：UberSplat 管理器＋站 19 色刷／站 21 AOE 圈强刷边界／Frame3d 叠层 GPU 栅格化 pass＋D.1 影常量色勘误＋D.3 字面量核修）

- **开工基线与协作边界**：基点 `HEAD = 3f9e7d0a`（世界渲染台账末节 `w44 第㉝轮`）；与本批另五窗并行（`MENU-FONT-W` 菜单字体链、`UANIM-W7` 单位动画、`TIMER-W5` 定时器重基、`BLIGHT-W6` 荒地深体、`INPUT-W5` 输入拾取——均零触碰本窗文件面；本窗亦严禁触碰 `menuflow/`、`render/atlas/`、`render/frameui/`、`game_input/`、`game_hud/`、`world_runtime/`、`script_runtime/`）。
- **强制前置读物**：先读 `AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/CONVENTIONS.md`（命中 §1/§2 必须复用单源，如 `crate::math::softfloat`/`cvtt`，有意不合并见 §4），然后通读 `docs/evidence/e0300.md`「增补十五（SPLAT-EV2）」全文与两份摘要 `evidence/summaries/e0300-splat-ev-static.txt`（34/34，`f339d77d…57c7`）与 `evidence/summaries/e0300-splat-ev-emu.txt`（17/17，`dd0685a1…15b2`），以及既有模块 `crates/war3/src/render/{frame3d.rs, frame_splat.rs, splat_draw.rs, terrain_cliff_fallback/**, terrain_fog_lut.rs, mod.rs}`。
- **纯消费纪律**：零 REA job（共享桥冷态勿动）、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉模型/OCR/截图推断；不在项目外建 Git worktree，直接在主目录开发。先写任务记录 `.zcode/plans/worldrender-splat-w5-20261208.md`（目标、证据 ID、契约与验收输入/预期、未决项）再落码。
- **交付契约（逐项对照 E-0300 增补十五 §D/§E）**：
  1. **S-EV2-1（UberSplat 管理器＋站 19 色刷）**：建 `CTerrainUberSplats` 模块（优先独立新子模块如 `render/ubersplat_mgr.rs`，遵守 `docs/PROJECT.md` 行数带与 `docs/CONVENTIONS.md` §2 Record/Manager 骨架）：`advance(dt)` 消费 `FUN_6f7426d0`/`6f73ec80`（1/256s 定点 `dt>1/256.0f` 门、单次加 `ticks=ftol_u32(dt*256)` 同帧级联穿透 `0→1→2`、`abs(birthTime)<2^-22 ⇒ state=1`、`abs(pauseTime)<2^-22 ⇒ paused(+0x48)=1` 无限驻留态 1、过期调 `remove` 并压空闲栈）；`apply_station19_colors()` 消费 `FUN_6f7376b0`/`6f7369f0`（逆序纯色刷写 `[slot+0x48]`、零脏位、不推时间、不销槽、`cvttss2si` 复用 `crate::math::cvtt::cvttss2si_i32`）；配套 `finish`/`reset` 消费 `FUN_6f73eb00`/`6f738df0`（birth 中途冻结当前插值色入 `mid` 并重算 `delta1`）。验收对拍 `e0300-splat-ev-emu.txt` E1–E3。
  2. **S-EV2-2（站 21 AOE 目标圈强刷边界）**：明确并强制帧宿主仅在层 21 渲染技能 AOE 目标指示圈（class 5，`single_slot_enabled ∧ single_slot.is_some()`）时调 `walk::force_refresh`（不检查 bit1/2/3、不清 bit3），其余六站严禁调用；登记 `[CWorldFrameWar3+0x300/+0x2fc/+0x2f8]` 实名边界与 `FUN_6f740f10` 恰 2 站精化（D.2）。验收对拍 E4。
  3. **S-EV2-3（解锁 `Frame3d` 叠层 GPU 栅格化 pass＋采纳 D.1 重大勘误＋核修 D.3）**：
     - 采纳 **D.1 重大勘误**（旧证原文不动）：`FUN_6f7261d0` 实为 `lea edx,[esi+0x48]`（退役 `SplatColorInputs.chain_edx` 或留向后兼容标注并移除虚假「未定义链载」读法），`[CTerrain+0x2fc]` 正名为 `shadow_image_color`（来自 `[FogOfWar] ShadowImageColor`，语料 `0xaa000000`），影常量色＝`slot.color × shadow_image_color`（对拍 E9）；
     - 核查并修复 **D.3**：`crates/war3/src/render/terrain_fog_lut.rs:38` `FOG_SCALE_16BPP` 字面量 `0x3e19_99a` 缺位 → `0x3e19_999a`（`0.15f`，原版 `0x6fa4d4d8`）；若触发既有测试钉变化，须查明源依据并逐处附证据注记；
     - 落地 `Frame3d` 叠层 GPU 栅格化 pass（新建独立子模块如 `render/splat_pass.rs` 供 `frame3d.rs` 调用）：顶点流 `{pos3f, norm3f, color_rgba8 (Unorm8x4, BGRA→RGBA 洗牌), uv2f}`、图元 `TriangleStrip` u16、纹理采样 `ClampToEdge`（class 4 开全 mip `Linear/Linear/Nearest`，余 5 类单层 `Linear/Linear`）、片元 `GL_MODULATE`（class 4 Lighting ON 经 `GL_COLOR_MATERIAL(A&D)` 受场景灯，余 5 类直与纹相乘）→ 硬件 `GL_FOG`（复用 `SceneFog`，仅混 RGB）→ `if (c.a < f32::from_bits(0x3c80_8081)) { discard; }` → 混合 `(SrcAlpha, OneMinusSrcAlpha, Add)`、全类 `DepthMask OFF`（class 0/1/4 `LEQUAL`，class 2/3/5 `ALWAYS`）；逐顶点 bit7 复用 `terrain_fog_lut` 表 2/3＋`FUN_6f725d90` 16/32bpp 查色；对拍 E5–E10。保留 `RenderFrame.splats: None` 帧输出逐位不变（无叠层零退化），并用 WARP 正常 `render_frame` 入口实测带叠层真像素变化。
- **验收与验证（多窗口令 2026-12-05：禁跑全量）**：
  - 独立构建缓存：`CARGO_TARGET_DIR=.local/splatw5-20261208/target`＋`CARGO_NET_OFFLINE=true`（不争锁主目录 `target/`）。
  - 所有期望值自 `e0300-splat-ev-{static,emu}.txt` 机械解析并附 LF 归一 sha256 钉；新/扩测试写入 `tests/render_splat_w_e0300.rs`、`tests/render_frame3d.rs`（或新 `tests/render_splat_gpu_e0300.rs`），附 WARP 实绘真像素断言。
  - 定向套件：本窗新/扩测＋`render_splat_w_e0300`＋`render_frame3d`＋`render_terrain_cliff_stategl`＋`render_terrain_w13_e0300`＋`render_terrain_cliff_shadow`＋`selection_circle_e0264`＋`render_team_color_e0279`＋`evidence_index_format`（对本窗 BLOBFILE 实跑）＋`cargo check -p war3 --features render --all-targets`＋触及文件单文件 `rustfmt --edition 2021 --check`。注：本机既有红 `menu_panel_alpha_fix_e0307` 勿跑勿归因。任务记录须写明「全量未跑（多窗口令 2026-12-05）」。
- **账目与提交**：
  - 更新 `docs/evidence/e0300.md` 消费注记十九（纯 CRLF 与原档同档）；
  - 提交前 `python -I scripts/window_stage.py sentinel --fix`，重读最新 `HEAD` 后用 `PATH=BLOBFILE` 字节构造三共享档（`docs/EVIDENCE.md` E-0300 行增补/开发 token 遵守单段≤45/50 字与括号外切段且不删旧 token、`docs/TRACKS.md` 世界渲染末节行、`.zcode/plans/worldrender-parity-ledger.md` 取最新空闲 `w44 第㉞轮` 顺延号位，**严禁把 BLOBFILE 写回工作树覆写盘面共享文档**）；
  - 用 `python -I scripts/window_stage.py commit <本窗圈定文件…> -F <消息>` 提交，**只 commit 不 push**；收班后回读 `git show --stat` 确认未卷入他窗件，汇报 commit SHA、轮号、定向读数与沿留未决。

---

### MENU-FONT-W：菜单线·纯消费写码（消费 E-0334 增补 MENU-EV9 落码契约：屏 3/8 编辑框屏根继承链字号 0.015f／`UI\MiscUI.txt` 槽 0xd `[Misc]`·`[ChatFonts]`·`[FontHeights]` 与 `FUN_6f2a1f40` 纯核＋屏 11 ChatEditBox 0.015 换接／版本串等 11 站无名代码建帧走 dfst 两路＋两记勘误承接）

- **开工基线与协作边界**：基点 `HEAD = 3f9e7d0a`（菜单台账末节 `第 131 轮`）；与本批另五窗并行（`SPLAT-W5` 世界渲染叠层、`UANIM-W7` 单位动画、`TIMER-W5` 定时器、`BLIGHT-W6` 荒地、`INPUT-W5` 输入拾取——零文件面交集；本窗**严禁触碰 `crates/war3/src/render/mod.rs`、`frame3d.rs`、`frame_splat.rs`、`splat_draw.rs`、`terrain_*`、`game_hud/`、`game_input/`、`world_runtime/`、`script_runtime/`**）。
- **强制前置读物**：先读 `AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/CONVENTIONS.md`（配置装载走 §2.4 `from_miscdata` / `objdb::EffectChain` 单源），再通读 `docs/evidence/e0334.md`「增补（MENU-EV9）」全文、`docs/evidence/e0275.md` 消费注记（R129），与两份摘要 `evidence/summaries/menu-ev9-static-corpus.txt`（36/36，`b6d2a2db…c509e9b5`）与 `evidence/summaries/menu-ev9-emu.txt`（28/28，`1fed295e…bf4bd8f3`），并核现有代码 `crates/war3/src/menuflow/{options_widgets.rs, runtime.rs, lan.rs, assemble.rs}`、`render/frameui/widgets.rs`、`render/atlas/providers.rs`、`font/face_load.rs`。
- **纯消费纪律**：零 REA job（共享桥冷态勿动）、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉模型/OCR/截图推断；不建 Git worktree，直接在主目录开发。先写任务记录 `.zcode/plans/menu-font-w-20261208.md`（目标、证据 ID、契约与验收输入/预期、未决项）再落码。
- **交付契约（逐项对照 E-0334 增补 MENU-EV9 §A/§B/§C）**：
  1. **契约 MF-1（问① 屏根继承链字号与 `EditTextHeight` 压倒门）**：
     - 承接 `StandardFrameTemplate`／`BattleNetFrameTemplate`（11 本地屏根＋2 BattleNet 屏根）`DecorateFileNames + FrameFont "MasterFont", 0.015, ""` 的继承链（INHERITS 拷贝 `+0x50` 位 4、`+0x54`、`+0x8c`、`+0x94`、`+0x74` → 屏根 apply 写 `+0x30` 实名 face、`+0x34=0`）；
     - 屏 3 `GamePortEditBox` 与屏 8 `PlayerNameEditBox`（无 `EditTextFrame`、无 `EditTextHeight`）出字字体与字号改按**屏根继承链分支 2**（`MasterFont→dfst`，句柄回算高：Y=600 为 `0x3c75c290` ≈ 0.015f / 15px，Y=768 为 `0x3c733334` / 19px，不再沿用缺省档 0.012f / 12px）；屏 4（R128 已落 0.015）／屏 13／EscSave 维持 `EditTextFrame` 0.015；
     - 确认 `EditTextHeight`（apply[10] 位 0x20 先于 `EditTextFrame`，`+0x34 > 0` 在父链分支 1 压倒父链高但柄独立）在产品层闭环并覆单测；缺省档 `0.012f`（`0x3c449ba6`）仅在无 `StandardFrameTemplate` 且无代码 `SetFont` 的裸根链（如 `CTitle`）生效。
  2. **契约 MF-2（问② `UI\MiscUI.txt` 槽 0xd 配置源＋`FUN_6f2a1f40` 纯核＋屏 11 换接）**：
     - 建 `UI\MiscUI.txt`（槽 `0xd`）配置解析纯核（复用 `profile::parse` 与 `objdb::EffectChain` 生效档链读，基准语料 `War3Patch.mpq` 6348B sha256 `d9ed958d…4696f3b`）：承载 `[Misc] FontTexture`（`dfst-m3u.ttf`）、`[ChatFonts]` 5 档（`ChatFont0..4`＋`ChatFontCount=5`）与 `[FontHeights]` 15 键钉值；
     - 建 `FUN_6f2a1f40` 纯核（偏好 `0x4e` → `ChatFont<N>` → miss 回退 `MasterFont`），对拍 `menu-ev9-emu.txt` 偏好 `0/2/3/9` 四支；
     - 屏 11 `GameChatroom ChatEditBox`（`SLASHCHATBOX`）从 R129 的缺省档 0.012 换接为 `FUN_6f2a1f40` 链＋`FontHeights\ChatroomChatEditBox = 0.015`（`MaxChars=254`）；显式登记 `CChatEditBar`/`CChatEditBox`（`0.013`/`127`）归 HUD 域独立映射，**不改 `game_hud/`**。
  3. **契约 MF-3（问③ 11 站无名代码建帧 dfst 路由＋两记勘误承接）**：
     - `CMainMenu+0x24c` 版本串等无名代码建帧（类II 5 宿主 9 站＋类III 2 宿主 2 站＝11 站，无自有字体属性）出字在产品菜单路径改走 `dfst`（按屏根有无 `StandardFrameTemplate` 分流：主菜单版本串走屏根分支 2 ≈ 0.015f；裸根 `CTitle` 走槽 0 分支 4 = `[Misc] FontTexture` dfst @ 0.012f）；
     - 承接两记勘误（旧证原文不动，在产品注释/纯核登记）：①`DAT_6fbb9ca8 = FUN_6f2b7040` 在 `CGlueMgr` ctor 静态安装（真字节 3 支：命中→skin 查表／未命中→空／空键→空）；②`FUN_6f0280e0` 读 `[Misc] FontTexture` 经 `FUN_6f175f20(0/1)` 覆写全局缺省槽 0/1 为 `Fonts\dfst-m3u.ttf @ 0.012f`；同步登记 `43 站 / 28 宿主` 类I/II/III 统计钉。
     - 若屏 3/8/11 字号升级或版本串换面触发既有菜单测试旧锚（如原断言 0.012f），须逐处核实证据并附依据注记。
- **验收与验证（多窗口令 2026-12-05：禁跑全量）**：
  - 独立构建缓存：`CARGO_TARGET_DIR=.local/menufontw-20261208/target`＋`CARGO_NET_OFFLINE=true`。
  - 新增集成套件 `crates/war3/tests/menu_font_chain_e0334.rs`（机械解析 `menu-ev9-static-corpus.txt` 36/36 与 `menu-ev9-emu.txt` 28/28 双摘要及 LF 归一 sha256 钉＋真 MPQ 语料 `UI\MiscUI.txt` 链读验证＋屏 3/8/11 字号与版本串出字面 e2e 断言）。
  - 定向套件：`menu_font_chain_e0334`＋lib `menuflow::`（含 `--features fontraster`）＋`font_cjk_atlas_e0275`＋`menu_text_e0334`＋`menu_text3_e0334`＋`menu_editbox_caret_e0315`＋`menu_lan_subscreen_e0331`＋`evidence_index_format`（对本窗 BLOBFILE 实跑）＋`cargo check -p war3 --features "render fontraster" --lib`＋触及文件单文件 `rustfmt --edition 2021 --check`。任务记录写明「全量未跑（多窗口令 2026-12-05）」。
- **账目与提交**：
  - 更新 `docs/evidence/e0334.md` 消费注记五（＋如需要 `e0275.md` 简短回指注记，纯 LF/CRLF 与原档一致）；
  - 提交前 `python -I scripts/window_stage.py sentinel --fix`，重读最新 `HEAD` 后用 `PATH=BLOBFILE` 字节构造三共享档（`docs/EVIDENCE.md` E-0334〔＋E-0275 若改〕行、`docs/TRACKS.md` 菜单行、`menu-parity-ledger.md` 取最新空闲 `第 132 轮` 顺延号位，严禁写回工作树覆盖盘面）；
  - `python -I scripts/window_stage.py commit <本窗圈定文件…> -F <消息>`，**只 commit 不 push**；汇报 commit SHA、轮号、定向读数与沿留未决。

---

### UANIM-W7：对局线·纯消费写码（消费 E-0336 增补 UANIM-EV6 落码契约 C-EV6-1..C-EV6-5：ByName 接线＋门序勘正／`FUN_6f630f20` 全 5 站补全与 `RestoreUnit` 无尾站分流／句柄注册深体＋`FUN_6f10c720` 软浮点朝向归一／首帧双组对拍／`init 块` SLK 真值取代零缺省）

- **开工基线与协作边界**：基点 `HEAD = 3f9e7d0a`（对局台账末节 `R195`）；与本批另五窗并行（`SPLAT-W5`、`MENU-FONT-W`、`TIMER-W5`、`BLIGHT-W6`、`INPUT-W5`——文件面完全不相交；本窗文件面限 `crates/war3/src/world_runtime/unit_anim/**`、`crates/war3/src/script_runtime/tick_exec/native/units.rs`、`crates/war3/src/script_runtime/unit_attrs_natives/q5_q6.rs`、`crates/war3/tests/battle_unit_anim_e0336*.rs` 与 `docs/evidence/e0336.md`，严禁触碰 `tick_consumers.rs`、`blight_core*`、`game_input/`、`game_hud/`、`render/`、`menuflow/`）。
- **强制前置读物**：先读 `AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/CONVENTIONS.md`（**强制复用** `crate::math::softfloat::{soft_mul, soft_fmod, soft_add}` 单源，严禁另造 IEEE `rem_euclid` 或独立软浮点），然后通读 `docs/evidence/e0336.md`「增补（UANIM-EV6）」全文与两份摘要 `evidence/summaries/e0336e-uanim-ev6-static.txt`（18/18，`50ff93f7…ce6e`）与 `evidence/summaries/e0336e-uanim-ev6-emu.txt`（10/10，`90a3f6a1…caa7`），并核 `units.rs:195`、`q5_q6.rs:861-894`、`world_runtime/unit_anim/**`。
- **纯消费纪律**：零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断；主目录开发不建 worktree。先写任务记录 `.zcode/plans/battle-uanim-w7-20261208.md`（目标、证据 ID、契约与验收输入/预期、未决项）再落码。
- **交付契约（逐项对照 E-0336 增补 UANIM-EV6 C-EV6-1..C-EV6-5）**：
  1. **C-EV6-1（ByName 接线＋门序勘正）**：在 `script_runtime/tick_exec/native/units.rs` 将 `TickExecCore::mark_creation_station(h)` 升为 `pub(crate)`；在 `script_runtime/unit_attrs_natives/q5_q6.rs:861-894` 为 `CreateUnitByName` 与 `CreateUnitAtLocByName` 接入同一 `mark_creation_station(h)`，并将 `CreateUnitAtLocByName` 的 `typed_unit_id` 门前置到 `locations.get` 之前（按汇编先串→id，失败返 0、零动画请求）；更新常量注记勘正 `0x6f1defa0`/`0x6f1defd0` 映射。
  2. **C-EV6-2（`FUN_6f630f20` 全 5 站补全与无尾站分流）**：为 `PlaceRandomUnit`（`q5_q6.rs`）与 `CreateBlightedGoldmine`（`units.rs`）接入 `mark_creation_station(h)`；确认 `RestoreUnit`（`q5_q6.rs`）直调共享体无尾站，不得复用 `create_station`，按无尾站 `request_birth_stand` 载荷承载；更正 `units.rs:191-193` 旧注记把前三者归入无尾站集合的描述，登记 `CreateCorpse`（归死亡/造尸域）与 31 站普查定界。
  3. **C-EV6-3（句柄注册深体＋真实朝向归一 `FUN_6f10c720`）**：实现创建期朝向度→弧换算（`soft_mul(deg, f32::from_bits(0x3c8e_fa35))`）与真实朝向归一 `normalize_facing_6f10c720`（`|x|>=2π` 走 `soft_fmod(x, 0x40c90fdb)`，`0.0 > x` 走 `soft_add(x, 0x40c90fdb)`，NaN/`-0.0` 跳过语义精确复现 `comiss+jb`/`comiss+jbe`），**全部复用 `crate::math::softfloat`**，0 ULP 对拍 E2-1（13 点）与 E2-2（4 边界）；按 E1（4 组）建模/验证句柄表语义（基 `0x100000`、空闲栈 LIFO、同对象幂等不增 ref 不覆 `auto_destroy`、`auto_destroy` 单位 `false`/计时器 `true`）。
  4. **C-EV6-4（首帧环可见态静态闭环对拍）**：验证经包装组（`create_station` 终态深 1 `[stand]`、`seq_word=0xfffe`，首帧 `FUN_6f183a30` 选 `stand(4)`）与直调共享体无尾站组（深 2 `[(0x200,birth),(0,stand)]`，首帧选 `birth(0)`）双组对拍 E3。
  5. **C-EV6-5（`init 块` 真实 SLK 链取代零缺省）**：退役 R124/R141「缺省零登记」与「帧栈残留」近似，从对象库解析出的 `UnitData.slk` (`movetp`) 与 `UnitUI.slk` (`walk`/`run`/`scaleBull`)（附 K5 门 `UnitBalance.slk` `"spd"`）构造 `UnitBirthStandPending` / `SideInitSources`（仅 `unit_id` 未命中类型表时退 `0`/`0.0f`），对拍 E4（`hfoo`/`nmrl`/`zzzz` 真字节逐位）。
- **验收与验证（多窗口令 2026-12-05：禁跑全量）**：
  - 独立构建缓存：`CARGO_TARGET_DIR=.local/uanimw7-20261208/target`＋`CARGO_NET_OFFLINE=true`。
  - 期望值自 `e0336e-uanim-ev6-{static,emu}.txt` 机械解析并带 LF sha256 钉；新/扩测试入 `tests/battle_unit_anim_e0336b.rs` 或新 `tests/battle_unit_anim_e0336d.rs`。
  - 定向套件：本窗新/扩测＋`battle_unit_anim_e0336b`＋`battle_unit_anim_e0336c`＋`battle_unit_anim_events_e0336`＋`battle_unit_anim_e0332`＋`battle_unit_anim_integrate_e0332`＋`battle_unit_attrs_e0318`（若存在则跑，`q5_q6` 相关测试）＋`evidence_index_format`（对本窗 BLOBFILE 实跑）＋`cargo check -p war3 --lib`＋单文件 `rustfmt --edition 2021 --check`。任务记录写明「全量未跑（多窗口令 2026-12-05）」。
- **账目与提交**：
  - 更新 `docs/evidence/e0336.md` 消费注记五（行尾与原档一致）；
  - 提交前 `python -I scripts/window_stage.py sentinel --fix`，重读最新 `HEAD` 后用 `PATH=BLOBFILE` 字节构造三共享档（`docs/EVIDENCE.md` E-0336 行、`docs/TRACKS.md` 对局行、`.zcode/plans/battle-parity-ledger.md` 按提交时点最新末节顺延取号，严禁覆写盘面）；
  - `python -I scripts/window_stage.py commit <本窗圈定文件…> -F <消息>`，**只 commit 不 push**；汇报 commit SHA、轮号、定向读数与沿留未决。

---

### TIMER-W5：对局线·纯消费写码（消费 E-0231 增补 TIMER-EV4 落码契约 G1–G5：主链 300s 纪元重基两段收割挂接＋EM2 对拍／臂D `tier_remaining_016` 终态位钉／软减 521 向量销案／`soft_fmod` 整除域与负超时位钉／登记面五件零行为）

- **开工基线与协作边界**：基点 `HEAD = 3f9e7d0a`（对局台账末节 `R195`）；与本批另五窗并行（`SPLAT-W5`、`MENU-FONT-W`、`UANIM-W7`、`BLIGHT-W6`、`INPUT-W5`——零文件面交集；本窗文件面限 `crates/war3/src/tick_consumers.rs`〔超 1400 行按 `docs/PROJECT.md` 可拆同级子模块〕、`crates/war3/tests/{jass_tick_exec_e0211_e0231, tick_runtime_e0231, trigger_journal_e0211_e0231}.rs` 与 `docs/evidence/e0231.md`，严禁触碰 `blight_core*`、`unit_anim/`、`units.rs`、`q5_q6.rs`、`game_input/`、`game_hud/`、`render/`、`menuflow/`）。
- **强制前置读物**：先读 `AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/CONVENTIONS.md`（复用 `crate::math::softfloat` 单源），再通读 `docs/evidence/e0231.md`「增补（TIMER-EV4）」全文与两份摘要 `evidence/summaries/e0231-timerev4-static.txt`（17/17，`05db7992…c9e769a7`）与 `evidence/summaries/e0231-timerev4-emu.txt`（13/13，`46b2dd2b…464b9491`），并核 `crates/war3/src/tick_consumers.rs`（`step_family_with_dt` / `rebase_family` / `tier_remaining_016`）。
- **纯消费纪律**：零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断；主目录开发不建 worktree。先写任务记录 `.zcode/plans/battle-timer-w5-20261208.md`（目标、证据 ID、契约与验收输入/预期、未决项）再落码。
- **交付契约（逐项对照 E-0231 增补 TIMER-EV4 G1–G5）**：
  1. **G1（主链 300s 纪元重基两段收割挂接）**：补齐 `TimerDomain::step_family_with_dt` 推进支全序——①`carry = soft_sub(cand, 值源)`＋ε 门（`[0x6fb59470]=8e-7`，`carry < ε` 冲 `+0.0f`）→②`now_040 = 值源`→③**收割①** `collect_and_fire(值源)`→④挂接 `rebase_family(值源)`（全节点 `due ← soft_sub(due, 值源)`＋`tick_count_044++` 语义标签精化为**纪元跨越计数**）→⑤`now_040 = carry`→⑥**第二趟 `collect_and_fire(carry)`**（合并两趟 `fired`；空转支保持单收割）。位级对拍 `e0231-timerev4-emu.txt` **EM2 双帧全序**（周期 2.5 ≤ dt 7.0 同帧双发、跨纪元 `remaining=soft_sub(5.0,2.0)=3.0` 守恒、帧 2 空转支尾钟 6.0）＋**EM2c**（`carry=5e-7<8e-7→+0.0f`）。
  2. **G2（臂D `word[+0x16]` 终态位钉）**：将产品臂D `tier_remaining_016` 从 `None`（TIMER-W4 F6 不猜占位）升格为引擎位钉——分层臂D 非周期终态 `Some(0)`（`FUN_6f0434f0` 零触 word16/bit4、owner 净 −1）、周期终态 `Some(chain.base_014)`（bit4 回置、`amount=120.0f` 重插）；非分层臂D（bit4=0）word16 全程零触（保持 `None`）。对拍 **EM4**。
  3. **G3（软减 521 向量零分歧销案）**：在测试套件内以 `crate::math::softfloat::soft_addsub` 机械复跑摘要 **EM1** 21 组定向＋500 组固定种子随机（`0x20261208`）＝521/521 零分歧，位钉 `9.9 - 10.0 = 0xBDCCCD00`（明确去旧注记「~51 ulp 位型分歧归取证域」，记录 TIMER-EV3 §③ L1126 抄错 `0xBDCCCCCD` 勘误，旧证原文不动）。
  4. **G4（`soft_fmod` 整除域与负超时位钉）**：对拍 **EM3a/b/c**——`k·120` 精确 `+0.0f`、正域 `k·120±8ulp` 170 点零负、负超时 `−130 → w14=w16=0xFFFF, bit4=1, mod=0xC1200005`（臂D 唯一触发源＝负超时 ≤ −120 非整倍）。
  5. **G5（登记面五件零行为）**：仅在常量/头注登记（CAgentField 体系不建模、不建行为面）——①FloatMini 仅 1 槽勘正＋`0x6f043d80` CAgentField 19 类 `slot3`＋`NIpse::CRlAgent` `+0x58` `CDynTable`；②`0x6f0444e0` CListener `slot2` 清理链（EM5b 静态可达）；③`0x6fbe40a8`/`0x6fbe40a4` 双槽写方域；④四微壳 `.reloc` 六通道全零死模板定性；⑤NLZ `FUN_6f052b50`＝`bsr` 逐指令对合。
  - 若 G1 主链挂接或 G2 终态翻面引起 `tick_runtime_e0231`/`trigger_journal_e0211_e0231`/`jass_tick_exec_e0211_e0231` 旧断言变化，须逐处核对并附证据注记。
- **验收与验证（多窗口令 2026-12-05：禁跑全量）**：
  - 独立构建缓存：`CARGO_TARGET_DIR=.local/timerw5-20261208/target`＋`CARGO_NET_OFFLINE=true`。
  - 期望值自 `e0231-timerev4-{static,emu}.txt` 机械解析并附 LF sha256 钉。
  - 定向套件：`jass_tick_exec_e0211_e0231`＋`tick_runtime_e0231`＋`trigger_journal_e0211_e0231`＋`worldclock_e0231`＋`chain_live_e0231`＋`battle_state_e0211_e0231`＋`evidence_index_format`（对本窗 BLOBFILE 实跑）＋`cargo check -p war3 --lib`＋单文件 `rustfmt --edition 2021 --check`。任务记录写明「全量未跑（多窗口令 2026-12-05）」。
- **账目与提交**：
  - 更新 `docs/evidence/e0231.md` 消费注记二十二（行尾与原档一致）；
  - 提交前 `python -I scripts/window_stage.py sentinel --fix`，重读最新 `HEAD` 后用 `PATH=BLOBFILE` 字节构造三共享档（`docs/EVIDENCE.md` E-0231 行、`docs/TRACKS.md` 对局行、`.zcode/plans/battle-parity-ledger.md` 按提交时点最新末节顺延取号，严禁覆写盘面）；
  - `python -I scripts/window_stage.py commit <本窗圈定文件…> -F <消息>`，**只 commit 不 push**；汇报 commit SHA、轮号、定向读数与沿留未决。

---

### BLIGHT-W6：对局线·纯消费写码（消费 E-0278 增补 BLIGHT-EV6 落码契约 C-B30..C-B35：`FUN_6f0f2e50` 六路事件遍历＋孪生体／`FUN_6f02f0e0` kind1 九步拆除链／T 原语 `-98304.0f` 与 512 点 0 ULP 对拍／`FUN_6f1c3330` 澄清注记／Ipse 16 代理类 RTTI＋`FUN_6f0f3470`／`'Ablr'`·`'Acrg'`·`'Babr'` 语义名＋`IS_IN_CARGO`）

- **开工基线与协作边界**：基点 `HEAD = 3f9e7d0a`（对局台账末节 `R195`）；与本批另五窗并行（`SPLAT-W5`、`MENU-FONT-W`、`UANIM-W7`、`TIMER-W5`、`INPUT-W5`——零文件面交集；本窗文件面限 `crates/war3/src/world_runtime/player_trig_geom/blight_core*`〔`blight_core.rs` 现 2,233 行，按 `docs/PROJECT.md` 本窗新增代码须拆入同级子模块如 `blight_core/ev6_contracts.rs` 或把 `blight_core.rs` 转为目录模块，**不碰 `player_trig_geom/mod.rs` 以外的兄弟模块**〕、`crates/war3/tests/battle_blight_core_e0278.rs` 与 `docs/evidence/e0278.md`，严禁触碰 `tick_consumers.rs`、`unit_anim/`、`game_input/`、`game_hud/`、`render/`、`menuflow/`）。
- **强制前置读物**：先读 `AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/CONVENTIONS.md`（**复用 `crate::math::softfloat::soft_add`** 单源），再通读 `docs/evidence/e0278.md`「增补（BLIGHT-EV6）」全文与三份摘要 `evidence/summaries/blight-ev6-static.txt`（25/25，`b8bac9f3…36b6a`）、`evidence/summaries/blight-ev6-slk.txt`（7/7，`4622a269…2fb`）、`evidence/summaries/blight-ev6-emu.txt`（7/7，`82b281fb…4fc`）。
- **纯消费纪律**：零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断；主目录开发不建 worktree。先写任务记录 `.zcode/plans/battle-blight-w6-20261208.md`（目标、证据 ID、契约与验收输入/预期、未决项）再落码。
- **交付契约（逐项对照 E-0278 增补 BLIGHT-EV6 C-B30..C-B35）**：
  1. **C-B30（G1 `FUN_6f0f2e50` 六路事件遍历＋孪生体）**：登记 `FUN_6f0f2e50` 六路跳表常量表（`0x6f0f2ee8`）、六臂入口/参数/门控与下层 7 子体（list1/list2 双链挂摘对称模型＋case5 写 `[sub+0x48]`）及 `FUN_6f0f3220` 版本过滤孪生体；纯函数转录 `event_walk_6f0f2e50` 分派与 case5/越界跳过行为，对拍 `blight-ev6-emu.txt` E3。
  2. **C-B31（G2 `FUN_6f02f0e0` kind1 九步拆除链）**：登记 `CAgentDestroyEvent` 静态对象 `0x6fb59734`（vt `0x6f952270`）＋`FUN_6f02f0e0` 九步顺序，纯函数转录三情景（refs `1→0` 触 dtor／`2→1` 跳 dtor 仍卸挂接清槽／`[q+0x54]==0` 早退），对拍 emu E2；补记 `CEffectBlight` 槽 13 `0x6f472bb0→0x6f0434f0` 与 `+0x24` `.?AVCAgentTimer@@` 勘正注记。
  3. **C-B32（G3 T 原语常量闭合）**：登记 `ANGLE_WORLD_CONST_VALUE = -98304.0f`（`0xC7C00000`，thunk `0x6f017d60`／`_initterm` `0x6f95086c`）与 `angle_to_world_6f7203e0(n)` 纯函数（复用 `crate::math::softfloat::soft_add`，对拍 emu E1 全域 `n=0..511` 512/512 点 0 ULP），清零 C-B28 中 `0x6fbede8c` 与 `0x6f0529d0` 沿留注记。
  4. **C-B33（G4 `FUN_6f1c3330` 澄清注记）**：零新行为代码；更新 `FN_SLOT_RECORD_ACCESSOR_6F1C3330` 注记＝撤回 EV5 归并形误判、标明 switch 实属 `FUN_6f2bd430`（`0x6f2bd89f..0x6f2bd8ec` 五种族串→`LoadingMeleeBackground`）并记 `e0165 L41`「全空块」实勘误候选。
  5. **C-B34（G5 Ipse 16 代理类 RTTI＋`FUN_6f0f3470`＋共用句柄层引用）**：登记 `IPSE_PROXY_CLASSES` 16 项 RTTI 表（与 `IPSE_BRANCH_TABLE` 1:1 对齐）＋`FUN_6f0f3470` 22 条站表＋共用句柄层引 R191 TIMER-EV4 ④（不复制句柄层）。
  6. **C-B35（G6 `'Ablr'`/`'Acrg'`/`'Babr'` 引擎语义名闭合）**：登记三件 Agile 注册桩/工厂单例/实例 vt/MSVC RTTI（`CAbilityBlightRegen`/`CAbilityCargo`/`CBuffAuraBlightRegen`）＋`[unit+0x5c] bit4` 正名 `IS_IN_CARGO` 及 13 项宿主类虚槽锚＋`Units\AbilityData.slk` Y181 `'Aabr'`→`'Babr'`＋521/534 全 MPQ 负结论带界，清零 C-B16/C-B29 语义名沿留注记。
- **验收与验证（多窗口令 2026-12-05：禁跑全量）**：
  - 独立构建缓存：`CARGO_TARGET_DIR=.local/blightw6-20261208/target`＋`CARGO_NET_OFFLINE=true`。
  - 期望值自 `blight-ev6-{static,slk,emu}.txt` 三份摘要机械解析并附 LF sha256 钉；新/扩测试入 `crates/war3/tests/battle_blight_core_e0278.rs`。
  - 定向套件：`battle_blight_core_e0278`＋`melee_e0278`＋`battle_recycle_guard_e0278`＋`battle_tournament_score_e0278`＋`evidence_index_format`（对本窗 BLOBFILE 实跑）＋`cargo check -p war3 --lib`＋单文件 `rustfmt --edition 2021 --check`。任务记录写明「全量未跑（多窗口令 2026-12-05）」。
- **账目与提交**：
  - 更新 `docs/evidence/e0278.md` 消费注记八（纯 LF 与原档一致）；
  - 提交前 `python -I scripts/window_stage.py sentinel --fix`，重读最新 `HEAD` 后用 `PATH=BLOBFILE` 字节构造三共享档（`docs/EVIDENCE.md` E-0278 行、`docs/TRACKS.md` 对局行、`.zcode/plans/battle-parity-ledger.md` 按提交时点最新末节顺延取号，严禁覆写盘面）；
  - `python -I scripts/window_stage.py commit <本窗圈定文件…> -F <消息>`，**只 commit 不 push**；汇报 commit SHA、轮号、定向读数与沿留未决。

---

### INPUT-W5：对局线·纯消费写码（消费 E-0313 增补 INPUT-FHDRV-EV2 落码契约 C-EV2-2..C-EV2-5：`FUN_6f36ec40` 业务名翻案 `SpriteHit`/`TerrainHit`/`NoHit`＋三路实体分流与 `CTrackable::OnTrack` 勘正／三模式注册注销对称对＋`FUN_6f36c240`／`CMouseEvent` `0.5f` 与 `slot46`/`slot48` 157 类普查模型／`0x6fb66308` 52B 静态镜像域 13 字段＋`FUN_6f78a2d0` 缩放；C-EV2-1 划界登记、严禁碰 `render/`）

- **开工基线与协作边界**：基点 `HEAD = 3f9e7d0a`（对局台账末节 `R195`）；与本批另五窗并行（`SPLAT-W5`、`MENU-FONT-W`、`UANIM-W7`、`TIMER-W5`、`BLIGHT-W6`——零文件面交集；本窗文件面限 `crates/war3/src/game_input/**`、`crates/war3/tests/battle_input_*.rs`〔可新增 `tests/battle_input_fhdrv_e0313.rs`〕与 `docs/evidence/e0313.md`，**严禁触碰 `crates/war3/src/render/**`（归 `SPLAT-W5` 与后续 `SEL-SLOT104-W`）、`game_hud/`、`menuflow/`、`world_runtime/`、`script_runtime/`、`tick_consumers.rs`**）。
- **强制前置读物**：先读 `AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/CONVENTIONS.md`，再通读 `docs/evidence/e0313.md`「增补（INPUT-FHDRV-EV2）」全文与摘要 `evidence/summaries/e0313j-fhdrv-ev2-static.txt`（95/95，`c992dfde…0804`），并核 `crates/war3/src/game_input/{worldframe.rs, modes.rs, router_arms.rs, layout_anchors.rs}` 与 `crates/war3/src/game_input.rs`。
- **纯消费纪律**：零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断；主目录开发不建 worktree。先写任务记录 `.zcode/plans/battle-input-w5-20261208.md`（目标、证据 ID、契约与验收输入/预期、未决项）再落码。
- **交付契约（逐项对照 E-0313 增补 INPUT-FHDRV-EV2 §F/§G）**：
  1. **C-EV2-2（`FUN_6f36ec40` 业务名重磅翻案＋三路实体分流）**：在 `game_input/worldframe.rs`（或新同级子模块如 `game_input/world_pick.rs`）将 `FUN_6f36ec40` 三分支按 `SpriteHit(1) / TerrainHit(2) / NoHit(0)` 命名落码（严格值域 `{0,1,2}` 无 `3`，推翻旧标签「命令卡按钮/世界拖选」与 R188「u/v 零哨兵」；若现有 `game_input` 类型/注释含旧标签须逐处更名或保留清晰过渡并记勘误依据），承载 `[wf+0x1c4]` 静默清旧门（门翻转后首次 `NoHit` 静默清旧不重发离场）与三路实体分流（`'+wgh'` `CGhostImage`→`0x1a0067` `CGhostSpriteTrackEvent`、`'+trk'` `CTrackable`→`enter` 时 `0x1a006a` `CTrackableTrackEvent`→`CTrackable::OnTrack` (`FUN_6f210b30`)→入场门＋订阅门→`0x80208` `EVENT_GAME_TRACKABLE_TRACK` 经 `slot4 fire`、其余→`0x1a0066` `CSpriteTrackEvent`），先离场（`+0x34=0`）后入场（`+0x34=1`）；同步勘正 `FUN_6f210b30` 非「事件 ctor D」并登记四事件类 RTTI 与 `0x6f35edb0` 唯一站宿主（`CWorldFrameWar3::slot14`）。
  2. **C-EV2-3（模式注册/注销对称对＋`FUN_6f36c240`）**：在 `game_input/modes.rs` 落码 `CSelectMode`（`slot9=0x6f372590` 激活注册 `0x1a0066`/`0x1a0067` 并在尾部经 `FUN_6f36f210` 按缓存坐标重跑拾取；`slot10=0x6f373400` 注销）、`CTargetMode`（`slot9=0x6f38c070` 兼置 `[wf+0x1c4]=1`／`slot10=0x6f390c40`）与 `CBuildMode`（`0x6f3c33e0`/`0x6f3c2a90`）对称注册注销模型及三张 `slot3` 跳表锚；落码 `FUN_6f36c240` 清旧 hover 并发离场 `0x1a0066` 纯核。
  3. **C-EV2-4（`CMouseEvent` `0.5f` 与 `slot46`/`slot48` 157 类普查模型）**：落码 `FUN_6f0996e0` 局部变换对象按 `CMouseEvent`（`vt=0x6f956574`，初值 `ui_x=ui_y=0.5f = 0x3f000000`，勘正 R188 `1.0f`）、`FUN_6f097310` 清零与 `FUN_6f097f10` `operator=`；登记并建模 `slot48`（157 类中仅 `CScrollFrame` `0x6f0a3d00` 返回 `[+0x168/+0x16c]` 滚动偏移，余 156 类空桩）与 `slot46`（仅 `CLayer` 恒返 0，余 156 类等价于 `CFrame::slot46`）。
  4. **C-EV2-5（`0x6fb66308` 52B 静态 `CMouseEvent` 镜像域 13 字段＋`FUN_6f78a2d0` 缩放）**：在 `game_input/router_arms.rs`（或新子模块）按 52B 静态 `CMouseEvent`（13 dword，初值 `+0x08=-1, +0x24=+0x28=0.5f`，atexit `0x6f943b00`）建模；仅 `ca` 移动臂（`FUN_6f09bc10`）整拷 `+0x04..+0x30` 12 dword（`c8/c9/cb/cc/cd` 零写镜像域），`FUN_6f09be30` 帧尾传 `&0x6fb66308` 驱动 `FUN_6f0996e0`；OS→UI 缩放核 `FUN_6f78a2d0` 固定乘 `(0.8f, 0.6f)`（`0x3f4ccccd`/`0x3f19999a`）。
  5. **C-EV2-1 边界登记（零 `render/` 改动）**：在 `game_input/layout_anchors.rs` 仅作输入域/世界渲染域划界注记（`CWorldFrameWar3::slot11→FUN_6f368e90→slot104` 归世界渲染/选圈窗，勘正 `CSelectable`/`CItem`/`CDestructable`/`CUnit` 主 vtable 身份，**不实现选圈渲染也不碰 `render/`**）。
- **验收与验证（多窗口令 2026-12-05：禁跑全量）**：
  - 独立构建缓存：`CARGO_TARGET_DIR=.local/inputw5-20261208/target`＋`CARGO_NET_OFFLINE=true`。
  - 期望值自 `e0313j-fhdrv-ev2-static.txt`（95/95）机械解析并带 LF sha256 钉；新/扩测试入 `tests/battle_input_fhdrv_e0313.rs`（或扩 `tests/battle_input_e0335*.rs`）。若旧标签更名触发 `battle_input_e0335*.rs` 断言改锚，须逐处附依据注记。
  - 定向套件：本窗新/扩测＋`battle_input_e0335`＋`battle_input_e0335b`＋`battle_input_e0335c`＋`game_input_e0094_e0213`＋`input_mouse_click_e0174_e0244`＋`world_entry_fxhost_e0231_e0313`＋`evidence_index_format`（对本窗 BLOBFILE 实跑）＋`cargo check -p war3 --lib`＋单文件 `rustfmt --edition 2021 --check`。任务记录写明「全量未跑（多窗口令 2026-12-05）」。
- **账目与提交**：
  - 更新 `docs/evidence/e0313.md` 消费注记十一（纯 LF 与原档一致）；
  - 提交前 `python -I scripts/window_stage.py sentinel --fix`，重读最新 `HEAD` 后用 `PATH=BLOBFILE` 字节构造三共享档（`docs/EVIDENCE.md` E-0313 行、`docs/TRACKS.md` 对局行、`.zcode/plans/battle-parity-ledger.md` 按提交时点最新末节顺延取号，严禁覆写盘面）；
  - `python -I scripts/window_stage.py commit <本窗圈定文件…> -F <消息>`，**只 commit 不 push**；汇报 commit SHA、轮号、定向读数与沿留未决。

---

## 候选池（收班即按补位序补位，总并发不超过 6）

1. **HUD-W10（对局线·纯消费写码）**：消费 `E-0333` 增补（HUD-EV9，R193，`5fe048a8`）契约 **I1–I4**（`FUN_6f0b8580` `CSimpleTop` 层队列登记模型＋52 类 `slot26` 统一登记／`panel_ctrl::cls1_failure_route` 谓词全形闭合＋四查询壳内层四目标注记／`minimap/draw.rs` `[ebp-0x1a0..]` 初值 `(1,0,0,0)` 与 `FUN_6f0e3970` 三站注记／`CUnitDatabase`·`FUN_6f0faac0` 死码·`'AUnP'`·K18 裁决登记）。文件面：`crates/war3/src/game_hud/**`＋`docs/evidence/e0333.md`（与首批六窗零交集，首个空席立补）。
2. **SEL-SLOT104-W（世界渲染/选圈线·纯消费写码；前置＝`SPLAT-W5` 收班）**：消费 `E-0313` 增补（INPUT-FHDRV-EV2，R195）契约 **C-EV2-1**（`CWorldFrameWar3::slot11`→`FUN_6f368e90` 五路 4CC 分拣与待刷数组→三实体 `slot104` 同步边界与 `CUnit::slot104` 三圈槽 `[+0x44/+0x278/+0x48]`）。
3. **MENU-MINIMAP-EV（菜单线·纯取证）**：清账 `MENU-MINIMAP-W`（R126）沿留 `FUN_6f7082b0` 16×16 图标缩放滤波体级（解锁 8×8 Gold/Neutral 与 32×32 CreepCampLarge 图标叠加到屏 9 小地图）＋`SP4-PROFILE-W`（R128）档案行生成与 `FUN_6f291d50` 真身。
4. **INPUT-MODES-EV / Q8B-EV6**：清账 `INPUT-FHDRV-EV2` 沿留（三模式六枚 `0x1a0066`/`0x1a0067` 消费体）与 `Q8B-W4` 沿留（`FUN_6f1fcc80`/`6f206d10` Unit 载荷深体＋`FUN_6f153f60` 基础工作目录前缀）。

---

## 派发与补位记录

### 2026-12-08 第一批（基点 `3f9e7d0a`，6 窗满编，GLM-5.3-Flash）
- `SPLAT-W5`：`sess_7dc4d658-800d-4552-98da-b354f1eb6fd0`（世界渲染线·E-0300 增补十五 S-EV2-1/2/3）
- `MENU-FONT-W`：`sess_6a37de90-794c-4f92-885d-47c89cc61883`（菜单线·E-0334 增补 MENU-EV9）
- `UANIM-W7`：`sess_dd2818ef-24e5-4481-a2bd-e23bbf5c5a12`（对局线·E-0336 增补 UANIM-EV6 C-EV6-1..5）
- `TIMER-W5`：`sess_e732b83c-1734-41ca-bb96-10eb7236c49e`（对局线·E-0231 增补 TIMER-EV4 G1–G5）——**已收班（22:03，`c6cd8dfa`，对局台账 R198）**；核账通过（拆目录模块 `tick_consumers/{mod,anchors,battle}.rs`＋`math::softfloat` 单源；定向 147/147＋`evidence_index_format` 5/5；EVIDENCE E-0231 与 TRACKS TR-BATTLE 纯插入单段合规、e0231.md 与台账纯追加、无跨界件）。因当前仍 3 自派＋3 用户窗＝6 满编，暂不补位 `HUD-W10`。
- `BLIGHT-W6`：`sess_b460a375-b3c7-4e15-be1b-849ecc44caa1`（对局线·E-0278 增补 BLIGHT-EV6 C-B30..35）——**已收班（21:44，`8b7d1fd4`，对局台账 R197）**；核账通过（拆子模块 `blight_core/ev6_contracts.rs` 1,253 行＋测试 +1,093 行；EVIDENCE E-0278 单段 41 字≤50 与 TRACKS TR-BATTLE 纯插入零丢失；e0278.md 与台账纯追加；无跨界件）。因当前仍 4 自派＋3 用户窗＝7 在途，暂不补位 `HUD-W10`。
- `INPUT-W5`：`sess_43d9b506-92d5-4e04-8d31-cf2fe5686e43`（对局线·E-0313 增补 INPUT-FHDRV-EV2 C-EV2-2..5）——**已收班（21:30，`ff98e8b8`＋空提交 `ced392e1`，对局台账 R196）**；核账通过（EVIDENCE E-0313／TRACKS TR-BATTLE 纯插入、单段长全合规、e0313.md 与台账纯追加、`render/` 零触碰）。因同时检测到用户自开窗在途，总并发已达/超过 6 席，**暂不补位 `HUD-W10`**，待在途总数降回 <6 后再补。

## 收班与后续记录（2026-12-08 夜，协调窗代跑核账）

### 六窗收班总览

- `TIMER-W5`／`BLIGHT-W6`／`INPUT-W5`：原窗自收（R196–R198，见上节）。
- `UANIM-W7`：原窗完成实现与验证（定向 10 套件 122/122＋`evidence_index_format` 5/5＋`cargo check --lib` EXIT=0）后停止，**由并行协调窗代跑收班（22:36，`3b8a6eef`，对局台账 R199）**；轮号三让（R196–R198 班中被 INPUT/BLIGHT/TIMER 先落），任务记录与 `e0336.md` 消费注记五的 R198 字样收班时同步更正；核账＝文件面 16 件全中、无跨界件。
- `SPLAT-W5`：原窗完成实现（S-EV2-1/2/3 三契约＋D.1 勘误采纳＋D.3 核修＋FOW 逐顶点查色）后停止，**由并行协调窗代跑收班（22:56，`8e935e45`，世界渲染台账 w44 第㉞轮）**；快照树定向 8 套件 97/97＋`render_splat_gpu_e0300` 5/5（WARP 真像素，运行期零 `SKIP_ENV`）＋`--features render --all-targets` 与出包组合 check 均 EXIT=0＋17 文件 rustfmt 全过。**事故与修复**：提交时三共享档 BLOBFILE 仍以 `3b8a6eef` 为基底，恰逢 `LAN-CHATROOM-W`（`b58a82ab`）数分钟内先落并改 EVIDENCE/TRACKS，其 E-0321 行 token 与菜单台账索引行增量被整文件替换回退——同日三方合并原样恢复（22:58，`74b8fa75`，`evidence_index_format` 对修复 blob 复跑 5/5，六项 token 共存终验全过）；另补漏 `ffdfcefa`（`terrain_cliff_fallback/index_body.rs` 纯排版件）。

### 多窗期结束（用户令 2026-12-08 夜）

- 用户裁决：转入**单窗口开发**。后续收割由用户单窗执行：`LAN-CHATROOM-W`（屏 11 GameChatroom 四块＋TeamSetup/PlayerSlot 控件＋wts/.w3i TRIGSTR 展开，`b58a82ab`，菜单台账 R132）→ `OPTIONS-LEFT-PANEL-W`（选项页左侧面板/背景框与重进复位修复，`01f6feba`）。
- 截至 23:25 该窗在途刀＝`fdf/layout.rs` `UiScale` 分轴定标（`0.8/0.6`，锚 E-0297/E-0313/E-0224）＋`frameui` `_xy` API 族＋menuflow 调用面（与 `MENU-FONT-W` 增量同文件交织，`runtime.rs` 23:20 仍在写入）；`MENU-FONT-W`（E-0334 MENU-EV9 三契约，实现件 `font/misc_ui.rs`／`font/screen_root_chain.rs`／`tests/menu_font_chain_e0334.rs` 在盘）待该窗续收，其任务记录 `.zcode/plans/menu-font-w-20261208.md` 与 `e0334.md` 消费注记五尚未落档。
- 本派工档按「代收入库」惯例（参 `4fd9b136`/`afcd92d0`）入库；垃圾散件 `x`、`bash.exe.stackdump` 留盘未处置。
