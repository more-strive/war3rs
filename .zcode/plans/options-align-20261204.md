# OPTIONS-ALIGN-W 纯消费写码窗任务记录（2026-12-04，台账第 105 轮）

## 目标

用户回执：**「选项的子菜单，第一要默认点击游戏性才出现背景框，还有感觉有些操作和文字没有对齐」**。
两问：①屏 3（Options）「游戏性」tab 面板是否应在入场即显示；②控件与文字错位修复。
纯消费窗：**零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读**（像素面只走确定性读数）。

## 开工核

- 基点：写码期 HEAD `3923ba70`（=origin/main，AIG12-W 提交后）；`Game.dll` sha256 `e04d1716…0c3a` 核吻合。
- 哨兵：`python -I scripts/window_stage.py sentinel --fix` 提交前跑。
- 复现与读数工场：`.local/options-fix-20261204/`（离屏驱动 `drive_opts.py`、读数 `readout/align/darkink/rowprof*.py`、
  在库 raw 转录 `raw/`、`raw2/`、`FUN_6f0da870.txt`、发布包帧样本 `px/pub1.*`、全部验证日志）。

## 问题①（背景框）——证据链结论：产品与原版一致，无需改码

- 槽 55 `FUN_6f2902c0`（E-0167③）入场把三面板（Gameplay/Video/Sound Backdrop）与 OKButton **全隐**；
  E-0315① 三子面板＝纯显隐分组容器（零 SetPoint/零尺寸）；入场只显示 `OptionsControlLayer`。
- 离场路径对 `tab==3` 有专支（E-0167③）＝「无 tab 激活」是原版合法态；TL 模型 geoset 26–31
  仅「Options Stand Alternate」（点 tab 后）可见（E-0330 前的 TL 取证在档）。
- 发布包离屏帧差分同形：入场帧只有框线与箭头，点「游戏性」后背景框+控件组出现。
- **处置**：不改默认（任何「入场自动展开」都是用户覆写，不是还原）；交用户在原版核对——
  原版行为即「点 tab 才出面板」。若用户要入场即显示，属产品覆写需求另立。

## 问题②（错位）——两条根因，证据全在库，零新取证

### 根因① 纵向：全屏文字偏低 2–3px

- 原版：字形 quad 跨**整行格** `[格顶, 格底]`（`FUN_6f0da870` 顶点 y＝y_pen 与 y_pen+行高，
  e0111rj/e217a raw）；基线＝**行格顶＋`+0x1b4`×(行高/像素高)**（`FUN_6f0d9360` 以 `+0x1b4` 为
  ascender 调 `FUN_6f0e2b10`→`FUN_6f0e2a50`，不变量 `A−B=asc−bitmap_top`，e150b raw；
  `+0x1b4=round_half_away(asc/(|desc|+asc)×像素高)`，e0236a 汇编窗）。
- 产品旧形：把 E-0224 事实①「首行基线 y=−行高」的 y（实为**行格底沿**）直接当 FT 基线 ⇒
  偏低＝像素高−asc（dfst-m3u@13：2px；FRIZQT__@13：3px）。
- **连带勘误**：`+0x40×fVar22` 加在四顶点 **y**（原档「加到四角 x＝右承载修正」为轴误读）＝
  `FUN_6f0e2a50` B 支补偿量（超格平移）；E-0150 事实④「天际线/shelf 放置形」误读（体为纯算术）；
  E-0236 事实⑤占比勘正（非 em 比）。

### 根因② 横向：两条求值路径不同源

- 出字镜像测值含 +0.75px 余量（2026-12-03 第 101 轮引入），经 `TOPLEFT←BOTTOMLEFT` 锚链逐跳
  下推：复选框标签行格心 +2.25px、聊天支持 +3.375px；
- 控件布局求值器（`LayoutSolver` 自适应文本支）走英文键名估测（`text_measurer` 恒 None）：
  zh-CN 下滑条 `LEFT←「慢」RIGHT` 右偏 15.6px（估 28.6px 对真测 13px），「快」标签压进滑条右端。
- 原版语义（E-0315①）：`CTextFrame::sub[6/7]`＝真实字形度量（不折行单行宽；行数×行高）。

## 实现范围

| 面 | 文件 | 内容 |
| --- | --- | --- |
| 度量勘误 | `src/font/metrics.rs` | `ascender_ratio`（asc/(|desc|+asc)）；`ascender_px_e0236`；`glyph_cell_place_e0150`（三支＋不变量）；`FaceAspect` 增 `descender_units`；`cgxfont_metrics_e0236.ascender_px` 改新占比（em_ratio 仅供 +0x1c4） |
| 行格内基线 | `src/render/frameui/text.rs` | `GlyphProvider::cell_baseline`（缺省＝行高＝旧形，占位 provider 不破；真 face 覆写）；`emit_markup_rows_e0224` 笔位＝格顶+cell_baseline |
| 槽行数钳 | `src/render/atlas.rs` | `slot_of`：`rows_shown=min(rows,格高)`，UV v1/槽高按钳后值；不变量 debug_assert |
| 真测去余量 | `src/render/atlas.rs` | `text_extent_of`（无余量：宽=不折行行宽、高=行数×行高）；`TEXT_WRAP_SLACK_PX=0.75` 只进折行预算；`owned_text_extent_measurer`（'static 真测回调） |
| Options 接线 | `src/menuflow/options_widgets.rs` ＋ `assemble.rs` | `OptionsWidgetsState.text_measurer: Option<TextMeasurerHandle>`；assemble 以菜单字体 provider 接线（fontraster 门内） |
| 导出 | `src/render/mod.rs` | 新符号 re-export |
| 测试 | `tests/font_cellplace_e0150.rs`（新 7 测）＋既有锚更新 | 见验证 |

## 验证结果（实际输出，日志在 `.local/options-fix-20261204/`）

- **编译**：`cargo check -p war3 --features fontraster --all-targets` 与默认特性同门在主树先期全绿
  （后期主树被他窗在途件 `stream_vm.rs` E0408 挡住——非本刀文件；改在**隔离树** HEAD+本刀 11 文件
  复门，结果见 `ht-check-*.log`/`ht-run-*.log`）。
- **新套件** `font_cellplace_e0150` 7/7（逐支表+不变量循环、占位旧形、真档基线/钳/锚、真测、双路同源）。
- **既有锚更新**（按勘误，非放松）：`font_chain_e0236::cgxfont_metrics_chain`（占比判别锚
  965/−250@13→10）；`font_atlas_e0224::menu_button_text_anchor_corpus`（Middle 首基线
  `T+(H−L)/2+asc`、Top `T+asc`；FRIZQT__@10→8、@9→7）；`font_cjk_atlas_e0275::cjk_slot_pixels…`
  （槽高/像素取 `min(rows,格高)`）。
- **同域 53 目标 × 两配置**（`run_domain.sh`，fontraster/default）：**仅 2 红，均 HEAD 存量**
  ——隔离 HEAD 树（`3923ba70` 纯净树独立 target）同值复现：
  ① `menu_panel_alpha_fix_e0307` part#13 4331≠4446：第 103 轮已定因（首坏 `45c1a4df`，
  4331=本机 WARP 证据驱动正确值），待用户裁决重钉，本刀不越权；
  ② `font_pixels_e0235::menu_tree_text_scale_bands` 平均字高 8.9<9.0：阈值系英文语料时代
  判别带（1000 档 10.2），现语料 zh-CN＋该测试 provider 无 CJK 接管 ⇒ 汉字出 FRIZQT 缺字框
  （直方图 {8:128, 9:10, 10:40, 11:38}），与本刀零差（HEAD 同值）——归 font_pixels 归属窗。
- **变异红证**（`run_mutations.sh`，字节级还原后 sha256 OK）：M1 基线回退→2 红；M2 余量回归→2 红；
  M3 去钳→3 红；M4 占比回退→跨 3 套件红；还原后 font_cellplace 7/7＋font_chain 15/15 绿。
- **格式**：触及文件 rustfmt --check 全过；CRLF 文件（atlas.rs/text.rs/mod.rs）保持 CRLF；
  临时探针 5 件（tmp_menu_emit/tmp_font_metrics/tmp_options_emit/tmp_options_rects/tmp_tl_geoset）已删。
- **修后出字读数**（`tmp_options_emit_probe` 删除前终跑，`probe-postfix.log`）：
  标签笔位基线=格顶+asc（如「取」主份 dst 顶 155.5＝基线 167.5−bt 12、行 14 钳 13）；
  复选框标签墨心 162.5–163.5 对控件心 163.0；「慢」墨心 134.0 对帧心 134.5；
  标题 15px 基线=98＝格顶 85+asc 13；按钮字（GameplayButtonText）墨心 ≈142.1–143.6 对按钮心 142.6。
- **修后接线布局读数**（套件断言，非目测）：滑条 `[58, 345]`（=「慢」右 48+10）；「快」左=355，
  不压滑条；标签行格心=复选框心（163.0 等）。**接线前**估测路径仍出 `[73.6, 360.6]`/370.6
  （其余屏 text_measurer=None 沿留，见未决）。

## 证据消费注记（落档，索引行只加 token）

- `docs/evidence/e0224.md` 勘误注记（2026-12-04）：事实① y=行格底沿、事实③ +0x40=y 轴 B 补偿
  （轴误读销账）；新未决 i（水平左沿=pen 对产品 pen+bearing_x；推进表达式 x87 乱序未逐指令）、
  j（H 装载点 +0xa4/+0xa8 OUTLINE 差 2）、k（出结构 [7]/[8]↔A/B 指令级）；g 沿留。
- `docs/evidence/e0150.md` 勘误注记：事实④ shelf→纯算术逐支表；事实③ 补 +0x1b4 占比与消费方；
  未决③收窄为「上传段与子矩形四值写方」。
- `docs/evidence/e0236.md` 勘误注记：事实⑤占比=asc/(|desc|+asc)（判别锚 FRIZQT@13→10）。
- `docs/evidence/e0315.md` 消费注记二：C1 双路径不同源缺陷与修法、沿留（其余屏未接线）。
- `docs/EVIDENCE.md` 四行增补列各加「勘/消费注记（12-04 详见档）」token。

## 未决项（登记，不猜）

| # | 未决 | 处置 |
| --- | --- | --- |
| ① | 问题①原版入场无面板——请用户在原版核对 | 相符即闭；要入场显示=用户覆写另立 |
| ② | e0307 part#13 重钉（第 103 轮 4331 判定） | 交用户裁决，本刀不动 |
| ③ | font_pixels 平均字高阈值 zh 语料陈旧 | 归该套件归属窗 |
| ④ | e0224 新未决 i/j/k、g 沿留 | 见档 |
| ⑤ | 非 FIXEDSIZE 且 L≠fontpx 时原版整格按 s=L/fontpx 缩放，产品仅基线乘 s | 登记在 e0224 勘误段；真档锚缺，另刀 |
| ⑥ | 其余自适应文本屏（LAN 子屏/地图列表等）`text_measurer=None` 估测 | 同族接线归后续刀 |
| ⑦ | Options 下拉框标题文字与编辑框文字产品未出字（发布包读数在案） | 另刀 |
| ⑧ | 装饰性 ±0.5 设备带角偏置（DAT_6fbbd388..398）未折入 | g 沿留 |

## 收尾

- 提交：`window_stage.py` 外科通道，仅本刀 18 文件（7 src/测改＋1 新套件＋Cargo.toml＋4 证据档
  ＋EVIDENCE 索引＋台账＋本记录）；不触他窗在途（world_entry.rs、game_client/*、stream_vm.rs、
  tmp_aidrive_softprobe.rs、parallel-development-prompts-*.md）。
- 出包：`war3rs.ps1 package-milestone` 双跑；发布包离屏复跑（`drive_opts.py`＋确定性读数）核对
  标签/复选框/滑条对齐后交用户目测。

## 收尾回填（2026-12-04）

- **落库与推送**：`c40976d97dfe`（基 `3923ba70`；18 文件＝7 src＋4 测改＋1 新套件＋Cargo.toml＋4 证据档＋
  EVIDENCE 索引＋台账 R105＋本记录；1228 插入／95 删除）。回读：`git show HEAD:` e0224 blob 纯 LF、
  台账 105 轮在档尾行完整；推送 `3923ba70..c40976d9`，`ls-remote`＝`c40976d97dfe…` 复核一致。
- **验证基线注记（如实）**：主树终态聚焦门被他窗在途件挡红（`script_runtime/stream_vm.rs` E0408 等，
  非本刀文件）——先期主树 `cargo check --features fontraster --all-targets` 与默认同门已各自全绿一次；
  终态聚焦验证改在**隔离树**（`git archive 3923ba70`＋本刀 11 码/测文件＋testdata Junction＋独立
  target）跑：`cargo check --all-targets` 两配置 rc=0，聚焦五套件 fontraster **42/42**（11+7+15+3+6）、
  default **24/24**（1+2+15+0+6）。同域 53 目标×两配置的 2 红均 HEAD 存量（隔离 HEAD 纯净树同值复现，
  A/B 定案见上）。变异红证 M1–M4 在主树改前完成（还原经 sha256 -c）。
- **出包（主树脏盘面处置）**：主树 `crates/` 含他窗在途半成品（stream_vm/jass/ai 族）——不能在主树跑
  `package-milestone`（会卷入他窗未提交码且 manifest 谎报 commit）。改在隔离树构建：内容与 `c40976d9`
  逐字对齐（`git archive c40976d9 crates` 对拍，仅 7 文件 EOL-ONLY 差，零内容差）；`cargo build
  --release -p war3 --features "render fontraster win32" --bin menu_preview` 两跑（第一跑 3m09s 重编、
  第二跑 0.23s 空转 0 Compiling）。发布走 `publish_pkg.py`（逐行复刻 package-milestone 事务：stage→
  哈希核→备份→move→回读校验；manifest 7 行 UTF-8 BOM 与在档格式逐字节同构）：
  - 第一跑：`REPRO baseline-reset previous-commit=36a9ad72… current-commit=c40976d9… (new source
    baseline)`＋`REPRO first-run sha256=97eb7dbcd02f4063d188991eb88676cda08c4e26ffc1e548ead35027506f3783`。
  - 第二跑：`REPRO previous=97eb7dbc… current=97eb7dbc… result=match`（同文件比对——release 链未开
    /Brepro，跨重链必换哈希的既有口径不变）。
  - `dist/menu-preview/`：exe sha256 `97eb7dbc…f3783`、manifest `source-commit=c40976d97dfe…`。
- **发布包离屏复跑读数**（`drive_opts.py` 配方，窗口创建即移 y=−30000，矩形采样 9,585 次零在屏，
  exit 0；`px/pub2.*`；确定性对齐读数 `align3.py`，无视觉判读）：

| 读数（墨心−布局心） | 修前 pub1 | 修后 pub2 |
| --- | --- | --- |
| GameplayOptionsTitle（cy 92.5） | +2.0 | **−0.5** |
| 复选框标签×7（cy 163.0 等） | +3.5 | **−1.0..0.0**（且＝复选框墨心 −1.0，同行对齐） |
| 分节标签 MouseScroll/KeyScroll | +3.0 | **−0.5** |
| 滑条慢/快标签（cy 134.5/207.5） | 慢 +3.5；**快窗外（压滑条）** | **慢/快均 −0.5**（快 x[353..370) 在位） |
| GamePort 标签（cy 421.5） | +4.0 | **−0.5** |
| tab 按钮字（GameplayButtonText 等） | 偏低 | **+0.4** |

- **待用户目测**：`dist/menu-preview/`（清单 `source-commit=c40976d97dfe…`、`sha256=97eb7dbc…f3783`）；
  问题①请同时在原版核对「入场无 tab 面板、点游戏性才出现」是否与原版一致。
- **清理**：删 `.local/head-tree-target/`（隔离 target，可重建）与 `.local/pkg-verify/`（archive 对拍件）；
  保留 `.local/options-fix-20261204/` 全部脚本/日志/`px/pub1|pub2.*` 帧样本与在库 raw 转录（headtree
  工作树本身可 `git archive` 重建，随 target 一并拆除）。未动 `testdata/`。
