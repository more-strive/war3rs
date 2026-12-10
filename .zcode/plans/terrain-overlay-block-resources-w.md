# E-0299 覆盖层逐块 CPU 资源装配（2026-12-10）

## 开工与目标

- 开工 HEAD `600aa752`，已含逐块 GPU 提交 `ab6b4188`。主目录 `sentinel --fix` 确认 index 与 HEAD 一致。按证据档、轨道、任务记录和盘面核对，本窗认领 `render/terrain_overlay` 的 E-0299 CPU 资源装配及定向验收，盘面其他在途改动归 FDF／菜单窗。
- `testdata/WarcraftIIIFrozenThrone/War3.exe` SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，`Game.dll` SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，均与 EVIDENCE 基准一致。
- 接收显式全图显示网格及角点，将指定块装配为 `OverlayBlockResources`，交给已提交的 `OverlayBlockGpuSet::supply`。零新 REA job、零旧执行台重跑、零原版启动或 attach、零视觉模型和 OCR。

## 证据和依赖

- 先按 `FUN_6f7178d0`、`FUN_6f725030`、`FUN_6f726960` 查索引、详情及摘要。E-0299 事实②，raw `evidence/raw/out-20261119165117-e0299d-vc64-attach-1vyo.json`（SHA-256 `8a93c69dac2b38adfa2a81517c20a5b80c0520764835dc31c8f8b54f0376b434`）与 `out-20261119165252-e0299e-batchmodel-i2ko.json`（`0247ee089ce50098936ecd9b58781490ff7f6e5778b6eeb596aac3ff0e19edd2`）。逐项解 `content[].text` 内 JSON 及 `normalized_result`，两份 subject 都与基准一致，反编译 d 的两体、e 的三体均为 ok。
- raw d 中 `FUN_6f7178d0` 先取 `FUN_6f725030` 四界再各乘 4。桶环用 `< high`，角点环用 `<= high`，角点世界 Z 调 `FUN_6f71f0c0(x,y,7)` 再加 2.0，顶点属性来自基格记录 `+0x10/+0x14/+0x18`。有子格入桶才进入 CModel 创建及 `0x6f71817d` 挂接。raw e 的 `FUN_6f12a400` 创建 CModel，`FUN_6f7216e0` 释放并清零块 `+0x64` 槽。
- E-0300 增补十 F 定义块 `+0x30/+0x34` 为块列／行，`ctx+0xb4/+0xb8` 为基格宽／高。复用 `terrain_cliff_shadow::block_rect`。E-0298 四期 O/Q 钉清 gate 1 显示 plane0 和 WPM 路径 plane3 分域。复用 `fold_coverage_byte`、`TerrainOverlayMesh::build_subgrid`、`OverlayTexturePlan`。本刀无新增地图或 MPQ 解析，新增向量为合成显式输入，旧 WPM 语料按原回归读取。
- 复读 `evidence/summaries/e0300-w10-statetable-probe.txt` Q4 块矩形、`e0299-vc64-rg45-ub3.txt` 挂接站，以及 E-0298 四期 raw `*e0298a-bridge-socp.json`、`*e0298b-gate-asm-ab34.json` 的 `normalized_result`。E-0298 两份 raw 的盘面为 CRLF，LF 归一后的哈希前缀分别为 `daae27331c2186b9`、`cca8b176fb25956d`，与详情表一致。`0x6f717a63` 为脏区版分支，`0x6f717a6c` 压 gate 1，`0x6f7250bf` 调 `FUN_6f726960`。

## 输入与验收契约

- 基格矩形 `[4*col, min(4*col+4,W)) × [4*row, min(4*row+4,H))`。四界各乘 4，内部块为 16×16 子格，地图边缘先在基格钳住，再展开子格。零维、溢出、块起点越界及不符源尺寸／长度结构化拒绝。
- 全图显示 dword 子格网格为 `(W*4)×(H*4)` 行主序。半开区域按全图 stride 读取，`fold_coverage_byte(dword,1)` 后用已有全量版桶核和显式 alternate。plane3 即使有不同位或特标也不参与。`ctx+0x824≠0` 脏区桶缓冲是另一条取值路径，留待接线。
- 高度与 12B 属性都是预采样的全图子格角点源，尺寸 `(W*4+1)×(H*4+1)`。块四界上的角点都摄入，用全图角点 stride 保证相邻块读到同一高度和属性。高度由装配核加 2.0。调用方用全局子格角坐标和加偏后 Z 显式提供归一化屏幕 XY，接入现有 NDC 验证管线。各块保留自己的子格尺寸和桶索引域。
- 逐块沿用显式 `OverlayTexturePlan` 和 `storm406_bits`，纯色类由调用方填写。全跳过时 CPU 网格仍承载尺寸及 SKIP 数组，供给后 GPU 空槽可补供。有效装配与 GPU 带序只验证显式输入边界。
- 验收向量覆盖非零原点内部块、右下角非整块钳制、左右共享角点及行偏移、plane0/plane3 不同位与 plane3 特标、空桶、坏尺寸／长度／非法块。组合使用两个不同块分别供给，断言按逆坐标顺序的可见带提交，并在独立屏幕区域读回各自颜色。

## 产品帧未决

- `FUN_6f721b70` 可见块生产、`FUN_6f6eff30` 六面视锥、`ctx+0x970` bit2 门旗写方。
- 实时显示 plane0 写流、`ctx+0x824` 脏区输入、块失效及重供时序。
- 实际角点高度／属性输入、纯色桶类、Storm 采样实参、世界相机投影，及窗口／无头生产帧接线。

## 实现范围

- `render/terrain_overlay/block_resources.rs` 提供 `OverlayBlockSource::new`、`build_block` 和结构化错误，`terrain_overlay.rs` 导出接口。块身份继续由 `supply` 调用方绑定，输入块与可见带不要求坐标顺序一致。
- `render_terrain_overlay_block_e0299` 追加五个 CPU 向量和一个 WARP 组合向量，沿用原有合帧与读回入口。
- `docs/evidence/e0299.md` 追加消费注记，`docs/EVIDENCE.md` 与 `docs/TRACKS.md` 叠加同一条消费导航。

## 验证结果

- `cargo check -p war3 --features render --lib --bin game_client` 退出 0，47.15 秒。日志有 29 条项目现有警告，均在本窗范围外。
- 首轮定向测试中索引 6/6、E-0299 11/11。E-0298 有两项写入系统临时地图文件时返回 Windows 访问拒绝（错误 5），该轮停在 E-0298。复跑将 `TMP`、`TEMP` 定向到项目 `.local/terrain-overlay-block-resources-w/test-temp`。
- `cargo test -p war3 --features render --test render_terrain_overlay_block_e0299 --test render_terrain_overlay_wpm_e0298 --test render_terrain_w13_e0300 --test evidence_index_format -- --nocapture` 复跑退出 0。E-0299 11/11（新增 6/6）、E-0298 8/8、E-0300 W13 7/7、索引 6/6，合计 32/32，零环境跳过。
- E-0299 内部块 16×16，四个入桶子格为 2、1、8、4，首角 Z=610。钳制块 4×8，末角 Z=1518。左右与上下共享边的高度及属性相等。WARP 合帧输入带为 `[73, 11]`，提交序一致，句柄依次为 1、2，20×4 目标每行左 16 像素为桶 4／类 1，右 4 像素为桶 2／类 3。
- E-0298 旧验证读取 `War3.mpq` 内 BootyBay、IceCrown、Forestwalk 地图容器的 `war3map.wpm` 与 `war3map.w3e`，现有解析链得到 768×384、768×768、640×640 子格，帧 SHA-256 分别为 `8e1aa4c2dd9052657f72ede34a755c59654d2a38c7deb01a194a4015f8df209c`、`fb3b42015867a03c3d10d2b94bf4c88d97ec4917b171564e9eb49534f319ca15`、`00658e64ce0935fa272e8fefe317848d780a00f73e79266f6537d752d252c4e8`。
- 三个触及的 Rust 文件定向 `rustfmt --check` 通过。共享文档按提交基点叠加并保留行尾，FDF 窗同期写入的索引与轨道行保留在盘面。对待提交的 EVIDENCE blob 单独运行同一份 `evidence_index_format`，6/6。日志位于 `.local/terrain-overlay-block-resources-w/`，包括 `check.log`、`tests.log`、`tests-project-temp.log`、`index-exact.log`。
- **全量未跑（多窗口令）**。
