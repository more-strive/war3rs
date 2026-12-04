# 模型渲染模块拆分

将 2622 行的 `render/model3d.rs` 按网格、相机、GPU 管线装配、动画、光照、粒子与绘制拆分。`Model3dRenderer` 继续持有渲染状态，现有 `render::model3d` 路径继续提供原公开类型、常量和方法。

本机 `War3.exe`、`Game.dll` 的 SHA-256 与 `docs/EVIDENCE.md` 相符。复核 E-0235 提交核 `FUN_6f0f1370`（e235u 原始反编译）与 E-0285 图元映射 `FUN_6f13c200`。相机沿用 E-0295 `FUN_6f0d31d0` 和 `FUN_6f0d2ad0`（e0295m、e0295o 原始结果）及 E-0276 相机键轨。菜单动画、材质、光照和粒子沿用 E-0302、E-0303、E-0304、E-0307、E-0326。语料依赖为基准 MPQ 覆盖序中的菜单背景 MDX（CAMS、GEOS、MTLS/TEXS、键轨、PRE2）及 `UI\MiscData.txt` 的 `[MenuZFog]`。原有证据未决项留在各登记档。

验收逐段比对 Rust 函数、WGSL、公开声明、初始值与调用顺序，执行编译与现有相机、动画、材质、光照、粒子、实体实例和菜单绘制回归。

## 验证结果

- 入口从 2622 行降至 299 行，新增 7 个子模块，最长为 `pipeline.rs` 的 943 行。逐段比对覆盖 Rust 实现、25 个顶层公开符号和原有公开方法，WGSL 字节一致。`cargo check -p war3` 和 Rustfmt 检查通过。比对见 `.local/model3d-modules-20261204/audit.log`。
- `./war3rs.ps1 test` 的 903 条库单测通过，集成测试在 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand` 退出，退出码为 101。第 13 项非背景像素实测 4331，预期 4446，与拆分前记录一致。输出摘录见 `.local/model3d-modules-20261204/workspace-summary.log`。
- 使用本轮全库构建生成的测试程序补跑 11 套回归共 67 条，全部通过，覆盖光照、粒子、纹理动画、相机和场景绘制。详见 `.local/model3d-modules-20261204/focused.log`。
