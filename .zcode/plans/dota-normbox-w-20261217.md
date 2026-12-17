# DOTA-NORMBOX-W 任务记录（battle 台账 R468；2026-12-17）

## 目标

tr-battle 可写刀行第③件「小地图点击 NormBox/m72c 真供给」（未消费·写码窗优先）＝E-0333 增补
MINIMAP-NORMBOX-EV2 §A4 对接契约消费落码：把 R345/R351 时代点击链
（`game_hud/minimap/click_route.rs`）的 NormBox 与 m72c 两处**调用方显式输入**换成已闭合证据的
真供给面。范围到「点击链真供给接线＋定向套件绿」为止；只消费已闭合证据，不投 REA job，不取新证。

## 对账与取号

- 调度基点 HEAD=26d838d3；开工 fetch 后 HEAD=origin/main=d93f5625（RENDER-SKIRT-EV 任务记录收班笔，
  render 域与本刀零交集）。
- 台账真身（HEAD blob）末节现读 **R467**（DOTA-CMDBAR-W）；初取 R468。
- **班中撞号让号**：姊妹窗 DOTA-CINEGATE-W（可写刀第二件 HUD 显隐四态发射门·cine_gate 面）先落库
  f22b354e＝R468 且已推（origin/main 同步）；按「先落库保号、后到让号」**改取 R469**。其沿留移交
  点名本窗「DOTA-NORMBOX-W 新窗在办」对合。cine_gate 面（game_hud.rs 双插/e0328）与本刀
  minimap 域零码面交集，零冲突。
- 盘面 M 面判读＝**BLOBFILE 陈旧基伪影**（非在途内容）：battle 台账/menu 台账/e0213/e0224/
  e0294/e0331/tr-battle/tr-glue/tr-audio/audio 台账均工作树缺已落库行的纯删除态（工作树落后于
  HEAD）。纪律：零触碰、不 restore；本窗共享档增量一律从落位前一刻 HEAD blob（现 HEAD=f22b354e）
  构造（BLOBFILE，显式 --base）。未跟踪探针 probe_e0294_hostmap_r464.py（menu 域）与
  probe_render_geos_ev.py＋render-geos-ev.txt（render 域）＝他窗件零触碰。
- 基准哈希核符：Game.dll sha256 e04d1716…0c3a（本刀零取证，不跑探针；哈希沿任务书登记值引用）。

## 证据 ID 与依赖

| 证据 | 内容 | 用途 |
|---|---|---|
| E-0333 增补 MINIMAP-NORMBOX-EV2 §A1 | NormBox＝CFrame 内嵌布局锚点系（矩形帧序 [y0,x0,y1,x1]＝E-0140②；勘正②：`[+0x12c..+0x138]`＝slot11 渲染走查矩形缓存；分轴定标 scale_x=W/0.8、scale_y=H/0.6＝FUN_6f0bc910，E-0297/E-0313 对合） | 解算箱语义与定标单源 |
| E-0333 增补 §A2 | CMinimap 两锚 ctor 期一次性声明（own=6 BOTTOMLEFT←容器[+0x41c] to=6 偏移 (0x3c19999a=0.009375f, 0x3be147ae=0.006875f) inv=1；own=2 TOPRIGHT 偏移 (0x3e1851ec=0.14875f, 0x3e147ae1=0.145f) inv=1；容器 fill CGameUI＝FUN_6f0bd750(容器布局, CGameUI布局, 1)）；静态参考矩形 800×600＝(9.375,148.75,6.875,145.0) px（**推演值标注**；运行期真值＝求解瀑布布局期产出） | 锚常量位型钉＋解算式＋推演基准 |
| E-0333 增补 §A3 | os_pkt(+0x14/+0x18)→×(0.8f,0.6f)（FUN_6f78a2d0 49B 全体；.rdata [0x6f97b49c]=0.8f/[0x6f97b498]=0.6f，e0313 L1041 静态字面量）→CMouseEvent +0x24/+0x28＝UI 事件坐标；走查翻转位条件平移（钳 0，平移非归一化） | OS 域臂与走查域语境 |
| E-0333 增补 §A4 | 对接契约：norm_box 与 (x_px,y_px) 须同域＝UI 事件坐标域（E-0313 L1044）；OS 像素先过 ×(0.8,0.6) 域；产品先 [0,1] 归一 ⇒ 供给方 m72c 须与 norm_box 域自洽＝**单位域矩阵＝局部域矩阵×diag(rect_w, rect_h) 组合**（或调用方域对齐 remap）；m72c 重建触发链产品承载＝R351 原有沿留维持；祖先翻转位链未逐＝沿留②（无翻译时＝屏幕 UI 域） | 本刀全部接线契约 |
| E-0313 L1041/L1042 | FUN_6f78a2d0 全体（零指针双门＋×0.8/×0.6）、常数钉 | OS 域臂引用面 |
| E-0297/E-0313 | 分轴定标 scale_x=W/0.8、scale_y=H/0.6；产品 UiScale::from_host 既有转录（`fdf/layout.rs:70` UI_SPACE_W/H=0.8/0.6） | 定标单源复用 |
| E-0333 Q2②（R345/R351 已落） | `click_world`/`minimap_pan_target`（M(+0x72c) 直算式；无取整无钳制） | 数学面单源复用不动 |
| E-0333 Q2④（R348 已落） | `dispatch::host_gate` 宽/高门 ==0 ⇒ 拒 outcome | 退化箱 None 口径对合 |

产品既有单源（复用不复制）：`fdf::layout::UiScale`（分轴定标）、
`game_input::mouse_event::scale_os_to_ui`（×0.8/×0.6，E-0313 C-EV5-3 既有对拍）、
`minimap::base_matrix::composite`（K6 乘序 M(+0x72c) 槽面——m_local 由调用方供给，重建触发链承载
＝R351 沿留维持）、`minimap::dispatch::norm_u/norm_v/NormBox`、`minimap::click_route`。

## 证据契约（写码前钉）

1. **NormBox 解算**（§A1/A2）：`norm_box_from_scale(scale)`＝锚偏移×分轴定标——
   `x0=BL.x·scale.x`、`x1=TR.x·scale.x`、`y0=BL.y·scale.y`、`y1=TR.y·scale.y`（UiScale＝既有单源，
   `from_size(800,600)`⇒(1000,1000)）。**验收预期**：800×600 ⇒ 四值位型落 (9.375,148.75,6.875,145.0)
   ±1e-3 px（§A2 推演基准）；锚常量位型逐字等于在档 hex（0x3c19999a/0x3be147ae/0x3e1851ec/0x3e147ae1）。
2. **单位域矩阵**（§A4）：`unit_domain_matrix(m_local, rect_w, rect_h)`＝列主序 0/1 两列乘
   rect_w/rect_h、常数列 [6..8] 不动。**验收预期**：与 `mat_mul(m_local, diag(w,h,1))` 逐位相等
   （代数恒等自证）；恒等局部阵＋rect(200,100) ⇒ [200,0,0, 0,100,0, 10,20,0] 位钉。
3. **供给面**：`supply(host_w, host_h, m_local)`＝解算箱＋单位域矩阵同源自洽（rect 取自同一箱）；
   退化箱（宽或高 ==0.0）⇒ None＝宿主门链宽门 outcome（§Q2④/dispatch::host_gate）。
4. **端到端**：`pan_target_supplied(x_px, y_px, s)`＝数学面单源复用 `minimap_pan_target`；
   `pan_target_supplied_os`＝先 `scale_os_to_ui` 再同路。
   **验收预期**：箱中心 (u,v)=(0.5,0.5) 位型可代数直算（恒等局部阵＋800×600 供给 ⇒
   wx=0.5·139.375+10、wy=0.5·138.125+20）；供给路径与引擎局部域直入路径在精确二进制夹具下
   **位型相等**、一般夹具下 ≤1e-4 相对差（单位域组合系乘序重排＝A4 产品级代数等价，非位型恒等）。
5. **域口径**：x_px 同域＝UI 事件坐标域（§A4）；OS 臂换算在先；祖先翻转位链翻译域＝沿留②不裁
   （无翻译时＝屏幕 UI 域口径入档）。

## 未决项（沿留，本刀不裁）

- os_pkt 上游定义（何量被 ×0.8）＝INPUT-FHDRV-EV2 §H.3 在册沿留（§A3 本窗沿留①同面）。
- CMinimap 祖先链翻转位（+0xc bit3）状态与走查翻译域＝§A 沿留②。
- 运行期求解瀑布真值（宿主矩形供给沿留＝R351 显式输入设计沿守）＝布局域窗；本面为闭合证据的
  确定形等价解（推演值标注沿守），不冒充运行期观察。
- M(+0x72c) 重建触发链产品承载＝R351 原有沿留维持（m_local 仍由调用方经 composite 槽面供给）。

## 实现范围

- 新件 `crates/war3/src/game_hud/minimap/normbox_supply.rs`：锚常量位型钉（§A2）＋
  `MinimapAnchors::from_bits`＋`norm_box_from_scale`＋`unit_domain_matrix`＋`MinimapClickSupply`/
  `rect_size`/`supply`＋`pan_target_supplied`/`pan_target_supplied_os`。
- `crates/war3/src/game_hud/minimap.rs` ＋1 mod 行（CRLF 保形）。
- 新套件 `crates/war3/tests/hud_minimap_normbox_supply_r469.rs`。
- 零行为改写既有面：click_route/dispatch/base_matrix/minimap.rs 既有函数不动。

## 验证

- `cargo check -p war3` EXIT=0（零错误零警告增量）。
- 定向套件（`cargo test --workspace --test <套件>`）：
  - 新套件 `hud_minimap_normbox_supply_r469` **8 passed / 0 failed / 0 ignored**（T01 锚位型/声明面
    16 断＋T02 800×600 推演基准与宽屏代数＋T03 列缩放位钉与 mat_mul×diag 恒等＋T04 供给自洽＋
    T05 中心代数位型与显式路径同值＋T06 精确夹具位型相等/一般夹具 ≤1e-4＋T07 OS 臂组合位型＋
    T08 退化守卫与 from_size 钳回归）；
  - 同域回归 `hud_minimap_click_r351` 3/0、`battle_hud_e0333` 30/0、`battle_hud_e0333g` 21/0、
    `battle_hud_e0333m` 16/0、`battle_hud_e0333n` 9/0、`input_mouse_click_e0174_e0244` 2/0——
    全部 EXIT=0。
- rustfmt --edition 2021 --check 触及三件（normbox_supply.rs／minimap.rs／测试新件）CLEAN
  （测试件首检超长 assert 行一轮格式化后复检 CLEAN；套件复跑 8/0）。
- **全量未跑（多窗口令）**。
- 钉值零改动＝机器读数为准：锚位型/站钉/参考矩形全部来自 §A2 在档 hex 与推演参考，测试首跑全绿
  未发现需要修正的钉值。

## 收班（提交后回填）

- 提交链＝首次 commit CAS-FAIL（HEAD 已前移 2eb97cd0＝MENU-MEASURE-EV 续棒七 menu 域·与本刀零交集）→重 fetch＋三 blob 在新基重构造（2eb97cd0 与 f22b354e 间三档 diff 空＝增量字节不变）→二次重试前 HEAD 再前移（57d14113＝RENDER-GEOS-EV render 域）→三档再核 diff 空＋台账末节仍 R468（R469 仍空闲）→三 blob 再构造→提交成功 ccc5970b（7 件 +602 行）＝CAS-FAIL→新基重试配方二度复用。
- 提交核验＝show --stat ccc5970b：7 件全本窗（产品三件＋e0333 +6 行＋台账 +8 行＋tr-battle +1 行＋任务记录新件 +97 行）＝三共享档提交 blob 与构造文件 cmp 逐字节 MATCH＝台账 R466/R467/R468 三节完好（section 计数 3）＝零他窗行回退。
- 提交消息注记勘误＝消息内「自落位前一刻 HEAD blob f22b354e」系初写时基点；实际最终 blob 于 57d14113 基重构造（两次构造字节全等·三档在 f22b354e..57d14113 零变化已核），内容面如实、基点哈希引写陈旧——不作 amend（多窗期风险大于收益），此处如实登记。
- push＝一次成功 57d14113..ccc5970b main -> main，HEAD=origin/main=ccc5970b 核符。
- python -c 内联脚本含反引号＝bash 命令替换污染本节首稿（已知坑复发）＝整节重写（脚本文件承载）。
- **自任接续评估＝收班**：tr-battle 可写刀行三件全部闭合（① R467 DOTA-CMDBAR-W／② R468 DOTA-CINEGATE-W／③ 本刀 R469）＝零未消费写码件；同域沿留余项均为「运行期他机／按需／域窗」类（os_pkt 上游 §H.3、翻转位链、求解瀑布真值、重建触发链）无可独立静态闭合件；深夜时段（本地 22:56＝会话卸载模式时段）＋单窗额度令＝收班简报不接续。
