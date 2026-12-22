# MINIMAP-MATRIX-W 任务记录（小地图基矩阵消费，2026-12-22）

## 目标

消费 E-0333 已登记的 Game.dll 真字节，恢复 `FUN_6f1a8330` 余因子矩阵与
`FUN_6f39a680` 三路基矩阵构建，再接到现有 `minimap::base_matrix` 纯核。
世界到小地图与小地图到世界仍由原版乘链 `M(+0x750)`、`M(+0x72c)` 计算。

## 基准与证据

- War3.exe SHA-256：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
- Game.dll SHA-256：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- E-0333 增补 HUD-EV2：`FUN_6f1a8330` 68 条指令钉、`FUN_6f39a680` 合成乘序与
  矩阵槽位、`FUN_6f1a85a0` 标量因子、`FUN_6f1a9110` 缩放核。
- 既有摘要：`evidence/summaries/e0333a-minimap-static.txt`。
- 复核通道：现有 `probe_e0333a_minimap_static.py` 对固定 Game.dll 做 capstone
  线性解码与地址断言；REA 共享桥当前冷态且 spool 有 56 项排队任务，本窗不
  重启桥、不改共享队列。目标 DLL 在本窗前后均按哈希校验。

## 证据契约与验收向量

1. `FUN_6f1a8330(ecx=九个 float 输入, [ebp+8]=输出)` 按已钉的 68 条指令逐项
   转录九个余因子输出；负项按 `xorps` 符号掩码执行。
2. `FUN_6f1a9110` 用 `w=1.0f/f` 逐元缩放九元基矩阵；`FUN_6f0d3340` 组合
   行为是从同一九元上下文算标量因子和余因子矩阵，再缩放。
3. `FUN_6f39a680` 三次构建的输入槽为 `+0x654`、`+0x69c`、`+0x6e4`，输出
   分别落入 `+0x678`、`+0x6c0`、`+0x708`；随后按既有 K6 乘序生成
   `+0x72c`、`+0x750`、`+0x774`、`+0x798`。
4. 数值验收向量：输入对角矩阵 `[2,0,0,0,3,0,0,0,4]`，标量因子应为
   `24.0`，逆矩阵应为 `[0.5,0,0,0,1/3,0,0,0,0.25]`；精确整数逆矩阵向量
   输入 `[1,2,3,0,1,4,5,6,0]`，预期余因子为
   `[-24,18,5,20,-15,-4,-5,4,1]`、标量因子为 `1.0`。
5. 验收运行定向矩阵套件、`battle_hud_e0333b` 与小地图内容/交互同域套件，
   并运行触及 crate 的 `cargo check`。

## 实现范围

- 扩展 `evidence/parsers/probe_e0333a_minimap_static.py`，机械输出并钉住
  余因子体、三路构建调用及输入/输出槽，更新其确定性摘要。
- `game_hud/minimap/base_matrix.rs` 实现余因子矩阵和完整基矩阵构建，增加
  三路 `RebuildSlots` 产物接口，复用已有 `mat_mul` 和 K6 `MUL_CHAIN`。
- 为原版指令站和数值契约新增定向回归。内容帧的像素发射仍须等视口边界
  来源及运行时输入接线闭合后再开启。

## 未决项

- `+0x168..+0x174` 四角的写入来源已由 E-0333 A2 登记；三路输入状态在产品帧路径中的来源与更新时间仍未证明。
- `FUN_6f0d2370` 的 Draw 投影 ctx 约定、地图裁剪环及小地图点/纹理几何。
- 车道迷雾生产写核 `FUN_6f233e90` 与组色写方。
- 新增证据摘要不包含完整 REA JSON 原始输出；结论范围限于基准 DLL 的机械
  字节读取及本窗明确转录的静态调用契约。

## 实施进展（2026-12-22）

- 已完成 `basis_cofactors` 九输出逐项实现、`base_matrix_from_state` 标量→余因子→
  缩放序，以及 `RebuildSlots` 三路输入/输出槽接线和 `rebuild_and_composite` K6
  组合接口。
- 已在 `battle_hud_e0333b` 增加精确余因子向量、对角逆矩阵和三路槽写回验收；
  更新 `minimap.rs`、`base_matrix.rs` 的旧缺口说明，并在 `docs/evidence/e0333.md`
  登记消费边界。
- 解析器摘要 `--check` 通过（65/65）；定向套件通过 39/39（`battle_hud_e0333b`
  12、`hud_minimap_click_r351` 5、`hud_minimap_content_r656` 8、
  `hud_minimap_normbox_supply_r469` 8、`hud_minimap_runtime_r652` 6）；
  `cargo check -p war3` 通过，改动文件 rustfmt 检查通过。首次测试发现 `neg`
  导入遗漏及对角向量的负零期望不符，均已修复并复跑通过。全量未跑（多窗口令）。
- 工作树含一个预先存在、与本刀无关的未跟踪文件
  `evidence/jobs/job-e0304-scene-light-terrain-chain.json`，收尾时不纳入本刀。
