# MDLX 模型解析模块拆分

目标是按职责拆分 2465 行的 `crates/war3/src/model.rs`。拆分范围包括容器分派、字节读取、解析错误、几何与材质、相机、节点与发射器、事件与声音。原 `war3::model` 的解析入口、公开类型及方法由原路径提供。

本机 `War3.exe` 和 `Game.dll` 的 SHA-256 已与 `docs/EVIDENCE.md` 核对。沿用 E-0235 装载头 `FUN_6f819a80`、分节分派 `FUN_6f81b330` 及分节处理器，以 e235f、e235i 和 e235q raw 为解析依据。语料依赖为四个基准 MPQ 的 MDX 直方及 E-0276 菜单模型锚点，包括 `War3.mpq!UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx`。层键轨依赖 E-0303 的 KMTF 和 KMTA 契约。未决项沿用原证据档。

验收要求是机械核对 22 个分节的分派顺序、处理函数及错误枚举，现有真实模型与合成语料测试覆盖几何、材质、节点、轨道、灯光和解析边界。

入口从 2465 行降至 269 行。新增 9 个子模块，最长为 `nodes.rs` 的 535 行。

## 验证结果

- 迁移前后逐段比对了实现和公开声明，22 个分节的分派顺序与处理函数一致。`cargo check -p war3`、触及文件的 Rustfmt 检查及 `git diff --check` 均通过。比对结果见 `.local/model-modules-20261204/audit.log`。
- `./war3rs.ps1 test` 的库单测 903 条通过，随后在 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand` 退出，退出码为 101。第 13 项非背景像素实测 4331，预期 4446，与拆分前的回归记录一致。完整输出见 `.local/model-modules-20261204/workspace.stdout.log` 和 `workspace.stderr.log`。
- 使用本轮全库构建生成的测试程序补跑 12 套模型相关回归，共 74 条通过。详见 `.local/model-modules-20261204/focused.log`。
