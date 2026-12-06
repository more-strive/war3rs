# LMCREATE-W 消费刀任务记录（2026-12-06，屏 9 创建游戏设定——用户截图对拍缺口中的可消费面）

- **任务来源**：用户发原版 1.27a「创建游戏设定」截图（2559×1440，DotA v6.83d 选中）回执「和菜单预览包差很多」。只读机械诊断（第 114 轮包 `453ccdf3…` 与上一包 `c6c0cbe3…` 两包同形）把缺口分成三类：已有证据/FDF 可直接消费（本刀）／证据洞（登记，归取证窗）／全局渲染管线项（登记，归渲染线）。诊断工件 `.local/creategame-parity-20261206/`。本刀＝**纯消费写码窗**：零 REA job、零新 E-ID、零 War3.exe 启动/attach、零新取证。
- **开工核**：HEAD `93328b11`；`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（13,187,048 B）、`War3.exe` `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`——与基线同值。主目录 `crates/war3/src/{menuflow,render}` 开工时零在途改动（他窗 M-TEXT 线已落库 `419061ad`）。
- **证据依赖（全部在库，先查库命中即引）**：
  - **E-0315 事实③＋契约 C3**（`CSlider`：ctor 缺省 `min 0.0/max 1.0/value 0.0/step 0.01/layout 0`；Thumb 偏移 `vt[69] 0x6f0ab140`：`t=(value−min)/(max−min)`、`pos=(sliderW−thumbW)×t`、`SetPoint(LEFT=3, slider, LEFT=3, pos, 0)`；鼠标 `slot59 0x6f0ab220`／拖 Thumb `slot3 0x6f0ab260` 统一走 `FUN_6f0ab440`：`ratio=(coord−slider.left)/(sliderW−thumbW)`→`val=min+max(0,max−min)×ratio`→域 B bit9 清时 round-half-away-from-zero 步进→钳 `[min,max]`→`0x40100064`；按 `SliderMinValue/MaxValue/StepSize/InitialValue/LayoutHorizontal`＋`SliderThumbButtonFrame` 定位）。
  - **E-0325 ③**（屏 9 `CLocalMultiplayerCreate::slot55 0x6f2bda90`；`GameSpeedSlider`＝`case 4` `FUN_6f2e6440`：截断 `[slider+0x1f4]`→`0→SLOW/1→NORMAL/2→FAST/else→UNKNOWN`→写 `GameSpeedValue (+0x1d8)`）。
  - **E-0331 事实①＋探针 Q1-4**（屏 9 slot55 体内 `call 0x6f0ab340`（滑条事件注册）／**`call 0x6f2e6440`（速度体在入屏序内）**／`call 0x6f2a16f0`／`call 0x6f09ca50`；摘要 `e0331-lan-subscreens.txt` sha256 `9e68e1bf…f21385` 21/21）。
  - **E-0275④**（`CTextFrame::SetText` `FUN_6f0aa130`→产品承载 `render::RuntimeTextMap`；第 106 轮 M-TEXT-W 已消费为「出字器对覆写帧以覆写文本顶替编译期 `Text`、自适应测量同取覆写文本」）。
  - **E-0223 事实⑤＋消费注记五**（AlphaMode：纹理不透明位→`0=DISABLE`/否则 `2=BLEND`；BLEND＝`(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)` RGB/α 双通道〔E-0234 表对档 2〕＋alpha test ref 4/255；生产端「自载荷 α 计算」为等价判据承载注记）。**E-0085②/E-0100⑤**（AlphaMode 枚举 `DISABLE=0/ALPHAKEY=1/BLEND=2/ADD=3/MODULATE=4/MODULATE2X=5`）。
  - **E-0317 ④**（行选中高亮底框色 `DAT_6fb68ec0=0x990000ff` ARGB 半透蓝）、**E-0315 ⑤**（Options 确认暗幕 `0xaa000000`）、**E-0334 增补**（展开菜单悬停子件色，语料两色恒 0）——`builtin://solid_white` 载体四类生产端所承载的颜色。
- **原版文件数据（直读，源哈希在档）**：
  - `UI\FrameDef\Glue\LocalMultiplayerCreate.fdf`：`war3.mpq`（sha256 `0516a94a…`）与 `War3Patch.mpq`（`873825f5…`）两档**字节同一**（文件 sha256 `bda5d5e61571692c041bda88ef351ba5cdc32de89a0277a4530cd13501b1d6ea`，6443 B）。`GameSpeedSlider`：`Width 0.23725`／`Height 0.032`／`SliderMinValue 0`／`SliderMaxValue 2`／**`SliderInitialValue 2`**／`SliderStepSize 1`／`SliderLayoutHorizontal`／`SliderThumbButtonFrame "GameSpeedThumbButton"`（`Width 0.016`×`Height 0.016`）；`GameSpeedValue INHERITS "StandardLabelTextTemplate"`，`SetPoint LEFT, "GameSpeedSlider", RIGHT, 0.015, 0.0`，**无静态 `Text`**。
  - `UI\FrameDef\Glue\StandardTemplates.fdf`（`War3xLocal.mpq` `973f32a6…`；文件 sha256 `5abcba7ab502e5bb5f703eb6e6428aa557f675a4e626049b56fbf256c0c3d73a`，42243 B）`StandardLabelTextTemplate`：`FrameFont "MasterFont", 0.013`、`FontJustificationH JUSTIFYLEFT`、`FontJustificationV JUSTIFYMIDDLE`、`FontFlags "FIXEDSIZE"`、`FontColor 0.99 0.827 0.0705 1.0`、`FontShadowColor 0.0 0.0 0.0 0.9`、`FontShadowOffset 0.001 -0.001`。
  - `UI\FrameDef\GlobalStrings.fdf`（`War3Patch.mpq`；文件 sha256 `8f15e34c8b05a915daa4c3f55c5e00b5eaae6f5a792992a88056ab09bd9552d7`）：`FAST "快"`／`NORMAL "普通"`／`SLOW "慢"`／`UNKNOWN "未知的"`。

## 证据契约（写码前定；每条＝依据→产品承载→验收输入/预期）

### K1（② Thumb 偏移公式）

- **依据**：E-0315 事实③ `vt[69] 0x6f0ab140`（上文全式）。
- **产品现状（缺陷）**：`lan.rs::LanCreateExtras::apply_to_overlay` 硬编码 `track_ui = 0.14`、`thumb_offset = (game_speed/2)×0.14`——与 `sliderW−thumbW` 无关的估值；值 1 时旋钮落 `[104,120]`、值 2 落 `[174.375,190.375]`（ui_scale=1000）。
- **承载**：`SliderState::thumb_offset(slider_len_ui, thumb_len_ui)`（Options 屏同一承载，`options_widgets.rs` 同式）——滑条矩形取自适应基础布局，拇指宽取 FDF `SliderThumbButtonFrame` 指名帧的 `Width`。
- **验收**（真语料屏 9 树，HOST 800×600、ui_scale 1000）：滑条矩形宽 `0.23725×1000 = 237.25`；`off_ui` 与拇指帧左沿（`L`＝滑条矩形左沿）：

  | 值 | t | off_ui（期望） | 拇指矩形（期望） |
  | --- | --- | --- | --- |
  | 0 | 0.0 | 0.0 | `[L, L+16]` |
  | 1 | 0.5 | `(237.25−16)×0.5 = 110.625` | `[L+110.625, L+126.625]` |
  | 2 | 1.0 | `221.25` | `[L+221.25, L+237.25]` |

### K2（② 鼠标→值映射）

- **依据**：E-0315 事实③ `FUN_6f0ab440` 全式（`ratio=(coord−slider.left)/(sliderW−thumbW)`→`val`→步进→钳）＋E-0325 ③ `FUN_6f2e6440` 键表。
- **产品现状（缺陷）**：`update_speed_from_x` 以 `frac=(x−L)/sliderW` 再 `round(frac×2)`——分母少了 `−thumbW`，档位界在 `L+59.3125`／`L+177.9375`。
- **承载**：`SliderState::set_value_from_coord(coord, 0.0, slider_len_ui, thumb_len_ui)`（Options `update_slider_from_px` 同式）→ `FUN_6f2e6440` 键表（四键：越域 `UNKNOWN`）→ 标签。
- **验收**（`x` 相对滑条矩形左沿，px；证据档位界 `55.3125`／`165.9375`）：

  | x | ratio→val→步进 | 期望键 |
  | --- | --- | --- |
  | 0 | 0 | SLOW |
  | 54.8125 | 0.2477→0.4955→trunc(0.9955)=0 | SLOW |
  | 55.3125 | 0.25→0.5→trunc(1.0)=1 | NORMAL |
  | 110.625 | 0.5→1.0 | NORMAL |
  | 165.4375 | 0.7477→1.4955→trunc(1.9955)=1 | NORMAL |
  | 165.9375 | 0.75→1.5→trunc(2.0)=2 | FAST |
  | 221.25 | 1.0→2.0 | FAST |
  | 237.25（右沿，命中域含端点） | 1.0723→2.1447→trunc(2.6447)=2→钳 2 | FAST |
  | −0.5（矩形外） | 不命中 | 状态不变 |

  区分向量：`x=56.3`（旧映射判 SLOW／证据 NORMAL）、`x=166.9`（旧映射 NORMAL／证据 FAST）。拖动（`handle_mouse_move`）同一映射。

### K3（④ 滑条初值与入屏标签）

- **依据**：FDF `SliderInitialValue 2`→E-0315 契约 C3（按 `InitialValue` 定值）→E-0331 事实①（slot55 入屏序内调 `FUN_6f2e6440`）→E-0325 ③（键表→写 `GameSpeedValue`）→GlobalStrings。
- **产品现状（缺陷）**：`LanCreateExtras::new` 硬编码 `value 1.0`／`game_speed 1`／标签 `NORMAL`「普通」，FDF 属性零读取。
- **承载**：装配期 `apply_fdf_slider(arena, tree, root)`（FDF apply 面：`SliderMinValue/MaxValue/StepSize/InitialValue/LayoutHorizontal/SliderThumbButtonFrame`，Options `assemble` 同式）；`new` 取 CSlider ctor 缺省（E-0315③）。入屏写方＝装配后立即按滑条值刷新标签（slot55 序内 `FUN_6f2e6440`）。
- **验收**：真语料装配后 `speed_slider == {Horizontal, min 0, max 2, value 2, step 1, stepped}`、`game_speed == 2`、键 `FAST`、标签 `resolve("FAST")`（zh-CN 语料 `快`）。无 FDF 的 `new`/`default`：`{Horizontal, 0, 1, 0, 0.01, 不步进}`→键 `SLOW`（ctor 缺省 value 0.0）。

### K4（⑤ 速度值标签出字）

- **依据**：FDF（`GameSpeedValue INHERITS StandardLabelTextTemplate`，无静态 `Text`，`LEFT→GameSpeedSlider RIGHT 0.015`）＋E-0325 ③（运行期 `SetText` 回写）＋E-0275④（`SetText`→`RuntimeTextMap` 承载）。
- **产品现状（缺陷）**：`runtime.rs` 屏 9 直发站硬编码 `[1.0,0.85,0.2,1.0]`、字号 `0.011` 源 `px_h`、可用宽取空文本帧的零宽矩形（`max(…,1.0)`）→「普通」竖排折两行、每字 5×8 px（第 114 轮包 quad 审计 `[287,91,292,99]`／`[287,102,292,110]`）。
- **承载**：`WidgetRenderOverlay.runtime_text`（`RuntimeText { text: 标签, valign: None }`＝沿用 FDF `JUSTIFYMIDDLE`）→ 既有出字器（帧自身模板字体 0.013／模板色／FIXEDSIZE／阴影；自适应宽取覆写文本＝单行不折）。屏 9 硬编码直发站撤销（避免双发）。
- **验收**：`ov.runtime_text[GameSpeedValue] == {text: 标签, valign: None}`；出字（`fontraster` 档）＝`text_markup_quads_e0224_anchored(标签, 0.013 字号链, FIXEDSIZE, Left, Middle, 单行宽, 模板色 0.99/0.827/0.0705, 帧矩形)` 逐 quad 相等，行数 1，帧左沿 `滑条右沿 + 0.015×ui_scale`；标签随滑条值变（SLOW/NORMAL/FAST 三态）。

### K5（③ 局部：合成纯色载体走混合）

- **依据**：E-0223 ⑤（BLEND＝`(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`＋alpha test）×E-0317 ④／E-0315 ⑤（载体所承载色为 ARGB 半透：`0x990000ff`／`0xaa000000`）。
- **产品现状（缺陷）**：`FrameVisual::append` 自载荷 α 定档——`builtin://solid_white` 载荷 `[255,255,255,255]` 不透明→`mode 0`（混合关），半透明度在**顶点色**上的纯色 quad 被直写：选中条读数 `(19,20,255)`（原版截图同类位置 `(8,8,163)`，仅作汇报不作实现依据），不与其下列表底混合。
- **承载**：
  1. 载体逐纹理档改走混合（`append` 对 `SOLID_WHITE_TEX_KEY` 记 [`SOLID_FILL_BLEND_MODE`]）。
  2. **载体专用 α 覆盖累加管线**：RGB 同档 2，α 通道 `(ONE, ONE_MINUS_SRC_ALPHA)`。推导（产品两段合成架构的数学必要条件，非原版行为猜测）：UI 画入透明目标再以 `quad.rs::with_blend` `(ONE, ONE_MINUS_SRC_ALPHA)` 叠到场景，与原版单段 GL 的 RGB 结果逐位相等的充要条件是目标 α＝覆盖度 `1−Π(1−a_k)`；沿档 2 单式（α 自混 `a²+d(1−a)`）时，半透纯色叠不透明底残留 `a−a²` 场景渗漏、叠空底只剩 `a²` 覆盖度（暗幕 `0xaa000000` 会由 33% 场景亮度变成 56%）。该哨兵值**不在原版 AlphaMode 枚举域 0..5 内**（产品内建载体专用；`pipeline_for_mode` 既有「其余值走不透明」承载收窄为仅此一值分流）。α 因子是产品架构下的等价承载注记，不是原版状态取证值。
- **验收**：
  - `append`：含 `SOLID_WHITE_TEX_KEY` 的绘制表→`texture_modes` 对应位＝`SOLID_FILL_BLEND_MODE`；不透明 BLP 载荷→`0`、含 α 载荷→`2`（既有行为不变）。
  - 像素（WARP，`Rgba8Unorm`，`render_list_to_rgba8`）：纯色 `(0,0,255)` α=0.6——叠不透明底 `(18,18,20,255)`：RGB `0.6×src+0.4×dst = (7,7,161)` ±2、**α=255**（场景零渗漏）；叠空底：RGB `(0,0,153)`、**α=153**；对照臂（档 2 单式）：叠不透明底 α=`0.36×255+0.4×255≈194`、叠空底 α≈`92`。
  - 产品离屏复测（`drive_cg.py --plan create2`，确定性像素读数）：选中条不再饱和直写（与列表底混合）；`QUAD-TEX … builtin://solid_white` 行 `mode=255`。

## 未决项（登记；不投 job、不猜值）

### 证据洞（归取证窗，本刀零 REA job）

1. **列表内容内缩与行锚公式**：`+0x200..+0x20c = 0x013125f×4` 四浮点在槽 72 `FUN_6f28df10`／`FUN_6f0bd7c0/bd960/bd8a0` 实参中的角色（E-0169 事实⑦只登记了值未登记角色）；产品行贴容器边、参考选中条为容器各缩 13.125。
2. **行顶内缩**：参考行顶 155.0（容器顶+10.75）≠四向 13.125。
3. **MinimapImage 装载体** `FUN_6f294f60`（E-0317⑤／E-0331 未决 e；DotA 档内 `war3mapMap.blp` 现成，产品屏 9 无小地图 quad）。
4. **列表显示名提取** `FUN_6f76dfc0`（E-0316 沿留；产品行名带 `.w3x` 扩展名）。
5. **auth kind 判定** `FUN_6f76e060`（E-0317 未决②；产品对 DotA 画 `Icon-Map-Unknown` 且顶行整体左移约 18 px）。
6. **地图介绍多行折行与链接着色**（参考 2 行＋空行＋蓝色链接行；产品单行 13 字形）。
7. **行选中高亮帧的原版纹理与其不透明位**（`+0x1f0` 底框所用纹理未取证——本刀只按已登记 ARGB 半透语义让载体走混合，纹理身份不猜）。

### 全局渲染管线项（归渲染线；本刀只修载体局部）

8. **BLEND 档 α 通道自混渗漏（E-0223 未决⑤a 延伸）**：所有 `mode 2` 纹理 quad（文字反锯齿边、贴图 α 边）沿档 2 单式写 α＝`a²+d(1−a)`，经两段合成后每个半透像素渗漏 `a−a²`（最大 25% @a=0.5）的 3D 场景。修法与本刀 K5 载体管线同式（α 通道覆盖累加），但会改动 `render_direct_e0216::blend2_mode_semantics_e0223_e0234` 的 α=191 锚与全 UI 边缘像素锚——须渲染线单刀重制锚，多窗期不在此落。

**核后销案一条（原拟登记「UI 在 sRGB 目标上线性光混合」，不成立）**：产品离屏复测选中条读数 `(13,14,170)`＝数值域混合 `0.6×255+0.4×43`（线性域预测 ≈204 不成立）；核对 `menuflow/window.rs`：surface 取非 sRGB 格式（`find(|f| !f.is_srgb())`）、3D/UI 分离目标与合成附着恒 `Rgba8Unorm` ⇒ UI 混合在存储值域，与原版固定管线同域（`backend.rs` 的 sRGB 目标变体不在菜单窗路径）。不入渲染线账。

### 同族未动面（登记）

9. **屏 9 重入复位语义**：原版每次 `SetScreen(9)` 重建屏对象→FDF 重应用；产品帧池与 `LanCreateExtras` 跨次进入持久（滑条值保持上次离开态）。重入重建未逐屏取证登记，产品未改。
10. 屏 8 `GameSpeedValue`／屏 11 `GameNameValue` 仍走 `runtime.rs` 硬编码直发站（白色、`0.011` 源字号、右/左对齐硬编码）——同族不一致面，本刀未对参考测，未动。
11. `SliderThumbButtonFrame` 宽缺席时的回退 `0.016` 沿 Options 既有工程缺省（按钮帧 ctor 缺省宽未取证）。

## 实现范围

- `crates/war3/src/menuflow/lan.rs`：`LanCreateExtras` 重写——`speed_slider: SliderState`／`game_speed: u8`（键 `UNKNOWN` 时保持前值）／`speed_label`／`speed_labels: [String; 4]`／`dragging_speed`／`thumb_len_ui`／`subscreens`；`SPEED_KEY_TABLE`／`DEFAULT_THUMB_LEN_UI`；`new`（CSlider ctor 缺省）＋`apply_fdf_slider`（FDF apply 面：`SliderMinValue/MaxValue/StepSize/InitialValue/LayoutVertical`＋`SliderThumbButtonFrame` 轴向长度，随后 `sync_speed_from_slider`）＋`set_speed`；`update_speed_from_x` 改走 `set_value_from_coord`；`apply_to_overlay` 新签名 `(arena, tree, root, host, ui_scale, adv, ov)`——滑条矩形取自适应基础布局、拇指偏移（UI 单位）入 `ov.slider_thumbs`、标签入 `ov.runtime_text`；内部单测两条随改（缺省→`SLOW`；e2e 入屏态 `FAST`／`speed_slider.value == 2.0`）。`handle_mouse_press/move/release` 仅两处调用点随改。
- `crates/war3/src/menuflow/assemble.rs`：屏 9 装配后 `apply_fdf_slider(&menu.rt.mgr.arena, &slot9.tree, slot9.root)` 并挂 `menu.lan_create_extras`。
- `crates/war3/src/menuflow/runtime.rs`：屏 9 叠层调用点随签名；撤销屏 9 `GameSpeedValue` 直发站（LAN 动态文字门 `matches!(cur, 8 | 9 | 11)`→`8 | 11`）；`FrameVisual::append` 载体档＝`SOLID_FILL_BLEND_MODE`；新增 lib 单测 `frame_composition_solid_fill_carrier_uses_fill_blend_mode`。
- `crates/war3/src/render/frameui.rs`：`pub const SOLID_FILL_BLEND_MODE: u8 = 0xff`（产品内建载体档，文档注明不在原版枚举域）。
- `crates/war3/src/render/frameui/backend.rs`：`FramePipeline.pipeline_solid_fill`（同一 blend 着色器；RGB `(SrcAlpha, OneMinusSrcAlpha)`、α `(One, OneMinusSrcAlpha)`）＋`pipeline_for_mode` 按该值分流。
- `crates/war3/tests/menu_lmcreate_widgets_e0325.rs`（新，1007 行）：T0 身份门（FDF/LMCreate 两档字节同一/摘要 blob 哈希）／T1 K3／T2 K1／T3 K2 九点表＋区分向量／T4 K4 运行期文本覆写／T5 K4 出字向量（`fontraster` 门内）／T6 K5 WARP 像素与对照臂。
- `crates/war3/tests/menu_lan_e0325.rs`：t3 调用点随签名；旧缺省钉两条（`default`→`NORMAL`、`set_speed(2)`→`FAST`）即被修缺陷的锚，改两段断言（ctor 缺省：`default`→`SLOW`、未应用 FDF 时 `set_speed(2)` 钳制落 `NORMAL`；FDF apply 后 `game_speed == 2` 且三档往返）。
- 零 REA job、零新 E-ID、零 War3.exe 启动/attach/终止、零视觉判读。

## 验证结果

**口径**：隔离树（`git archive 93328b11`＋本窗 7 文件叠置＋testdata Junction＋`CARGO_TARGET_DIR` 复用主目录 `target`）；主目录因他窗在途半改（`script_runtime/*`、`world_runtime/boolexpr/*` 等，`TriggerHost::leaf_blocked` 签名先改）lib 编译红，不作验证面。收班时 HEAD `e896d34f`（他窗 SPLAT-EV `28d6a41b`／`e896d34f`，纯文档零 `crates/`；取数基守卫 `git diff --quiet 93328b11 HEAD -- crates/ Cargo.toml Cargo.lock .cargo` 无变）。

- **新套件** `menu_lmcreate_widgets_e0325`：默认 **6/6**；`render fontraster` **7/7**。读数：滑条矩形 `[34.375,84.55,271.625,116.55]`；拇指 v0 `[34.375,92.55,50.375,108.55]`／v1 `[145.0,…,161.0]`／v2 `[255.625,…,271.625]`；K4 标签帧 x0=286.625（滑条右沿+15）、cy=100.55，「快」主 quad `[286.625,93.05,299.625,106.05]`、阴影 `[287.625,94.05,300.625,107.05]`；「普通」两字形同一行；K5 像素：α=0.6 纯色叠不透明底→`(7,7,161,255)`、叠空底→`(0,0,153,153)`，对照臂档 2 单式 α≈194／92。
- **lib 过滤 `menuflow::`**：默认 **62 过/0 红**；`render fontraster` **63 过/0 红**（含新单测）。
- **同域定向 25 套件**（清单 `.local/lmcreate-w-20261206/suites-default.txt`）：默认 **25/25 二进制、194 过/0 红**；`render fontraster` 档 25 套件（`suites-gated.txt`）**24/25 二进制、207 过/1 红**——唯一红 `font_pixels_e0235::menu_tree_text_scale_bands`（主菜单树字形均高 8.9<9.0）＝**HEAD 存量**：OPTIONS-ALIGN-W 2026-12-04 任务记录 `.zcode/plans/options-align-20261204.md`（`f6ddaef1`）已在纯 HEAD 树复现同读数并定因（zh-CN 语料＋该测试 provider 无 CJK 接管），归 font_pixels 归属窗；其路径（`emit_screen_text_quads`×`MainMenuFrame` 树）不经过本刀改动的任何函数。`menu_lan_e0325` 8/8 两档（t3 修后）。
- **`cargo check -p war3 --all-targets`**：默认 **0 错**（148s）；`--features fontraster` **0 错**（114s）；触及的 lib 文件零新告警。
- **格式/行尾**：rustfmt `--check` 六件 rc=0；`assemble.rs` rc=1 的 4 处 diff 均为 HEAD 既有 import 排序（HEAD 版同 rc=1），不在本窗 hunk，未动。行尾按字节核：`runtime.rs`／`frameui.rs`／`backend.rs` 纯 CRLF（3728／348／810）不变，其余 LF。
- **产品离屏复测**（隔离树构建 `menu_preview.exe` sha256 `bf074491cbc1b973d013360d11481230caa3d0c94f3b0878c07310c5b108cd95`，10,516,992 B，仅拷 `.local/`、发布位未动；驱动 `drive_cg.py --plan create2`，5ms 巡视最大在屏 10.6ms；读数脚本 `.local/lmcreate-w-20261206/measure_after.py`，修前=第 114 轮包 `run2-dotA`／修后=`run3-dotA`）：

  | 面 | 修前（第 114 轮包） | 修后（本刀构建） |
  | --- | --- | --- |
  | 拇指 quad | `[104,93,120,109]`，球心 x 112.65 | `[256,93,272,109]`，球心 x 264.33（证据式 34.375+221.25=255.625） |
  | 速度值标签 | 2 字形 5×8 两行（`atlas://lan/page2`，硬编码色 `[1.0,0.85,0.20]`） | 单字形 13×13 一行＋阴影 (+1,+1)（模板金色，金字像素 `(239,200,19)`） |
  | 选中条像素（DotA 行内） | `(19,20,255)` 饱和直写 | `(13,14,170)`＝`0.6×(0,0,255)+0.4×(31,33,43)` |
  | `builtin://solid_white` 逐纹理档 | `mode=0` | `mode=255` |

- **文档门**：`evidence_index_format` 隔离树 **5/5**（本窗 EVIDENCE blob，基 `e896d34f`）。
- **全量未跑（多窗口令 2026-12-05）**；原版一致性未验收。

**事故如实记（违反多窗令一次）**：定向回归驱动 `run_suites.sh` 重写为读清单文件后，在 `cd "$TREE"` 之后才去读**相对路径**的套件清单——重定向失败使 `while read` 不执行、`--test` 参数为空，`cargo test -p war3 --no-fail-fast` 实际跑成**整 crate 全部测试目标**（约 9 分钟、118+ 个二进制；13:44:49 起）。13:53 从进程命令行发现后立即 TaskStop，并 `taskkill //PID <自家 bash> //T //F` 逐 PID 清掉本窗残留的 bash→rustup→cargo 链（他窗 `cargo check` 与 rust-analyzer 进程未触碰）。驱动已修三道门（清单在 `cd` 前转绝对路径＋存在性判、每套件名对应 `tests/<名>.rs` 存在、`--test` 参数非空；跑完核 `Running` 数＝套件数），修后才得到上述定向读数。该轮整 crate 读数不作为本刀验证依据。

**环境纪事**：开工期间用户 war3.exe（PID 39740，13:34 起）监听 `127.0.0.1:6112`——未触碰；其间 lib 单测 `menuflow::lan_net::…loopback` 一条环境红，端口空闲后复测 62/0。产品离屏复测启动前核实 war3.exe 已退出、6112 空闲（产品 LAN 发现回退路会向 `127.0.0.1:6112` 发 `0x2F`，用户游戏在线时不跑产品）。

## 登记与收班

- **主提交 `7b4d7cf8`**（2026-12-06 14:45；files changed=16 逐项核对，+1545/−95）：码/套件 7 件（`menuflow/{lan,runtime,assemble}.rs`、`render/frameui.rs`、`render/frameui/backend.rs`、`tests/menu_lan_e0325.rs`、新 `tests/menu_lmcreate_widgets_e0325.rs`）＋任务记录＋菜单台账 R115 节＋四详情档消费注记（e0325 二／e0315 五／e0331 三／e0223 六）＋EVIDENCE 四行开发列 token 与状态句＋TRACKS 八行（总览 TR-GLUE 行、台账末节索引菜单行、TR-GLUE 可写刀/待取证/前沿、TR-RENDER 可写刀/待取证/前沿）＋README 菜单线句。零卷入他窗在途件（battle 线 `script_runtime/*` 等仍未提交，未动）。
- **blob 基＝`73f98fc9`**（`--base` 钉定＝提交时 HEAD）：开工 `93328b11` 之后他窗先落后落 SPLAT-EV（`28d6a41b`／`e896d34f`）与 HUD-EV3 四笔，均纯文档零 `crates/`——取数基守卫 `git diff --quiet 93328b11 73f98fc9 -- crates/ Cargo.toml Cargo.lock .cargo` 无变，代码验证不必重取；文档门 `evidence_index_format` 按最终 HEAD 的 blob 复跑 5/5。
- **提交后盘面核**：EVIDENCE／TRACKS／README／台账／e0315 五件由 `_post_commit_sync` 自动对齐（盘面==新 blob 字节）；e0325／e0331／e0223 三件回 `SKIP-WORKTREE-SYNC`（纯 LF blob＋CRLF 盘面）＝良性——核盘面归一后==基点 blob、无他窗在途，手工写回「新 blob×CRLF 检出形」后 `git status` 净。两件 `EOL-NORMALIZE`（`frameui.rs`／`backend.rs` 盘面 CRLF 检出形→入库 LF）为守卫规则②的常规回执。
- **隔离树清理**：`cmd /c rmdir tree\testdata` 摘 Junction（主 `testdata` 完好）→ `dir /S /AL` 零重解析点 → `rm -rf tree`。工件留存 `.local/lmcreate-w-20261206/`：`measure-before.txt`／`measure-after.txt`（修前/修后读数）、`run3-dotA/`（`run.log`＋`s9.png`＋`s9_dotA_c.png`）、`final.summary.txt` 与各轮日志、`run-INCIDENT-wholecrate-aborted.log`（事故记录）、驱动与账目脚本、`menu_preview.exe`（`bf074491…`，本刀构建，供复测；发布位 `dist/menu-preview/` 未动仍为第 114 轮包 `453ccdf3…`；主目录 `target/release/menu_preview.exe` 被本次构建覆盖为同哈希——可再生构建产物）。
- 本节为提交后回填（账目补丁提交）。全量未跑（多窗口令 2026-12-05）。
