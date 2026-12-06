# HUD-W3 任务记录：E-0255/E-0333 增补（HUD-EV3）Q1–Q4 消费（格式文本写站＋CSimpleRender 实体／资源条建帧契约＋FPS·内存两帧／tooltip 帧本体＋行集链＋终局布局＋处理器四门／小地图相机视口地面多边形）

- 窗口：HUD-W3（纯消费写码窗，对局线；派工档 `.zcode/plans/parallel-development-prompts-20261205c.md` 第十二批·补位二十六）
- 开工：2026-12-06；零 REA job、零 War3.exe 启动／attach、零探针与摘要改动、零新 E-ID
- 状态：**进行中**（收班节见文末）

## 一、目标

消费 `docs/evidence/e0255.md`「增补（HUD-EV3）」Q1 与 `docs/evidence/e0333.md`「增补（HUD-EV3）」Q2／Q3／Q4，验收向量＝`evidence/summaries/e0333d-hud-ev3-emu.txt`（57 检：§1 V1–V5／§2 V1–V6）与 `evidence/summaries/e0333d-hud-ev3-static.txt`（197 检）。五件（可各自成刀；本窗合为一刀）：

- (a) 格式文本写站 `FUN_6f0c1020` 逐句＋CSimpleRender 实体（emu §1 V1–V5 执行台向量档）。
- (b) 资源条建帧契约（ctor 前置／四盖／FPS·mem 两帧参数／两站接收者落点）＋语料钉（static §1/§2/§3/§4/§7 静态钉级）。
- (c) tooltip 帧本体（CToolTipWar3 ctor 面）＋行集链三步＋终局布局＋显隐门＋处理器四门（emu §2 V1–V6 执行台向量档＋ctor 整函数钉转录档）。
- (d) 小地图相机视口地面多边形 `FUN_6f0d2370`（308 条钉；**转录级、未对拍**——变换核 `FUN_6f1abb40` 黑盒＝显式输入）。
- (e) 屏上发射边界（登记不造帧——入口清单落消费注记）。

**Q7／Q8 不进本窗**：两节零钉值（探针头注「Q1–Q4 静态字节钉」，static 27 个整函数钉与 emu 57 断言全属 Q1–Q4）——portrait.rs 现状保持，补钉归 HUD-EV4。

## 二、开工核对

- 开工 HEAD=`513dba97`（FXENV-W 任务记录收班节回填，纯文档）；`git log -3`＝513dba97→e684273d→cdba4aab。任务书行号已对 HEAD 核过。
- 盘面他窗在途件（只读不碰）：`game_input/{ability_button,pickup}.rs`（INPUT-W2）、`script_runtime/player_trig_geom_natives/player.rs`＋`script_runtime/tick_exec/{native/collections.rs,native/nested.rs,records.rs,runtime.rs}`（BOOLEXPR-4）、`.zcode/plans/battle-fxenv-w-20261206.md`（FXENV-W 账目补项）——与本窗文件面零交集。
- 目标二进制：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（双探针逐跑断言；套件字节门逐跑校验）。
- 两探针复跑（转录依据可复跑不改）：`python -I evidence/parsers/probe_e0333d_hud_ev3_static.py --check`＝CHECK OK、`...emu.py --check`＝CHECK OK。
- 两摘要 LF 归一 sha256 身份钉：emu `990e88da…b2530`、static `cb76e98f…cfe`（新套件 `battle_hud_e0333c::evidence_identity` 逐跑校验）。
- 证据档无更新增补（e0333.md 末节＝增补五指针、e0255.md 末节＝增补（HUD-EV3））。

## 三、证据 ID 与依赖

| 证据 | 用途 | 本窗关系 |
| --- | --- | --- |
| E-0255 增补（HUD-EV3，R117） | Q1 写站逐句＋CSimpleRender 实体定谳＋ResourceBar.fdf 语料 | 逐句消费＝(a)(b) |
| E-0333 增补（HUD-EV3，R117） | Q2 建帧契约／Q3 tooltip 帧本体／Q4 多边形／未决①–⑧ | 逐条消费＝(b)(c)(d)；未决维持 |
| E-0333 增补（HUD-EV2，R107）＋消费注记一二（R106/R111） | tooltip::build 构建体（C1）／HoverEnv H9 面 | 上游——行集经 replay_build 进帧 |
| E-0255 §3＋E-0333 ④（HUD-W，R106） | stations/chain/hover 既有面 | 补钉不翻案 |
| E-0130＋E-0209⑤ | MPQ 覆盖序／ResourceBarFrame 顶层 SIMPLEFRAME | 语料直读通道 |

## 四、实现范围（逐件落点）

- **(a) `game_hud/simple_render.rs`（新）**：`SimpleRender` 实体（缓冲/容量/TextLength/引用槽/+0xa4/+0xa8/比例/色字节 {A,R,G,B}/+0xac=0xff000000/+0xc0=0x212/+0x80=1.0f；ctor 面＝`FUN_6f0bfb10(parent,2,1)` 清槽集）＋`write_text(&mut self, src: Option<&[u8]>) -> WriteTextRecord` 五步逐句（①旧缓冲首字节原地清 0；②+0xa4/+0xa8 无条件清零；③NULL/空串⇒尾段；④TextLength≠0⇒SStrCopy(max=TextLength) NUL 截断界拷／len>容量⇒free+intern+容量=len／len≤容量⇒SStrCopy(max=容量+1)；⑤+0xa0 非空⇒释放恰一次＋`FUN_6f0bd630(this,0)` 每例恰一次）＋`set_font`（+0x90＝比例、+0xa0 置换——旧值释放语义未逐句取证不记释放）＋`set_colour`（{A,R,G,B} 拆写＋尾调 vt+0x24 计数）。**不接任何调用方**。
- **(b) `game_hud/resources/build_contract.rs`（新）**：契约表（ctor 清零槽/处理器 0x10B@0xdf→`FUN_6f383d10`→`[bar+0x160]`；四帧名串 VA 与名、四盖槽/0x130B/`FUN_6f383d30`/几何 0.01875×0.071875/锚(slot2,rel=文本帧i,id2,0,0,1)/绑定 `FUN_6f3b4720(5,6,handler)`；FPS/mem：`[bar+0x144]=0`、0xc4B→`FUN_6f0bfb10(bar,2,1)`→`[bar+0x148]`/`[bar+0x14c]`、MasterFont 0.01、高 0.015625、色 0xc0ffff40、锚 slot0 rel=bar id2 x/y 钉值；两站 `FUN_6f3b0bc0`/`FUN_6f3b18e0` 接收者落点＋概述级常数〔空串 0x6f950d90、tick 0x6fbe6e4c、`" FPS: %-4.1f"`、/100.0f、节流 0x2710/0xfa〕）；`BuildOp` 建帧序 op 面＋`build_ops()`（ctor/建帧体指令序；对象值＝显式输入）；语料钉（FDF_FRAME_WIDTH/HEIGHT、四锚槽↔值映射〔语料档 sha `88a62703a9a8a023` 声明序钉定——static §7 只钉子串〕、UpkeepText JUSTIFYCENTER+Width 0.07578125 语料档承载）。
- **(c) `game_hud/resources/tooltip_frame.rs`（新）**：`TipFrame` 实体（三渲染/四成本渲染/四图标/旗族 0x154=4·0x164=0/+0x174/+0x178/+0x17c〔基 1→派生清 0〕/+0x184/+0x124/+0xcc/+0x84=8/+0x90/+0x94）＋`construct(parent, flag_param)`（ctor op 序：alloc 0x188B→基/派生 ctor→背景 0x34B→渲染1/2→成本·图标循环〔i=0 锚 rel=渲染1 y=−0.004023…；i>0 锚 slot3 rel=上一成本渲染 id5 x=0.00625〕→渲染3 初值 " "＋宽 0.21 三连→flag≠0⇒子对象 0x160B＋锚＋vt+0x64 隐）＋`lazy_get`（命中路 None＝零 ctor；缺席路 ctor＋存 `[CGameUI+0x1cc]`＋锚 slot8↔+0x428 id8 y=0.1625）＋`cover_set`（vt+0x74 两臂——V5）＋`prep`（vt+0x78 清 +0x184）＋`row_set`（包装：行1 NULL⇒全链零记录；prep 恰一次；行3 非空⇒写渲染3＋旗；尾调核 **(行1,行2,成本1,成本2,0,0,尾参)**——自身成本3 参不转发）＋`row_core`（核：行1 NULL⇒全跳；第6参 prep 旗；渲染1=行1；行2 非空⇒渲染2+旗0x174〔空⇒SkipLine2 旗不动——V4〕；成本 k=1..3 非零⇒"%d" 写 costs[k−1]+旗 0x164+4k；尾调 vt+0x6c）＋`final_layout`（子对象尾参显/隐；显示环游标驻留动态配对＋图标皮肤序名表 ToolTip{Mana,Gold,Lumber,Supply}Icon；隐环自 shown 起图标先渲染后；渲染2/渲染3 重锚〔渲染2 shown≠0⇒图标0 否则渲染1；渲染3 +0x174≠0⇒渲染2 否则 shown≠0⇒图标0 否则渲染1——slot/x/y/inv 未钉按 ctor 形状承载并注记〕；宽=max(测宽,0.20999999344348907)+0.01；高=H1+(shown≠0?0.013375…:0)+子高+(行2?H2+0.005:0)+(行3?H3+0.005:0)+0.01 f32 逐步；+0x178=1）＋`show_gate`/`hide_gate`＋`handle` 四门（观察者→偏好→惰取空→码5 路由/否则离开 [tip+0x90]=0+vt+0x64+条两槽清零）＋`replay_build`（`tooltip::build` 产出行集经 `TooltipOp::LineSet` 走 `row_set` 进帧——**接构建体不接屏上**；TipShow/HoverArm/VtEnter 同落；VtTail 记录不执行）。`RenderCell`＝SimpleRender＋height/width_measure（vt+0x1c getter 与 `FUN_6f0c0580` 显式输入——执行台为替身桩）＋width 写面。
- **(d) `game_hud/minimap/viewport_poly.rs`（新）**：门 `|[cam+0x3c]−1.0|<2^-23`；近路种子 A..G 表（§4 七表钉）＋七次变换→v0..v5＋v6=v5 复写（0x6f0d27f0 双存）＋种子 G→v7；远路 t1=−b/(a+1.0)/t2=−b/(a−1.0)（xorps 符号翻转＝`super::neg` 位面）＋八种子→v0..v7；`viewport_ground_polygon(cam, xfm)`——xfm＝显式闭包（`FUN_6f1abb40` 黑盒）。`minimap.rs`＝mount 行＋头注一句指针（viewport_corners 四角面＝下游换算面，语义独立不互写）。
- **(a)–(c) 接线小改**：`chain.rs`＝`BindOp::FpsText{receiver_off}/MemText{receiver_off}`（0x148/0x14c 落点字段＋两常量；tick 推带落点）＋既有测试 matches! 模式锚同步（`battle_hud_e0333.rs` FPS/mem 断言，逐处注明依据＝Q2 接收者落点）；`hover.rs`＝`handle` 补第三门「惰取空 ⇒ 静」（`tooltip_frame`==0 承载；旧向量 tooltip_frame 恒非零不破）＋头注四门对拍句；`data.rs`＝`RESOURCE_BAR_PENDING` 第②条改判（写站体已证并落码——格式串不解释原样存储、文案仍归调用方域）。`game_hud.rs`＝mount simple_render；`resources.rs`＝mount 两新模块＋显式不猜清单补两句（HUD-W3 已消费面）。
- **(e) 屏上发射边界**：零代码（bin/、render/、hudframes/、glue/、fdf/、font/、game_input/、first_frame.rs 全未碰）——入口清单落 e0333.md/e0255.md 消费注记三。

## 五、测试面

新套件 `tests/battle_hud_e0333c.rs`（16 测；预期值全自两摘要机械解析，先红后绿）：

1. `evidence_identity`——两摘要 LF sha256 身份钉＋尾行断言合计（57/197）。
2. `q1_write_text_vectors`——emu §1 V1–V5 逐行（缓冲字节窗/容量/清零槽/重排队恰一/释放恰一/strcopy 实参 max 与 copied/intern 容量）。
3. `q1_ctor_face_static_pins`——ctor 三钉行 sha16＋清零槽集＋常置值＋字体/色写方（静态钉级）。
4. `q2_build_contract_static_pins`——帧名/锚/盖几何/FPS·mem 参数/语料片段逐值（§3/§4/§7 机械解析）。
5. `q2_fps_mem_station_receivers`——两站钉行＋落点表＋tick BindOp 落点字段。
6. `q2_build_ops_sequence`——建帧序 op 抽样（槽位/常量/序）。
7. `q3_rowset_resource_shape_v1`／8. `q3_rowset_cost_shape_v2`／9. `q3_rowset_gates_v3_v4`／10. `q3_coverset_v5`／11. `q3_handler_gates_v6`——emu §2 V1–V6 逐条（文本/旗/显隐序/重锚元组/宽高位型/四门/路由）。
12. `q3_lazy_get_ctor_static_pins`——惰取两路＋ctor 面（颜色/初值/宽三连/旗族/子对象/名表）＋钉行。
13. `q3_replay_build_into_frame`——tooltip::build（金盖支）→replay_build→帧态（衔接面）。
14. `q4_viewport_poly_transcribed`——门/t1·t2 位型/种子表/恒等变换装配序/自造变换调用序（**转录级、未对拍**标注）。
15. `game_dll_byte_gates`——串钉/内存浮点/种子/符号掩码/虚表五槽＋COL＋基覆写＋槽9/E8 普查（§6 机械解析逐行）/帧名串 dword 引用恰 1。
16. `corpus_resource_bar_fdf`——War3Patch.mpq 直读 sha16 88a62703a9a8a023＋1584B＋锚↔帧映射＋模板/两字号语料承载面。

既有套件改动＝一处：`battle_hud_e0333.rs` FPS/mem matches! 模式补落点字段（依据注明）。其余既有套件零改动。

## 六、未决与登记（证据洞；不投 job、不猜值）

- **已取证未消费清单**：Q7 肖像双条刷新门与色渐变／Q8 忙位写站与变体查询（零钉——归 HUD-EV4）；FPS 与内存两站正文逐句（56/78 条未转录——概述级落点已落）；FDF `String` 语句解析（fdf/** 菜单线文件面——语料值以 sha 档直读承载，解析器未建）；Q4 变换核 `FUN_6f1abb40` 逐式与 ctx 构建（`FUN_6f0d0a80`/`6f1ab770`/`6f1ad1e0`/`6f1ad3f0`——增补未决③）。
- 增补未决①–⑧维持（本窗未触）：①u,v 产生方；②Draw 调用序执行台；③变换 ctx 构建；④`FUN_6f46f440` 逐式；⑤`[肖像+0x260]` 清零写方；⑥`[bar+0x144]` armed 写方；⑦E-0209 沿留③④与 HUD-EV2 未决⑦⑧⑨；⑧tooltip 成本实参调用方语义。E-0313 FXENV-EV2 未决七条同维持。
- 模型内注记（不猜面）：渲染高度/测宽＝显式输入（vt+0x1c 与 `FUN_6f0c0580` 替身桩）；渲染3 重锚 slot/x/y/inv 未钉按 ctor 形状承载；行3 空串门与行2 同形（V4 只向量行2 面）；观察者门与偏好门先后未单证（按档文叙序落「观察者先」）；子对象高 getter 未钉（向量缺席＝0）；`set_font` 旧引用释放语义未逐句取证（只落置换面）；门 NaN 无序支未钉（Rust `<` 承载并注记）。
- 建帧序 op 面的引擎 alloc/按名解析返回值＝显式输入（不建模分配器）。

## 七、验证结果（定向口径；全量未跑——2026-12-05 用户令「多窗口开发不要全量跑」）

见文末收班节（已回填实际值）。

## 九、收班

- **提交号与文件面**：本刀一笔落库（提交号见 git log；files changed=18 回读核对＝4 新源码模块〔simple_render/build_contract/tooltip_frame/viewport_poly〕＋6 触及源码〔minimap.rs/resources.rs/chain.rs/hover.rs/data.rs/game_hud.rs〕＋2 测试〔battle_hud_e0333.rs 锚同步＋battle_hud_e0333c.rs 新套件〕＋任务记录＋五共享文档 blob〔e0333.md/e0255.md/EVIDENCE.md/TRACKS.md/对局台账——PATH=BLOBFILE，基＝收班时 HEAD〕，零卷入他窗在途件〔game_input/**、glue/**、loadsrc/**、script_runtime/**、.gitignore、menu-parity-ledger 等全数未触碰〕）。
- **号位**：对局台账本刀节＝R123（追加前重读 HEAD 末节＝R122〔BOOLEXPR-4〕核定；派工时核定 R120，班中 R121〔FXENV-EV3〕/R122 相继先落，按先落保号顺延）；班中 HEAD 多度前移（FXENV-W 三笔/FXENV-EV3/S9ROWS-EV/SPLAT-W 两笔/BOOLEXPR-4）均零本窗文件面交集。
- **验证终数**（隔离树基 `838eb447`＝收班时 HEAD＋本窗 12 文件、独立 CARGO_TARGET_DIR、testdata Junction）：新套件 `battle_hud_e0333c` **16/16**（预期值全自两摘要机械解析；先红后绿＝测试侧六轮自纠〔闭包生命周期→FnMut 调用点→裸花括号格式串→MIN_WIDTH 常数笔误→锚位型对合＋python %r 反转义→e8_pins 前缀解析〕——产品码零改动，逐轮详见第五跑失败清单与修复）；同域回归 19 个二进制 **168/0**＝battle_hud_e0333 28＋battle_hud_e0333b 12＋battle_hud_e0333b_pins 0＋battle_hud_e0333c 16＋evidence_index_format 5＋frameui_e0216 6＋frameui_slotquad_e0222 2＋frameui_texture_e0223 9＋game_hud_e0209 8＋game_hud_render_e0209 2＋game_hud_session_e0255 6＋game_hud_world_e0209 3＋hud_backdrop_e0255 5＋hud_slot3_events_e0209 5＋slot3_events_e0209 13＋hudframes_cgameui_e0193 3＋hudframes_e0209 13＋hudframes_slot3_runtime_e0209 15＋render_world_hud_combined 4；lib `cargo test -p war3 --lib game_hud::` **19/19**；`cargo check -p war3 --all-targets` **EXIT=0**；rustfmt --edition 2021 单文件 12 件 --check 全过；**evidence_index_format 隔离树（838eb447＋五 blob 置入）5/5 EXIT=0**（首版即绿——开发列两 token 四段自核 ≤45 字、括号外 ； 切）。**全量未跑（多窗口令 2026-12-05）**。
- **取数基守卫与换基重验**：开工派工基＝513dba97；班中 crates/ 变（SPLAT-W render 面、BOOLEXPR-4 tick_exec 面）→隔离树两度换基（85d1eea7 树先行新套件 15/16〔余一红＝测试 e8_pins 前缀解析非模型〕→838eb447 终基全绿双跑一致）；主目录在途半成品期共享树 check 曾现他窗 E0432 瞬态（BOOLEXPR-4 收班记录同款——本窗零因果，权威数只认隔离树）。
- **共享文档纪律**：五文档全自收班时 HEAD blob 重建仅本窗增量（assemble.py/锚断言恰一次；TRACKS 三处首版脚本路径分隔符 OSError——前四档已落盘、TRACKS 单独补写成功；五文档落盘后 grep 复核＋evidence_index_format 隔离复核 5/5）；盘面他窗在途件只读不碰不卷入。
- **沿留移交**：Q7/Q8 补钉（零钉——HUD-EV4）；FPS/mem 两站正文逐句（56/78 条未转录）；FDF `String` 语句解析（fdf/**）；变换核 FUN_6f1abb40 逐式与 ctx 构建（增补未决③）；增补未决①②④⑤⑥⑦⑧维持；屏上发射窗入口清单＝e0333.md 消费注记三 (e)。
- **核账补项（编排窗核账转来）**：E-0333 行「开发」列补回「battle R111」段——d3dae25d 改写该列时把 H1–H21＋C1–C6 的落码轮次指针吃掉（838eb447 版原文该列含「；battle R111」〔列内括号〕）；按核账应文补为括号外独立段（自成一段 11 字不触上限），该行其余列与 E-0255 行一字不动；EVIDENCE.md 走 HEAD blob＋仅此一行增量（盘面 M-MISC-W1 在途三行 E-0238/E-0244/E-0271 不卷入）。落点＝35370aa4 后的核账补丁提交。
- **收尾清理**：隔离树 testdata Junction 先摘（主 testdata Game.dll 在位复核）→树与独立 target rm（可再生成——git archive 基＋叠件配方与本消息在案）；`.local/hud-w3/` 留小档九件作账目复现（assemble.py/sections 三节/anchor-check/blobs 快照/commit-msg/ResourceBar.fdf 语料抽取件〔sha16 88a62703a9a8a023 对拍源〕——下窗可复跑）。


## 八、账目

- `docs/evidence/e0333.md` 文末追加「消费注记三（HUD-W3）」；`docs/evidence/e0255.md` 文末追加「消费注记三（HUD-W3）」（两档各按既有消费注记顺延）。
- 对局台账 `.zcode/plans/battle-parity-ledger.md` 追加一节（号位按收班时 HEAD 末节顺延；先落保号、后到让号）。
- `docs/TRACKS.md` 三处：TR-BATTLE 总览行挂号句／台账末节索引对局行／TR-BATTLE 前沿行句首⓪（头插新轮句不吃上一条目轮号标签）。
- `docs/EVIDENCE.md` E-0333 与 E-0255 两行开发列（增补〔HUD-EV3〕Q1–Q4 消费 token；索引行字数纪律）。
- 任务记录本档（收班节回填）。
