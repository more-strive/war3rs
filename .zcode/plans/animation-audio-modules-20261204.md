# 骨架动画与音频模块拆分

将骨架动画的插值、蒙皮调色板和单元测试迁入独立模块。根文件保留矩阵类型、骨架状态、局部姿态求值和运行期矩阵组装。音频按后端、播放编排、资源池和池化播放划分，静态契约与点击音表集中在入口。沿用 `render::anima` 和 `audio` 的公开路径。

原版 `War3.exe` 和 `Game.dll` 的 SHA-256 与项目基准一致。动画查库命中 E-0235、E-0260、E-0276 和 E-0302。复核 E-0276 的 `e0276r-basistables`（0x6fb6a8b0 起 128 字节）、`e0276g-evaltrio`（0x6f12e200）和 E-0235 的 `e235u-draw-bodies`（0x6f0f1370）。真实模型锚为 E-0276 资源探针记录的 `War3x.mpq!UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx`，消费轨道键、节点、GNDX/MTGC/MATS 和 PIVT 字段。带外父节点与相机带渲染等未决项沿用证据档。

音频查库命中 E-0029、E-0129、E-0237、E-0279、E-0280 和 E-0283。复核 `e129a/b/c-audio` 中点击查找 `FUN_6f33bc20` 和屏乐建轨 `FUN_6f33b770` 的记录，资源池沿用 E-0237 压缩语料及 E-0130 覆盖序，回归读取 `Sound\Ambient\AllianceGlueScreen.wav` 的 RIFF 字段。运行期设备混音、旗标语义和队列生产者等未决项沿各证据档登记。

验收比对现有函数体、常量、公开名称及测试迁移，检查动画插值与多骨组组合，检查音频资源装载、错误分类和后端调用顺序。项目检查与定向测试复用已有构建目录。

## 验证

- 对照拆分前后的动画和音频函数体、常量及测试。九个 Rust 文件均通过 `rustfmt --check`。
- 定向执行 `cargo test -p war3` 的八个集成测试套件（anima_billboard_e0302、anima_sampler_e0302、audio_backend_e0029_e0129、audio_e0129、audio_pool_e0237_e0129、audio_variant_e0280、model_anim_e0276、model_palette_e0260），58 条通过。
- 用临时 `rustc --test` 宿主加载原动画模块，迁出的 19 条单测通过。临时宿主已清理。
- 共享工作区的首次 `cargo check -p war3 --tests` 在菜单测试 `menuflow.rs:1893` 遇到 `tmp_root` 移动后借用（E0382）。随后执行 `./war3rs.ps1 test`，共享工作区编译完成。库测试 918 条通过、1 条失败，命令退出码 101。失败项为 `menuflow::tests::skirmish_play_enters_loading_screen`（`menuflow.rs:1696`），断言实际值 1656、预期 1608。工作区测试在库测试失败处停止。
