# MENU-FOCUS6-W 菜单线纯消费写码窗（菜单台账 R189，2026-12-11）

- **窗代号**：MENU-FOCUS6-W；**E-ID**：E-0325 增补十一（MENU-EV17 R187 纯取证窗，落库 `e7e4bd70`）＝事实㊵–㊺＋勘正候选六件＋沿留六项；**零新 E-ID、零 REA job**（查库命中即引）、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **基准身份**：`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（docs/EVIDENCE.md 基准表行 9/10 实读核符；本窗零 War3.exe 启动）。
- **开工基点**：HEAD `800964c2`（R188 LMLOAD-EV 已落库）。**号位**：任务书预判台账末节 R187，实读末节＝R188（LMLOAD-EV 已落库）＝顺延实取 **R189**（先落保号惯例）。

## 对账结论（先查库，消费即引）

1. `docs/evidence/e0325.md` ①**增补十一**（972–1032 行，事实㊵–㊺＋勘正候选汇总六件＋沿留六项）在档；②**消费注记十**（R181 MENU-FOCUS4-W，903–909）与**消费注记十一**（R186 MENU-FOCUS5-W，961–971）在档，二者**均未消费**增补十一（注记十一尾部「沿留移交」明确把 slot66 纹理槽位名与位语义名（沿留3）、激活谓词 `(+0xb0)&3==0` 等列为沿留）⇒ 本刀消费面无重复登记。
2. `evidence/summaries/e0325m-focusres-ev.txt` 实跑核对：39,366 B／`[PASS]` 129／`[FAIL]` 0／尾行 `-- SUMMARY PASS=129 FAIL=0 SKIP=0`／sha256 `8b23db2f7726997bec99fa66f333df6fa7a21167ebd4daf72919ea73e4a90e54`（与增补十一登记同哈希）。
3. 产品现状（读码核对，未改动前）：
   - **可见性承载**＝`render::frameui` 槽9 守卫（`walk.rs` `FrameWalker::frame`：`flags & SLOT9_GUARD_VISIBLE_MASK != 0 → return`）＋`fdf::frameflags::SLOT9_GUARD_VISIBLE_MASK=3`；`frameui.rs` 模块文档「工程选型 1」原文「位极性未在档」。⇒ **判定：门值已与定谳等价**（`&3 != 0`＝自隐藏∨父隐藏继承），缺的只是位级语义名与逐位断言 ＝ 注释/契约升级面（非极性翻转）。
   - **`fdf/cframe.rs` 帧体承载**＝`FrameBody::flags_c`＋`visible_gate_bits()`（`&3`），`set_parent` 的「0x40 位按父辈继承」是 E-0017 旧模型面（`+0xc` 域），**不是** `+0xb0` 位1 —— `+0xb0` 位1（父隐藏继承）产品无写方。`fdf/` 系属用户窗在途 M 避让域（`render/frameui/editbox.rs` M 在场），**本窗零触碰 fdf**，位1 三写方以纯核承载（`render/frameui/visgate_e0325.rs`，登记不接线）。
   - **slot66 状态索引**＝`menuflow/tabnav.rs::button_state_index`（R186 落纯核，外态读法按**增补十**「bit2 置∨bit9 清⇒0x67」转录）＋`auto_unfocus_on_disable`；产品按钮纹理态承载＝`render/frameui::control_state_backdrop(node, disabled)` 两态名绑定（`ControlBackdrop`／`ControlDisabledBackdrop`）＋CheckBox 勾选高亮子件；**四态索引通道未建**（纹理槽位名沿留）。
   - **域A 承载**＝`MenuRuntime::focus_frame`（`+0x1d4` bit1）＋`defocus_all`／`accept_ring_target`；文档措辞「域A|=2」「使能位」未按位名定谳。
   - **TabFocusNext 注册链**＝`TAB_RING_EDGES` 50 对声明序表（R186）承载，运行期链容器未建模。

## 消费取舍清单（按证据充分度）

| 面 | 证据 | 取舍 | 落点 |
|---|---|---|---|
| ① 位0 自隐藏／位1 父隐藏继承 | 事实㊵ 全转录（16 写站＋A5/A7/A8/A11/A13–A15） | **落码**（纯核＋位级断言）＋守卫契约升级 | `render/frameui/visgate_e0325.rs`（新）＋`frameui.rs` 选型 1 |
| ① 位4/位2/位3/位5 常量 | 事实㊵ 位名段 | 落码（常量＋断言，行为面沿原域） | 同上 |
| ② slot66 四象限外态读法 | 事实㊷（C12/C13 站序） | **落码勘正**（红转绿，见下） | `tabnav.rs::button_state_index` |
| ② 0x64..0x67 名集＋注册体序 | 事实㊷（`0x6f95cbc0`／`0x6f95b2f0`↔`FUN_6f0aad60`） | 落码（名集表＋注册序＋`button_state_name`） | `tabnav.rs` |
| ② CheckBox 第三表 | 事实㊷（`0x6f95b848`↔`FUN_6f0ac630`） | 落码（单列常量，不混按钮名集） | `tabnav.rs` |
| ② 按钮纹理态**接线** | 事实㊷ 取样形＋产品两态承载 | **接线评估＝登记不接线**（索引通道未建；映射名→FDF 属性名未取证不猜） | `tabnav.rs` 档＋`frameui.rs` 文本 |
| ③ 域A bit0 焦点资格／bit1 激活显示 | 事实㊷ 位名段＋E-0074 三线 | 落码（常量＋文档精化，零行为） | `tabnav.rs`＋`runtime.rs` 三处文档 |
| ④ 双端容器哨兵形 | 事实㊶（B1/B5–B9＋首插 head 写） | 落码（`AnchoredChainModel` 纯核＋逐屏声明序对合断言） | `tabnav.rs` |
| ⑤ 四体转录／⑥ 0x23c 池站族 | 事实㊹／㊺ | **不消费**（机制面/分配器语义，无产品接线面；沿留原样） | — |
| ④ d040 宿主屏名表 | 事实㊸ | **不消费**（BN 屏族 P3 后置；CCampaignMenu=屏 7 对合已在 R186 台账） | — |

## 证据契约（写码前钉）

- **位0/位1 极性**：`visible_family(flags) ⇔ (flags & 3)==0`；位0 置＝隐藏（E-0059 极性勘正候选采纳）。守卫 `&3 != 0 → 跳过`＝可见族补集（逐 0..0xFF 全枚举断言）。
- **attach 规则**：`child.bit1 = ((parent & 3) != 0) * 2`；显式 setter `arg*2`；子链重写入参＝`!visible_family(self)`；xor-trick 只动位1。
- **slot52/53 短路**：位0 已到位＝零写（`None`），否则单写入；slot53 清位0 保位1。
- **ctor 初始化窗**：`(父 & !(0x01|0x02|0x10|0x20)) | 0x0C` → `0x0C`。
- **slot66 外态**：`0x67 ⇔ 域A bit2∧~域B bit9`；其余三相 `0x66`（含 bit2 清×bit9 清＝0x66＝勘正点）。内态：bit0 清→`0x65`；bit0∧bit1∧bit4∧域B 位0→`0x64`；余支 `None`。
- **名集**：`{0x64 Hilighted, 0x65 Disabled, 0x66 Up, 0x67 Down}`；注册序 `Hilighted, Disabled, Up, Down`（`bf210` 先→`0x6f95b2f0` 后）；CheckBox 域 `{Checked 0x66, Unchecked 0x67, Depressed 0x68}`。
- **哨兵链**：空链 `{head=~锚, end=自指锚}`；尾插序＝走查序；首插旧端＝锚自身 ⇒ `head` 写；`jle` 终止＝负 ~锚。

## 实现范围（触及件）

1. **新** `crates/war3/src/render/frameui/visgate_e0325.rs`（236 行，纯 LF）：位常量 8 个＋纯核 9 个（`visible_family`／`self_hidden`／`parent_hidden`／`attach_inherit_bit1`／`set_bit1_explicit`／`child_rewrite_arg`／`rewrite_child_bit1`／`hide_self`／`show_self`）＋内部 5 测（零行为接线面：`cframe` 域不改，帧体 `+0xb0` 写方归 `fdf` 窗）。
2. `crates/war3/src/render/frameui.rs`（CRLF 守恒 350→358 行）：`pub mod visgate_e0325;`＋`pub use`＋**工程选型 1 改写**（「位极性未在档」→ 事实㊵ 定谳：位0 自隐藏／位1 父隐藏继承／`&3!=0`＝隐藏／与守卫现值等价＝零行为；`&0x20` 沿 E-0059 原档照录）。
3. `crates/war3/src/menuflow/tabnav.rs`（纯 LF 266→490 行）：档头增补十一三面再消费段；域A/域B 位名常量 6 个；`BUTTON_TEXTURE_STATE_NAMES`／`BUTTON_STATE_REGISTRATION_ORDER`／`CHECKBOX_TEXTURE_STATE_ROWS`／`button_state_name`；`ChainLink`＋`AnchoredChainModel`（`new`/`push_tail`/`walk`/`len`/`head_link`/`end_link`）；`button_state_index` **外态四象限勘正**＋位名常量改写＋接线评估档；`auto_unfocus_on_disable` 位名精化（参数 `enabled_now`→`eligible_now`，语义正名，调用面全位置实参零波及）。
4. `crates/war3/src/menuflow/runtime.rs`（CRLF 守恒 5539→5543 行，**零行为**）：`focus_frame` 字段／`defocus_all`／`accept_ring_target` 三处文档按位名定谳精化（bit1＝激活·持焦显示位；bit0＝焦点资格位；槽66 四态名集已定谳而索引通道未建）。
5. **新** `crates/war3/tests/menu_focusvis_e0325.rs`（420 行，纯 LF）：5 测（T1 摘要字节/sha256/129 PASS/§A–F 节题/A11·A5·B1·C15·TBL 钉值/事实㊵–㊺ 标题/勘正① 原文/勘正② 原文；T2 守卫⇔可见族全枚举＋极性＋attach/setter/重写/短路/ctor 窗；T3 哨兵链空链形/首插 head 写/尾插序＝走查序/12 屏逐屏声明序对合/屏 11 三帧序；T4 外态四象限＋V1'/V3'?／V4' 勘正向量＋名集＋注册序＋CheckBox 域分离＋`0x68` 不入按钮集；T5 位名常量值＋自动失焦门＋索引值域收敛全枚举）。
6. `crates/war3/tests/menu_tabring_e0325.rs`（纯 LF，套件锚更新）：T4 外态向量 **V1/V3/V4 期望按定谳改写**（0x67→0x66 三支）＋T4 注释读法勘正＋档头 R189 勘正注记。

## 定向套件实际输出（全量未跑〔多窗口令 2026-12-05〕）

- `menu_focusvis_e0325`（新）：**5 passed; 0 failed**（默认档，TEMP 通道 `.local/run_test_temp.sh`）。
- `menu_tabring_e0325`（锚更新）：**6 passed; 0 failed**（T1 语料全表对合仍绿）。
- lib `render::frameui::visgate_e0325::`：**5 passed; 0 failed**。
- lib `menuflow::`（fontraster 档）：**138 passed; 0 failed**（R186 基数 138＝零退）。
- lib `menuflow::mouse::`（fontraster 档）：**42 passed; 0 failed**（focus2/3/4/4b/5＋chat_focus＋resolution/scrollbar 全绿）。
- 同域外部套件：`menu_options_widgets_e0315` 7/7／`menu_chat_hist_e0325` 13/13／`menu_chat_scrollbar_e0325h` 6/6（首跑 BUILD-FAIL＝他窗构建占锁的瞬态，复跑绿）／`menu_chatroom_teamsetup_e0321` 6/6／`menu_cull_e0303` 5/5（槽9 守卫面回归）。
- `cargo check -p war3 --features render,fontraster --lib --bin menu_preview`：**EXIT=0**（1 告警＝HEAD 基线 `prmaps_patrol.rs:257 erefs` 未用，零新警）。

### 红转绿记录（勘正机械实证）

先把纯核改回**旧读法**（`pressed || !assembled`）跑新套件 T4：`bit2 清×bit9 清⇒0x66` 断言红（`left: 103 right: 102`），随后复原定谳式并复跑全绿；同刀 `menu_tabring_e0325` T4 旧期望 V1/V3/V4 三支一并改按定谳（V3 支在首跑暴露＝旧期望 `0x67` 与 `b=0x200`（bit9 置）自相矛盾，按事实㊷「bit2∧bit9→0x66」修正）。

## 缺席面（沿留登记，不猜）

1. slot52/53/d450/d3a0/6f099610 直接 caller 全谱语境命名（增补十一沿留1 原样）。
2. `0x64..0x67`/`0x68` 纹理槽位名（名→纹理槽/切片槽映射）与按钮纹理态**索引通道**——产品未建，接线入口登记。
3. 状态名→FDF 属性名（`ControlBackdrop`/`ControlPushedBackdrop`/`ControlDisabledBackdrop`/`ControlMouseOverHighlight`）的字面对应以证据未钉 ⇒ **不猜**，两态绑定按既有 E-0069③ 面维持。
4. 域B 位0 业务名（事实㊷ 只钉 `0x64` 三门之一）；域B bit9 与 FDF 旗标字 `+0x18c` 位级映射闭环（沿留6）。
5. `+0xb0` 位1 在产品 `cframe` 帧体的写方（需 `fdf` 域窗＝用户窗在途 M 避让，本窗零触碰；纯核已就位待接线）。
6. 增补十一沿留 2–5（alloc 第三/四参 Storm 侧语义、`FUN_6f095cb0` 逐句、BN 四类 slot55 逐屏字段名、两 vtable slot66 类身份）——本窗无产品接线面，原样沿留。

## 文件域与避让核对

- 触及：`menuflow/tabnav.rs`、`menuflow/runtime.rs`（文档）、`render/frameui.rs`（文档＋模块声明）、`render/frameui/visgate_e0325.rs`（新）、`tests/menu_focusvis_e0325.rs`（新）、`tests/menu_tabring_e0325.rs`（锚更新）、`docs/evidence/e0325.md`（消费注记十二，纯追加）、`.zcode/plans/menu-parity-ledger.md`（R189 节）。
- **零触碰**：`render/atlas` 系、`fdf`/`font` fields 系（`render/frameui/editbox.rs` M 系用户窗在途）、`render/lightning`、`world_events`/`tick`/`world_sim_sub`、`glue`/`campaign`、`menu_resolution_*`、两份 loadchain-accept 任务记录、`menu-lobby-textx` 任务记录、`cornerseq.rs`/`maplist.rs`（外部菜单窗 M）、`evidence/parsers|summaries` 新增件（`probe_e0168b_residual.py`/`e0168b-residual.txt`＝他窗在途）零卷入、`dist`/`.local` 不入仓。
- **零** War3.exe 启动/attach、**零**运行期探针、**零**视觉判读、**零** REA job。
