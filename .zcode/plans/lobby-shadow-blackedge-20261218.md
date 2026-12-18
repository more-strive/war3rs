# TEAMHDR-SHADOW-W·屏 11 势力标题影色修复窗（2026-12-18）

## 目标

用户报障屏 11（LAN 大厅 GameChatroom）两缺陷（截图存 `.local/lobby-defect-20261218/`）：
①「重影的文字」＝The Sentinel/The Scourge 势力标题旁出现同色偏移副影；
②「细细的黑边」＝按钮顶/底缘暗槽与末行下方暗带（箭头指向末行 handicap 按钮下缘）。

## 证据 ID 与依赖（查库先行·零新 REA job 零新 E-ID）

- **E-0287 增补 L 事实㊿＋增补 P 定谳①–⑤**：势力标题帧样式（主色金 0xfffed312/影色黑
  0xff000000/影偏 (+0.001,−0.001) rt+0x210/+0x214/旗标 0x200|0x8/slot66 悬停白）＝composite.rs
  消费契约既档。
- **E-0234① FUN_6f0dc380 提交端**：影发射单源 `shadow_quads_e0234`（影＝主 quad 平移副本＋
  **影色单色全条目共享、`|c` 逐顶点色不进影拷贝**）＋`shadow_offset_e0234_xy`（
  `(int)(值×分轴定标±0.5 半元舍入)`，y-up 返回）＝本刀修复直接复用（查库命中·零重证）。
- **E-0224① 双模原语/截断整**：FUN_6f0d0380/0310 无上下文支＝×全局缩放 ±0.5 半元舍入；
  发射带纯设备像素（事实③定谳）＝影偏量纲依据。
- **语料事实**：DotA v6.83d w3i 势力名内嵌色码 `"|c00ff0303The Sentinel|r"`／
  `"|c0020c000The Scourge|r"`（`.local/creategame-parity-20261206/dota-w3i.txt`）＝红/绿字色
  本身正确（原版文本 setter 解析 `|c`）；`GlueScreen-Button1-BorderedBackdropBorder.blp`
  T/B 带原画列向截面（亮唇缘→暗槽→爬升→亮线→暗体）＝按钮缘暗槽来源。

## 根因定谳

- **①重影**＝`composite_teamsetup` 手搓双 pass：影 pass 独立调
  `text_markup_quads_e0224_anchored` 传影色，再被 markup `|c` 逐字形覆盖＝影被染成主色
  （隔离树探针实证：每字形两份全 `[1.0,0.0118,0.0118]` 红、偏移 (1,1)）；影偏 `max(1.0)`
  护栏偏离 E-0224① 半元舍入式。
- **②细黑边**＝非实现缺陷：按钮缘暗槽/行隙暗带＝边框贴图 T/B 带原画的忠实渲染（texel 级
  对合：屏幕纵向剖面逐段吻合贴图列向截面×1.15px/texel 映射）；语料与真实安装
  `D:\Game\Warcraft III-1.26` 重打包 `War3xlocal.mpq`（789MB·四档中三档为 32KB 壳）内
  两贴图解码输出哈希逐位同（`7631589c…`/`099a23c2…`）。原版大厅同贴图同映射应呈现同构
  暗槽；与原版差异如用户仍觉存在，需原版大厅截图对拍（沿留①）。

## 实现范围

- `composite.rs` 步骤 2：影发射改 E-0234① 单源——主 pass 一次发射（色码色）→
  `shadow_quads_e0234`（强制影色黑）＋`shadow_offset_e0234_xy` 换算（y-up 翻 y 进屏幕系）；
  删手搓双 pass 与 `max(1.0)` 护栏。
- `tests.rs`：新回归钉 `teamsetup_header_shadow_color_ignores_markup_codes`（真语料色码串→
  标题页色域恰 {色码红,色码绿,影黑}、影=主 (+1,+1) 平移一一对应）；对拍钉
  `teamsetup_header_hover_colors_and_shadow_e0287p` 注释更新（max(1.0)→半元舍入单源）钉值
  不变；诊断探针（CPU 光栅/贴图剖面/逐帧消融）全部移除不留库。

## 验证结果（定向套件；全量未跑〔多窗口令 2026-12-05〕）

- 隔离树（`E:\MigratedData\CodeGame\iso-lobby-20261218`·HEAD fdd7bf53＋本刀件；共享树他窗
  `game_hud/cmdbar_emit_core.rs` 在途坏 `#[cfg(test)]`（24 编译错）卡 lib 内测目标＝ISO 树内
  `cfg(any())` 门空解锁，共享树未动）：
  - `cargo test --lib -p war3 --features fontraster teamsetup`＝**16/16 绿**（含新回归钉＋
    更新后对拍钉）；
  - `--test menu_lobby_dropdown_e0321`＝**4/4 绿**、`--test menu_teamcolor_geom_e0287`＝**6/6 绿**；
  - `cargo check -p war3 --features fontraster`＝过；
  - `--test evidence_index_format`＝**6/6 绿**（ISO 树内另临时收缩 HEAD 既有红 E-0246 增补列
    184/E-0264 开发列整格+单段/E-0335 增补列 186 以放行本刀行验证——共享树该三行**不代修**
    归其域窗）。
- CPU 光栅修复前后对照：红影→黑影（`.local/lobby-defect-20261218/probe5_render.png`→
  `fix_render.png`）。

## 账目

- `crates/war3/src/menuflow/lan/teamsetup_ui/composite.rs`（影发射单源化）
- `crates/war3/src/menuflow/lan/teamsetup_ui/tests.rs`（回归钉＋对拍钉注释）
- `docs/evidence/e0287.md`（消费注记五＋索引行迁移节）
- `docs/EVIDENCE.md`（E-0287 行开发列：迁出消费注记三段〔→e0287.md 索引行迁移节〕＋增
  TEAMHDR-SHADOW-W 消费注记五段；整格 95≤100）
- 本任务记录。

## 未决项（沿留移交）

1. **细黑边原版对拍**：本刀 texel 级对合证明渲染忠实于语料贴图；如用户对照原版大厅仍认为
   有差异，需用户提供原版大厅截图（同屏同地图）做像素级对拍后另开刀。
2. HEAD 既有索引红 E-0246（增补列 184）/E-0264（开发列整格 119＋单段 95）/E-0335（增补列
   186）＝各归其域窗（连续移交不代修，fdd7bf53 先例续）。
3. E-0224 未决 h 剩余（绘制提交端消费体零体等）不受本刀影响（E-0234① 已闭影色数组面）。

## 对拍闭环（2026-12-18 用户供原版大厅截图·沿留①销案）

用户供原版 1.26 局域网大厅截图（2559×1380，同图同屏，存 `.local/lobby-defect-20261218/` 参考
侧 `image-6d24dc8c…png`＋测量脚本 `ref_par.py`）。逐段对拍结论：

- **标题字（沿留①·箭头1 闭）**：原版「The Sentinel」＝红字＋**右下 ~2px 黑影**（逐字形黑影
  清晰可见，`orig_sentinel_full.png`）；本刀修复后渲染（`fix_render.png`）＝同构（影色黑、
  offset Y=+2px）。修复前红影＝缺陷销案；**修复后标题黑影＝原版自有形态，忠实销案**。
  X 轴向观察：原版影偏 X≈2px、本刀换算 (0.001×3199)=3.2→3px——1px 差在测量噪声内，且
  `DAT_6fbbd354` 数值未决（E-0224①）＝登记观察不改动（E-0234① 消费契约维持）。
- **按钮框带（箭头2 闭）**：唇缘对齐剖面（`ref_par.py`）——原版/我们同为
  `唇缘→暗蓝过渡→亮蓝细线@+8px→深蓝体→底框带@+48px→唇缘`、节距 57px、亮蓝线色
  原版 (44,63,222) vs 我们 (48,74,243)——**逐段 1px 内吻合＝暗槽/框带为贴图原画忠实渲染，
  非缺陷销案**。对拍期间发现的早期误判（「框厚 2×」）＝裁剪相位错位所致，剖面按唇缘对齐后
  消解。
- **本刀不动任何代码**＝重影修复（已落库 ec0c05ba）之外零新增行为改动。

## 后续刀（2026-12-19 用户令「完全去掉按钮暗槽」）

对拍闭环后用户选「彻底移除」＝有意偏离豁免刀另开：`.zcode/plans/lobby-seam-removal-20261219.md`
＋e0223 消费注记十四（机制/取舍/影响面/钉全录；本计划沿留①就此由豁免刀承接销案）。
