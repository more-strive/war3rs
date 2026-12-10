# E-0299 逐块 GPU 缓存跨帧回归（TOBX-W，2026-12-10）

性质：写码窗（回归向量刀）。只消费在库证据与既有离屏 helper；**零新 REA job、零 War3.exe 启动/attach、零视觉模型/OCR**。写集限 `render/terrain_overlay/block_gpu.rs` 与 `render_terrain_overlay_block_e0299.rs`；共享文档（EVIDENCE/TRACKS/e0299.md）按任务书不在本窗写集，未动。

## 开工核对

- 会话开工基线 HEAD=`6ee57dbe`；收刀时 HEAD=`b1610eaa`（他窗 menu 落盘，触及面不相关；本窗验证与 diff 复核均在含该基的盘面上）。`python -I scripts/window_stage.py sentinel --fix` 于提交前执行（见验证结果）。
- 目标哈希复核（python hashlib 实跑）：`War3.exe`＝`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll`＝`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，与 EVIDENCE「基准身份」一致。
- E-0299 面无其他在途认领冲突；盘面其余 M/??（pageface、quad、texture、soundinfo、e0338 取证、render-upload 窗等）归他窗，未卷入。

## 目标

补逐块 GPU 缓存（`OverlayBlockGpuSet`）的更长跨帧向量：块 A 挂接后离开可见块带数帧，期间块 B 挂接并单独绘制，随后 A 重新入带。验收三条：A 离场期间从绘制序消失；回场后复用原句柄（不重建）；B 的资源与绘制顺序可单独验证。先写逐帧期望（draw_order/句柄/读回字节），再跑测试判定是否复现生产缺陷；复现才动 `block_gpu.rs`。

## 证据（已读原文，非转述）

| 面 | 证据 | 读到的原文要点 |
|---|---|---|
| 分派体全尸 | E-0299 事实①，raw `out-20261119165117-e0299d-vc64-attach-1vyo.json` `content[].text` JSON → `structuredContent.normalized_result.items[1].pseudocode`（541B，status ok） | `FUN_6f7374a0`：门 `ctx+0x970&4` ∧ `ctx+0x110!=0`；逐带项 `iVar1=ctx+0x114[i]`；`*(iVar1+100)==0 → FUN_6f7178d0(iVar1)`；**重读同一带项** `+100!=0 → FUN_6f139620()`。非零槽直接走绘制支——本函数不清槽，离带不清 |
| 挂接写站 | E-0299 事实②，同 raw `items[0].pseudocode`（15330B） | `FUN_6f7178d0` 尾段 L385/L388：`uVar4=FUN_6f12a400(); *(local_1b8[9]+100)=uVar4;` 后逐桶 `FUN_6f12a6a0(...) } while (iVar3<0x14)` |
| 清零站 | E-0299 未决 1 收窄，raw `out-20261119165252-e0299e-batchmodel-i2ko.json` items[2]（161B，status ok） | `FUN_6f7216e0`：`if (*(param_1+100)!=0) { FUN_6f04f1a0(); *(param_1+100)=0; }`——唯一登记清零路径（生成体首调），离带/空带都不触发 |
| 消费注记 | `docs/evidence/e0299.md` TOB-W / TOBR-W 两节；`docs/TRACKS.md` worldrender 行 | 逐块提交与 CPU 资源装配已落；生产帧待 `FUN_6f721b70`/`FUN_6f6eff30`/门旗/实时资源接线 |
| raw 复核 | subject digest 两份 raw 均 `e04d1716…b09d0c3a`（`structuredContent.subject`） | 与基准一致；SHA-256 与 e0299.md 原表一致（`8a93c69d…`/`0247ee08…`） |

## 逐帧期望（先记后码；合成 32×4 网格，显式块 ID A=11、B=27）

块 A=块坐标 [0,0]（屏 [0,16)）、桶 4/类 1；块 B=[1,0]（屏 [16,32)）、桶 2/类 3（plane0=LE 最低字节：A 字面 `0x0100_0001`→字节 0x01→桶 4，B `0x0100_0002`→0x02→桶 2）。投影 `x/32,y/4`；Frame3d 黑 clear。读回四行同字节（逐行 128B）：

| 帧 | 旗标 | 带序 | draw_order | 句柄 A/B | 逐行字节 |
|---|---|---|---|---|---|
| f0 | 0x04 | [A] | [A] | 1/None | A色 [ff,ff,ff,80]×16＋clear×16 |
| f1 | 0x04 | [B] | [B] | 1/2 | clear×16＋B色 [00,ff,00,ff]×16 |
| f2 | 0x04 | [] | [] | 1/2 | 全 clear |
| f3 | 0x00 | [A,B] | [] | 1/2 | 全 clear（关门清序） |
| f4 | 0x04 | [B,A] | [B,A] | 1/2 | A色×16＋B色×16 |
| f5 | 0x04 | [A,B] | [A,B] | 1/2 | A色×16＋B色×16 |

期望色值取零桥钉值表 `OverlayTexturePlan::pure_color_rgba`（`BUCKET_COLOR_TABLE`/`BUCKET_ALPHA_TABLE` 转录），不取自实现输出。f1 另钉 `supply(A,…)==false`（已挂接拒绝重供）；f4 同钉 B。

## 缺陷判定（先测后码）

- 首跑红：f1 读回全黑。定位＝**测试向量作者笔误**：B 区域误写 `0x0200_0001`（plane0 字节 0x01→桶 4，而 `plan_b` 只映射桶 2 → 全 discard；`bVar2` 门按任一桶非空放行，故句柄/绘制序断言过而像素黑）。修正为 `0x0100_0002` 后全绿。
- **跨帧场景在现行 `block_gpu.rs` 上不复现生产缺陷**：`attached` 跨帧持留、`draw_order` 每帧清空、生成失败/离带不释放槽、句柄按挂接账目 `len+1` 定数——六帧向量（含空带帧、关门帧、带序反转）逐条符合期望。按「无缺陷不写猜测改动」纪律，`block_gpu.rs` **零改动**。
- 向量顺带钉住一个验证面语义：块网格有子格入桶而其计划未映射该桶时，照 `bVar2` 门挂接、该桶 discard（f1 首跑黑帧即此输入的现成回归输入，已按正确向量另行覆盖）。

## 改动

- `crates/war3/tests/render_terrain_overlay_block_e0299.rs`：＋159 行——新向量 `gpu_block_out_of_band_frames_skip_draw_and_reentry_reuses_handle`（六帧逐帧 draw_order/句柄/`terrain_drawn`/读回字节断言＋离场重供拒绝钉）；文件头加跨帧向量一行。复用既有 `BlockInputs`/`warp_device`/`compose_and_read` helper，零新增生产接口。
- `crates/war3/src/render/terrain_overlay/block_gpu.rs`：零改动（缺陷不复现，见上判定）。

## 未决项

1. 生产帧接线（`FUN_6f721b70` 可见块带生产、`FUN_6f6eff30` 视锥、门旗写方、实时 plane0/角点/相机投影、失效重建触发）归对应窗口——本窗只保 `supply`/`advance_frame` 显式输入接口不动。
2. 块失效清零（`FUN_6f7216e0` 语义）在 `OverlayBlockGpuSet` 尚无显式入口；触发时序取证（E-0299 未决 1 残余）仍开放。本向量只证「离带不清」，不证「永不清」。
3. 本窗无 EVIDENCE/TRACKS/e0299.md 登记（任务书写集限制）；跨帧向量随本任务记录在档，后续触及 E-0299 的窗可援引。

## 验证结果（实际输出）

- `cargo test -p war3 --features render --test render_terrain_overlay_block_e0299`：首跑 exit=101（11 过 1 败＝向量笔误）；修正后 exit=0，**12 passed; 0 failed**（新增 1）。fmt 后终态复跑（与 frame3d 合跑）同绿：12 passed。日志 `.local/terrain-overlay-block-gpucache-tobx-w/{test-first,test-second,test-final}.log`。
- `cargo test -p war3 --features render --test render_frame3d`：exit=0，**13 passed; 0 failed**（同域回归零回归）。同上 final 日志。
- `cargo check -p war3 --features render --lib`：exit=0（8.60s；29 条警告＝项目现有，与 TOBR-W 记录同数，本窗未触 lib）。
- 触及文件定向 `rustfmt --check`：初检 3 处折行，应用后 clean；文件保持纯 LF（HEAD blob 纯 LF 同族，`git diff` 纯 159 插入零行尾噪声）。
- WARP 适配器实得（`DeviceType::Cpu` 断言过），零 skip。
- **全量未跑（多窗口令）**。

## 提交

- `python -I scripts/window_stage.py sentinel --fix` → index 与 HEAD 一致（提交前实跑输出见下）。
- `window_stage.py commit` 只圈本窗两文件：`crates/war3/tests/render_terrain_overlay_block_e0299.rs`、`.zcode/plans/terrain-overlay-block-gpucache-tobx-w.md`；提交后核对 `git show --stat` 文件数=2。
