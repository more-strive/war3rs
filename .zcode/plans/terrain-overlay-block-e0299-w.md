# 覆盖层逐块提交窗（E-0299 事实①② 消费·TOB-W，2026-12-10）

性质：写码窗。只消费在库证据（E-0299 事实①②、E-0300 增补十六 B、E-0298 事实④⑤、E-0268 面②/E-0282 一期 A）；**零新 REA job、零旧执行台重跑、零 War3.exe 启动/attach、零视觉判读/OCR**。

## 开工核对

- 复核 HEAD＝`52f19b8c`。`sentinel --fix` 报 index 与 HEAD 一致。工作树已有本任务同名计划、逐块代码/测试草稿和其他窗口的音频、菜单等改动。按文件 diff、证据档及 TRACKS 认领核对，E-0299 事实①②没有其他在途认领。本任务白名单只收上述逐块相关增量与登记。
- 目标哈希复核（`Get-FileHash -Algorithm SHA256` 实跑）：`War3.exe`＝`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll`＝`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，与 EVIDENCE「基准身份」一致。

## 目标

把「整图一张 OverlayFace→一张覆盖层 GPU 资源」改成按原版**逐块**提交：门与顺序照 `FUN_6f7374a0` 全尸，句柄槽照块记录 `+0x64`，绘制只走已挂接块。帧入口按证据核定后可接者接，供给缺席者不接、只留显式参数入口。

## 证据（已读原文，非转述）

| 面 | 证据 | 读到的原文要点 |
|---|---|---|
| 门与顺序 | E-0299 事实①（`docs/evidence/e0299.md`，raw `out-20261119165117-e0299d-vc64-attach-1vyo.json` 第 1 项 `normalized_result.items[1].pseudocode`，541B） | `if ((*(byte*)(ECX+0x970) & 4) != 0 && *(int*)(ECX+0x110) != 0) { do { iVar1 = *(int*)(*(int*)(ECX+0x114)+uVar2*4); if (*(int*)(iVar1+100)==0) FUN_6f7178d0(iVar1); if (*(int*)(*(int*)(*(int*)(ECX+0x114)+uVar2*4)+100) != 0) FUN_6f139620(); uVar2++; } while (uVar2 < *(uint*)(ECX+0x110)); }`——**重读的是块字段**（第二次仍从 `ctx+0x114` 取指针再读 `+100`），不是生成体返回值 |
| 挂接 | E-0299 事实②（同 raw `items[0].pseudocode` 尾段） | `uVar4 = FUN_6f12a400(); *(undefined4*)(local_1b8[9] + 100) = uVar4;` → 逐桶 `FUN_6f12a6a0(0,verts,0,3,idx,count,tex[i],2,9,-1,0)`（`i<0x14`）——写站在装配尾，写完才可能非空 |
| 块记录 | E-0300 增补十六 §B（`docs/evidence/e0300.md`）＋E-0298 事实④⑤＋E-0268 面② | 块=0x94 记录；`[+0x4e]` 可见字节、视锥命中压入 `[+0x10c]`（计数 `[+0x110]`／数据 `[+0x114]`）；`vc+0x30/+0x34`=视域 col/row 基（`FUN_6f737150` 同域消费） |
| 渲染体 | E-0268 面②3／E-0282 一期 A | `FUN_6f139620`=递归模型带走查器（caller 含 `0x6f7374e7`＝本 pass 模型带支） |
| 帧入口 | E-0268 面②（`FUN_6f736980` 四段序）、raw d xrefs | `FUN_6f7374a0` 为第 3 段，夹在 ② cliff 纹理/裙边与 ④ tile 地面之间。raw d 另列同宿主体内引用 `0x6f7369bb/0x6f7369dd`。上层为世界 pass 分派器 `FUN_6f76f060` case0 |
| 勘误核对 | E-0332 勘误候选 3（`docs/evidence/e0332.md`） | 修正 E-0299 事实⑤的 `node+0x58` 读法，事实①②适用范围照旧 |

按 `6f7374a0`、`6f7178d0`、`6f71817d`、`6f721b70`、`6f6eff30` 查库后读取 raw a/d/e 的 `content[].text` JSON 和 `normalized_result`。三份 SHA-256 与 E-0299 原表一致，分析 subject 均为上述 Game.dll；a 的 13 个宿主解析有结果，d 的两体和 e 的三体反编译均为 ok。复读 `e0299-vc64-rg45-ub3.txt` 与 `e0300-splat-host-ev-static.txt` B4/B5。GPU 验收使用合成覆盖字节、角点和显式纯色桶类，经现有 `build_subgrid` / `OverlayTexturePlan` 转换，无新地图/MPQ 资源解析。

## 输入（原版语义→产品显式参数）

| 原版 | 语义 | 本刀承载 |
|---|---|---|
| `ctx+0x970` bit2 | 覆盖层 pass 门 | `flags_970: u8` 逐帧显式入参（`0x4` 位） |
| `ctx+0x110` | 可见块带计数 | `band.len()` |
| `ctx+0x114` | 可见块带（有序指针数组） | `band: &[OverlayBlockId]`（**保序**，可非连续） |
| 块 `+0x64` | 覆盖层 CModel 句柄（0=未挂接） | 逐块句柄槽（跨帧持留） |
| 逐块资源 | 该块子格网格与纯色桶计划 | `OverlayBlockResources` 按块显式供给 |
| `FUN_6f7178d0` | 生成体（装配+建 CModel+挂接） | `OverlayBlockHost::generate` 写宿主句柄槽，分派器再调用 `handle` 重读 |
| `FUN_6f139620` | 渲染体（模型带走查器） | `OverlayBlockHost::draw` |

## 验收向量（先记后码）

1. **关门**：`flags_970=0x0`（bit2 未置）+ 非空带 → 零 op、零 generate、零 draw、句柄不变。
2. **空表**：`flags_970=0x4` + `band=[]` → 零 op（门后仍要计数非零，两段与）。
3. **非连续块输入顺序**：`band=[7,2,9]`，三个初始空槽逐块依次读槽、生成、重读、绘制。
4. **已有句柄不重建**：重复提交已有句柄的块时，每次读槽并直接绘制，生成调用为 0。
5. **首建成功同帧绘**：空槽生成并挂接后，同帧重读该槽并绘制。
6. **未挂接后续帧可重试**：生成后槽为空，本帧只生成。下一帧供给到位，生成并提交绘制。raw d 中没有子格入桶时不会建 CModel，GPU 验收也覆盖这一输入。
7. **逐块资源缺席只跳该块**：中途未挂接时仍按带序提交后续已有句柄的块。
8. **GPU 逐块**：使用不同纯色桶类，断言首帧按带序绘制并读回末块颜色，第二帧复用已有资源并接收补供。关门/空带清除上一帧的绘制请求。

## 未决（本窗不猜）

1. **`FUN_6f721b70` 可见块生产**（AABB→`[+0x4e]` 清 bit0/视锥→置 bit0 并压入 `[+0x110]/[+0x114]`）未落码：产品无可见块带生产方 ⇒ 生产帧不接。
2. **`FUN_6f6eff30` 六面视锥**未落码（E-0300 增补十六 §B 只到调用序）：无剔除判定 ⇒ 同上。
3. **逐块资源生产**：E-0300 增补十 F 已给 `FUN_6f725030` 的钳制格矩形，raw d 把四界再乘 4 得子格矩形。产品尚缺实际块覆盖数据、角点、桶类及世界投影供给。E-0298 四期 O/Q 的显示 plane0 与 WPM 路径网格分立，当前整图 `OverlayFace` 不能作为该生产源。
4. **`vc+0x64` 清零时序**：raw e 的 `FUN_6f7216e0` 明示非零时调用释放并写 0，raw d 中生成体首调它。其他运行期失效触发和产品重建接线仍待核。本刀生成分支只接受零槽，已有非零槽直接提交。
5. `FUN_6f139620` 的 ECX 实参（模型句柄 vs 走查器宿主）伪码不可见——产品侧 `draw(block, handle)` 以句柄显式传递，不推断寄存器约定。
6. **门旗生产**：E-0300 增补九 B11、SPLAT-EV §I 记录构造值 `0x7d91`，bit2 初值为 0，同族 XOR 站静态零引用。本刀接收显式旗字节，`game_client` 无对应帧状态供给。窗口、无头路径仍由 `main.rs` 装配整图 `OverlayFace`。

## 实现范围

- `crates/war3/src/render/terrain_overlay/block_pass.rs`：门旗、带序及生成后重读。同一宿主拥有句柄槽，分派器通过读槽获取非零句柄。
- `crates/war3/src/render/terrain_overlay/block_gpu.rs`：逐块补供和惰性 GPU 挂接，独立资源持有非零局部句柄。每帧清空上一帧绘制序，槽跨帧持留。
- `crates/war3/src/render/terrain_overlay.rs`：子模块声明与 re-export。
- `crates/war3/src/render/frame3d.rs`：新增 `TerrainLayer::OverlayBlocks`（帧入口，format/相机门同 `Overlay`）+ 绘制臂。
- `crates/war3/tests/render_terrain_overlay_block_e0299.rs`：记录宿主验证调用序，WARP 执行合帧与像素读回。
- 文档：`docs/evidence/e0299.md` 消费注记、`docs/EVIDENCE.md` E-0299 索引、`docs/TRACKS.md` 渲染线条目。

**接线完成度**：显式提交入口及 NDC 合帧已实现。窗口和无头生产帧接线均待上述输入供给。

## 验证结果

- 主目录首次编译被其他窗口的菜单改动 `menuflow/options_widgets.rs` 的 `host_modes` 移动后借用（E0382）挡住。该改动更新后重跑通过。
- `cargo check -p war3 --features render --lib --bin game_client` 通过，exit 0，48.53s。主目录含其他窗口在途改动。
- `cargo test -p war3 --features render --test render_terrain_overlay_block_e0299 --test render_terrain_overlay_e0282 --test render_terrain_overlay_wpm_e0298 --test evidence_index_format -- --nocapture` 通过，exit 0。本刀 5/5，E-0282 8/8，E-0298 8/8，索引格式 6/6。WARP 合帧通过像素读回断言，E-0298 三档地图分别输出帧哈希，零环境跳过。
- 五个触及的 Rust 文件通过定向 `rustfmt --check`。共享文档按提交基点叠加并做字节核对。日志位于 `.local/terrain-overlay-block-e0299-w/`（`check.log`、`overlay-tests.log`）。
- **全量未跑（多窗口令）**。
