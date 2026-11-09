# 客户端卡顿定位报告（2026-11-09 实测）

> **定位**：用户实机反馈「画面还是很卡顿」的定位记录。零号入档、不排期；
> 只记已复现的机制、实测数、确认的静态缺陷与待查候选。修复全部**未实施**，
> 立项另刀。与容量/服务端性能基线（[capacity-and-performance.md](capacity-and-performance.md)）
> 互补——本文是客户端下行与渲染面。

## 0. 结论速览

1. **卡顿主因不是渲染帧率，而是真图局的重连风暴（已闭环）**：破坏物全量册
   89,036 B 超 `MAX_FRAME` 64 KiB → 服务端写侧拒绝并静默断连 → 客户端每
   ~0.5–0.9 s 重连一次，世界状态反复重置。重连期间窗口 FPS 恒 60——用户看到
   的「卡」是**世界冻结/跳变**，不是掉帧。
2. **第二个独立问题（已闭环）**：release 3D 单位层稳态 **4–7 fps**。根因是
   impostor 按需软光栅的**键空间爆炸 + LRU 太小**：每秒约 45–56 次未命中 ×
   单次 ~18 ms ≈ **950 ms CPU/秒（单核打满）**，帧率被钉死在 4fps。3D 地形
   /树/水已由 `--flat-units`（3D 地形 + 2D 单位）**60 fps** 实证排除。详见 §3。
3. 服务端超大帧写失败**无日志、无统计、无断开原因**（静默断连，排障只能靠
   两侧探针）。
4. 渲染侧确认两处静态缺陷：`refresh_props_3d` 阴影批**逐字重复两份**；
   重烘不释放旧 Mesh/Image/StandardMaterial 资产（永久累积）。
5. dev profile 无 `opt-level`：debug 3D 档 250 ms/帧（release 同场景 140–222 ms），
   开发期体感失真，易把性能问题误判到渲染之外。

## 1. 实测环境与方法

- 机器：Windows 10 x64，Intel Arc 130T iGPU，Vulkan 后端，Bevy 0.19。
- 构建：isolated worktree `D:/code/GameCode/war3rs-bench`（基线 `a2c3194` +
  临时探针），独立 `--target-dir` 产出 release；debug 档为主仓开发构建。
- 服务端：`serve --map "testdata/DotA v6.83d.w3x" --game testdata/WarcraftIIIFrozenThrone
  --solo --addr 127.0.0.1:42270`（3871 条破坏物入世界）。
- 客户端：`watch --demo`，逻辑 1280×720，**DPR 2.0 → 实际渲染 2560×1440**。
- 采样：窗口标题 FPS（`{fps} fps ({ms} ms)`，0.5 s 节流）+ `WorkingSet64`；
  重连计数取客户端日志 / 服务端日志交叉核对。

## 2. P1：Destructables 全量册超帧限 → 重连风暴（已闭环）

### 2.1 机制链

1. 每连接入局/重连时，会话缓存被 `reset_outbox` 清空
   （[crates/w3server/src/session/outfeed.rs:59](../crates/w3server/src/session/outfeed.rs#L59)），
   破坏物册视为「未发」→ 整表下行一次
   （[crates/w3server/src/session/supplements.rs:18](../crates/w3server/src/session/supplements.rs#L18)）。
2. 编码格式 23 B/条（`w3proto` `Destructables`，tag 15）：DotA 6.83d 实测
   3871 条 = **89,036 B**（上限 8192 条 = 188,419 B；满载 5198 条 = 119,557 B，
   探针 `examples/destruct_size.rs`）。
3. `write_frame` 在**写出任何字节之前**拒绝 `payload.len() > MAX_FRAME`
   （[crates/w3net/src/frame.rs:7](../crates/w3net/src/frame.rs#L7)、
   [:29](../crates/w3net/src/frame.rs#L29)，`MAX_FRAME = 64 KiB`）。
4. 服务端 writer 任务只看到 `is_err()` → `break` + `shutdown`
   （[crates/w3net/src/server/conn.rs:83](../crates/w3net/src/server/conn.rs#L83)）
   ——**不记日志、不记统计**。
5. 客户端读到 EOF → 重连（`bridge` 退避 250 ms ×2，上限 4 s）；重连成功即
   `reset_outbox` 清缓存 → 再次整表下行 → 再次超限断连，闭环成风暴。

### 2.2 实证

| 观测 | 值 |
| --- | --- |
| 未打补丁 release 客户端重连 | 32 s 内 37 次 |
| 未打补丁 debug 客户端重连 | ~2 min 内 153 次 |
| 重连日志 attempt | 恒为「第 1 次」（attempt 随会话重置，可作风暴指纹） |
| 非 map（无破坏物）服务端对照 | 25 s 内 0 次重连 |
| 帧长探针（`MAX_FRAME=256 KiB`） | 服务端 `下行大帧 tag=15 89036 B → P9`；客户端 `大帧 89036 B tag=15` + `Destructables 到达：3871 条` |
| 同上窗口重连次数 | **0**（因果闭环） |
| 重连风暴期间窗口 FPS | 恒 60（渲染线程未被拖慢） |

### 2.3 影响面

所有含破坏物的真图局（DotA 必然命中；空图/纯脚本小图不触发）。「画面卡顿」
在真实对局里同时伴随单位冻结、位置跳变、操作响应丢失——用户侧最直观感受即
「卡」。

### 2.4 修复方向（未实施）

- 方案 A：提高 `MAX_FRAME`（≥ 256 KiB）。改动最小，但单帧大包会长时间占用
  写锁，且给未来更大的表留雷。
- 方案 B（推荐）：破坏物册**分片多帧**下发（带分片序号/末片标志），`MAX_FRAME`
  不动；配套回归测试：按 `DESTRUCTABLES_CAP` 上限构造条目，断言单帧 ≤ 上限或
  分片语义完整。
- 服务端写失败必须落日志 + `Stats` 计数（写超限/写错误分开），否则同类问题
  仍然只能靠双侧探针定位。

## 3. P2：release 3D 档 4–7 fps + 内存增长（已闭环）

### 3.1 实测数（2026-11-09）

| 配置 | 构建 | 稳态 | 工作集 |
| --- | --- | --- | --- |
| map + 3D 地形 + 3D 单位（全 3D） | release | **4.0–7.1 fps（140.8–250.0 ms）** | 4990 → 5263 MB（~8 s，≈34 MB/s） |
| 全 3D + 跳过破坏物应用（A/B） | release | 7.1 → 4.5 fps | 同量级（排除破坏物） |
| map + 3D 地形 + **2D 单位**（`--flat-units`） | release | **59.9–60.1 fps（16.7 ms），2 min 稳定** | 稳定（地形/树/水/影全在） |
| map + 2D（`--flat-units --flat-terrain`） | release | 59.9–60.1 fps | 2671 MB 稳定（6 s 内不涨） |
| map + 3D 地形 | debug | 4.0 fps（250 ms） | — |
| map + 2D | debug | 27.2 fps（36.8 ms） | — |
| 非 map + 2D | debug | 30.8 fps（32.5 ms） | — |

唯一变量 = 3D 单位层（models/impostor）。地形、树、水面、岸浪、圆影、HUD、
网络下发全部由 `--flat-units` 对照排除。

### 3.2 探针读数（决定性证据）

| 读面 | 60fps 阶段（加载/选人，可见实体 1–2） | 4fps 阶段（单位进视野，view 72 实体） |
| --- | --- | --- |
| `impostor` 未命中 | 0–3 次/s | **45–56 次/s** |
| `impostor` 光栅合计 | 0–64 ms/s | **948–977 ms/s** |
| 单次光栅 | 1.3 ms（简单模型） | **~18 ms（复杂模型）** |
| `sync_units_3d` 系统耗时 | 6.9–9.0 ms/s | **1185.7 ms/s** |
| `models::advance`（动画状态机） | 0.1 ms/s | **0.1 ms/s（排除）** |

帧账：250 ms/帧 ≈ 每帧 ~11 次未命中 × 18 ms ≈ 200 ms，加上 decal/血条等
≈ 250 ms → 4.0 fps。**光栅时间与帧时间同量级，是帧率上限本身。**

### 3.3 根因

3D 单位不是实时几何模型，而是 R3 的 impostor 方案（ART3D.md R3 行）：
**每（模型 × 动作 × 动画帧桶 × 朝向桶 × 影宽）用 CPU 软光栅渲染一张 256²
小图**，再作为 billboard 贴图上屏。问题出在这个内容寻址缓存的**键空间远大于
缓存容量**：

- 动画帧桶 `FRAME_BUCKET_MS = 50`（20Hz）× 朝向 16 桶——单个模型一个动作
  循环一秒就产生 **320 个键**；
- LRU `CACHE_CAP = 192`（[crates/w3render/src/scene/model/impostor.rs:111](../crates/w3render/src/scene/model/impostor.rs#L111)），
  连一个模型的完整循环都装不下 → 键被逐出后同帧循环内不复用，
  **绝大多数查键都未命中**；
- 每次未命中 = 完整 MDX 软光栅 256×256（实测 1.3–18 ms，随模型复杂度）
  + 256KB 贴图上传 + 新建 `StandardMaterial`；
- 每秒净增 ~50 个新键（不同模型/动作/朝向/帧桶去重后），× 18 ms ≈
  **0.95 s CPU/秒**：单核打满，帧率被钉在 4 fps。
- **自锁**：帧率越低，每帧要补的新姿态越集中，光栅越慢，帧率更低。

为什么之前容易误判：加载/选人期视野内只有 1–2 个稳定实体，miss≈0、60fps
（本次探针在加载期同样读到 miss=0）；单位一进视野（对局开始），miss 立即
跳到 ~50/s。§2 的「风暴期间 FPS 恒 60」也不矛盾——那是渲染线程没被拖慢的
2D 表现。

**附带泄漏**：`billboard_mats` 以（图片句柄, 染色档）为键，只增不减
（实测 10 秒内 2083 → 3905），LRU 逐出并释放图片后材质仍留在表内 →
内存持续增长（§3.1 的 ~34 MB/s 与其同源，另含每键一次 256KB 图上传播散）。

### 3.4 修复方向（未实施）

1. **压键空间（止血，最小改动）**：帧桶 50 → 100/150 ms、朝向 16 → 8；若让
   同型号单位共享全局动画相位，键数再降一个量级（代价是同步动画观感）。
2. **分级缓存**：单张缓存 256 KB（host）+ 同尺寸 GPU 图，直接抬到 4096 就是
   ~1 GB，不可行；应按模型分组计容，或改 GPU 图集。
3. **帧预算 + 渐进更新**：每帧最多光栅 N ms，未就绪的键沿用最近缓存帧——
   帧率不再坍塌为 4 fps，动画渐进追帧。
4. **根治**：GPU 直接绘制 MDX（共享贴图/材质，Bevy 3D 管线），彻底去掉
   运行时 CPU 光栅与逐键贴图上传；impostor 仅保留为远景降级档。
5. 附带修 `billboard_mats` 与图片同寿命释放（§5 P4 同族）。

## 4. P3：服务端超大帧写失败静默（已确认）

`write_frame` 返回 `InvalidData` 后 writer 任务直接 `break` 并 `shutdown`，
读循环随后以正常关闭语义结束（[crates/w3net/src/server/conn.rs:83](../crates/w3net/src/server/conn.rs#L83)）。
现状：无日志、无 `Stats` 计数、无 disconnect reason 上报——本次风暴在客户端侧
看起来只是普通 EOF，靠临时探针才定位到服务端。修复方向见 §2.4 第三条。

## 5. P4：`refresh_props_3d` 静态缺陷（已确认）

文件：[crates/w3render/src/app/terrain3d/frame.rs:153](../crates/w3render/src/app/terrain3d/frame.rs#L153)

1. **阴影批重复 spawn**：`if let Some(tex) = &rt.shadow { ... }` 整块代码
   **逐字出现两份**（约 153–191 行），每次重烘 spawn 两组完全相同的阴影网格
   ——白付一份 draw call 与显存。
2. **重烘不释放旧资产**：重烘时 despawn `PropBaked` 实体，但旧
   `Mesh`/`Image`/`StandardMaterial` 句柄从未移除，`Assets` 只增不减；树死亡
   /出生每触发一次签名变化就累积一份。
3. 注意：本次实测中该路径只触发 1 次，**不是 4–7 fps 主因**，但会放大内存
   增长（与 §3.3-4 相互印证）。

## 6. P5：solo 驱动 sink 满（待确认）

新起 `--solo` 服务端、**无任何外部客户端**时，日志已出现
`[srv-probe] sink 满，丢帧 tag=8/17 → P0..P8`。疑点为 solo 驱动器建了连接
但不排水，导致服务端对 bot 座持续丢帧、`lagged_frames` 被污染。若属实，
会影响浸泡/容量口径的丢帧统计（`capacity-and-performance.md` §2 批三的
lagged 0.04% 参照需重新核对 solo 驱动路径）。待确认：solo 驱动是否走真实
socket sink、是否应只走进程内 Match。

## 7. 修复建议与优先级（全部未实施）

| 优先级 | 项 | 理由 |
| --- | --- | --- |
| P0 | §2 帧限：破坏物册分片 + 回归测试 | 阻断所有真图局，重连风暴 = 用户实感「卡」 |
| P0/P1 | §3 impostor 键空间 / 缓存与帧预算修复；根治走 GPU 直绘 MDX | 「可玩」口径含地形（ADR-0016），4–7 fps 不可玩 |
| P1 | §4 服务端写失败日志 + 统计 | 静默断连让同类问题无法自证 |
| P2 | §5 阴影批去重 + 重烘释放旧资产 | 内存放大，改动局部 |
| P2 | `[profile.dev] opt-level = 1`（或 2） | 开发构建 250 ms/帧会使体感与判定失真 |
| P3 | §6 solo sink 丢帧口径确认 | 影响容量报告可信度 |

## 8. 探针清单与复现（本报告证据来源，均为临时件，未入主仓）

- `w3net/frame.rs`：`MAX_FRAME` 临时提到 256 KiB（仅诊断副本）。
- `w3net/client.rs`：读帧失败/解码失败打印原因；>32 KiB 大帧打印 tag/长度。
- `w3net/server/sim.rs` `deliver`：>16 KiB 下行大帧、sink 满丢帧打印。
- `w3server/session/supplements.rs`：破坏物整表排队打印。
- `w3proto/view.rs`：`Destructables` 到达条数；`W3PROBE_NO_DESTRUCT=1` 跳过应用。
- `w3render/app/terrain3d/frame.rs`：重烘签名/实例数/死亡条目打印。
- `w3render/app/models.rs`：impostor 每秒 miss/光栅耗时/缓存与句柄规模；
  `W3PROBE_NO_IMPOSTOR=1` 关 impostor 渲染的 A/B 开关。
- `w3render/app/terrain3d/units.rs`：`sync_units_3d` 每秒系统耗时与材质表规模。
- `w3render/app/sync.rs`：`models::advance` 每秒耗时。
- `w3render/app/fps.rs`：标题 FPS 同时写日志（离屏采样用）。
- `w3proto/examples/destruct_size.rs`：按条目数编码并打印帧长（3871/5198/8192
  → 89,036/119,557/188,419 B）。

复现基本命令：

```bash
# 服务端（release）
w3cli serve --map "testdata/DotA v6.83d.w3x" --game testdata/WarcraftIIIFrozenThrone \
            --solo --addr 127.0.0.1:42270
# 3D 客户端
w3cli watch --map "testdata/DotA v6.83d.w3x" --art testdata/WarcraftIIIFrozenThrone \
            --demo --addr 127.0.0.1:42270 --width 1280 --height 720
# 2D 对照：追加 --flat-units --flat-terrain
```

## 9. 未决问题

- ~~修复路线选型~~ **已定案（2026-11-09）**：原版渲染管线经 REA 定点逆向坐实
  （D3D9 固定管线、字符串键资产注册表、geoset 几何缓存、材质共享两级；
  Q7-c 状态层另取到混合/alpha 测试的精确常量表），
  见 [ADR-0019](adr/0019-mdx-render-pipeline-evidence.md)；开发基线同步升为
  [CLIENT_RENDER_PARITY.md](CLIENT_RENDER_PARITY.md) v3。**结论：impostor 的
  偏离不是参数问题——它缓存像素，原版缓存几何，键空间必然爆炸**；止血（压键
  空间/帧预算）与根治（GPU 直绘 MDX）并行，但止血不得记作路线达成。
  另修正：§3.2 的 `sync_units_3d` 1185 ms/s 中约 950 ms 是内部 `impostor_for`
  软光栅，despawn/respawn 非主因（PARITY v3 §3）。
- 内存增长已定位到 `billboard_mats` 只增不减 + impostor 图上传播散，但两类
  各自的量级尚未分账。
- solo 驱动 sink 满是否为真实缺陷（§6）。
- 帧限修复采用 A（抬上限）还是 B（分片）需按分片实现成本决策，建议 B。
