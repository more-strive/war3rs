# 预览特性组合编译修复（render+fontraster+win32）

日期：2026-12-04。窗口：本机打包窗（用户令「重新打包」触发）。

## 目标

`package-milestone` 出包在 cargo 阶段 exit 101（E0425×1＋E0624×2＋E0616×6），修复预览包特性组合的编译红，恢复出包通道。零 REA job、零新 E-ID（纯编译兼容修复，按 AGENTS「不为纯构建配置更改伪造行为证据」口径）。

## 成因（git blame 可证）

- `588d9fe4`（refactor(render): atlas 拆分为 emit.rs＋providers.rs）把 `text_params`／`TextParams`／`cjk_takeover` 移入子模块后保持模块私有；
- `c40976d97`（选项对齐刀）在 `atlas.rs` 新增 `pub fn text_extent_of`，裸调 `text_params`＋`provider.cjk_takeover`＋直读 `TextParams` 六字段；
- 两窗聚焦验证均只跑默认特性组合（README：`fontraster` 不在默认验证范围；`render/atlas` 子树挂 fontraster 门，默认组合不编）→ 唯一编译该组合的 `package-milestone`（render+fontraster+win32）首个撞红。

## 实现范围（零行为码，纯可见性/路径）

- `atlas.rs`：`use emit::emit_frame;` → `use emit::{emit_frame, text_params};`
- `atlas/providers.rs`：`fn cjk_takeover` → `pub(super) fn cjk_takeover`（父域含 emit 兄弟模块）
- `atlas/emit.rs`：`fn text_params` → `pub(super) fn`；`struct TextParams` → `pub(super) struct`＋父模块读的六字段（text/font_size/frame_height/font_flags/font_name/char_spacing）`pub(super)`；其余字段（align/align_v/color/highlight/disabled/shadow）保持私有

## 验证

- `cargo check -p war3 --features "render fontraster win32"` EXIT=0（修复前 exit 101）
- `cargo check --workspace`（默认组合）EXIT=0
- `cargo test -p war3 --features "render fontraster win32" --lib`：874 passed / 0 failed / 0 ignored
- `package-milestone` 双跑 REPRO（读数回填于下）

## 未决与建议

- 建议：重构/写码窗收刀的聚焦验证清单纳入预览特性组合 check（与「lib 内联测试聚焦盲区」同族的口径缺口）；
- 本刀出现前的既有警告（unused doc comment 等）非本刀面，归所属窗。

## 出包读数（回填）

- 提交 `3b2e1d485b699d70e8f1b562671eb317ce5b5c64`（4 文件：atlas.rs/emit.rs/providers.rs＋本记录）；
- `package-milestone`（CARGO_NET_OFFLINE=true）run1＝新基线 `09240c65→3b2e1d48`，release 47.98s；
- run2＝`REPRO match`，终包 sha256
  `3df83ce7b3daea72dc2d92f3dde753740b0c9182339092360deb13319918fc73`
  （source-commit=3b2e1d485b699…；两跑退出码均 0，落盘日志口径）。
