# SELREFRESH-W 选圈逐帧位置/恒高刷新（2026-12-08）

## 目标

把 CUnit 每帧选圈刷新站 `FUN_6f637730` 的写入接到既有选圈槽（`SelectionCirclePool` 关联槽 → 0xa0 叠层槽）：逐帧位置无条件写；`unit+0x4c==0` 时按可走旗写恒高（可走→GEAR `ImageWalkableZOffset`、不可走→0），接管时保留恒高只写位置。纯消费：零新 REA job、零 War3.exe 启动/attach、零视觉推断。开工 HEAD＝3768c1bf（以实际 HEAD 为准）。

## 证据

- E-0264 增补二 Q2（`ImageWalkableZOffset` 生效链）、增补三 B（`FUN_6f637730` 全形）、增补四 D（`vt+0xe0=FUN_6f666ce0` 槽位勘误＋可走旗 `(unit+0x280>>1)&1`／pos `unit+0x284..0x28c`＋`unit+0x4c`＝脉冲恒高接管旗）。
- E-0313 增补 B／S8（setter 族位义：`FUN_6f73c7e0` SetImageConstantHeight、`FUN_6f73c910` 位置、薄壳 `FUN_6f76f520/540`、解析 `FUN_6f771060`）。
- E-0300 增补（SPLAT-EV）A 节（建站 0xb／索引体／位置 setter 脏位 8）。
- 本班字节复核（Game.dll sha256 `e04d1716…`，VA→raw＝VA−0x6f000c00）：

| 站 | 字节事实 |
|---|---|
| `FUN_6f637730` | 双柄 `+0x44/+0x48` 均 −1→退；`vt+0xe0(this,&pos12,[1],[-1],&flag)`→EDX=flag；flag≠0→GEAR 取 zOff、否则 xmm0=0；对每柄≠−1：`[this+0x4c]==0`→`FUN_6f76f520(ECX=柄,EDX=flag,栈=zOff)`；随后无条件 `FUN_6f76f540(ECX=柄,EDX=&pos)`（`0x6f6377c1/c7`、`0x6f6377ed/f3`） |
| `FUN_6f76f520` | shell：`[ebp+8]`=值、EDX=旗 spill→`FUN_6f771060(柄,旗,值)`→`FUN_6f73c7e0` |
| `FUN_6f73c7e0` | 旗≠0→`or [槽+4],0x10`；==0→`and ~0x10`；值→`[槽+8]`；无条件 `or [槽+4],8` |
| `FUN_6f76f540` | shell：`FUN_6f771060`→`FUN_6f73c910` |
| `FUN_6f73c910` | vec3→`[槽+0xc/+0x10/+0x14]`（movq+dword）；`or [槽+4],8` |

## 契约（产品映射）

- `FallbackRegistry::set_constant_height(idx, flag, value)`＝`FUN_6f73c7e0`：bit4 置/清、`const_height=value`、`|SLOT_MARKED`；槽空 `false`。
- `FallbackRegistry::set_position(idx, pos)`＝`FUN_6f73c910`：`pos` 覆盖、`|SLOT_MARKED`；槽空 `false`。
- `SelectionCirclePool::refresh_frame(&mut self, registry, config, unit, &FrameRefreshInput) -> Option<FrameRefresh>`＝`FUN_6f637730`：
  - 输入＝`FrameRefreshInput { walkable, pos, pulse_takeover_4c }`（显式输入：产品无 unit 内存活源）；
  - 无关联＝`None`（双柄 −1 门）；悬空关联（槽已移除）→摘关联返 `None`（引擎直址 OOB 边界面不镜像）；
  - `z_off = walkable ? config.image_walkable_z_offset : 0.0`；
  - `pulse_takeover_4c==false` → `set_constant_height(idx, walkable, z_off)`；接管 → 不写（恒高与 bit4 保留）；
  - 恒高分支后无条件 `set_position(idx, pos)`。
- 3.0 顶点抬升与贴地偏移分离：恒高只进 `slot.const_height`；class 1 的 `Z_TABLE[1]=3.0` 由 `vertex_fill::fill` 既有支另加，刷新核不合并。
- 单关联槽＝`unit+0x48` 生命周期柄镜像；引擎同帧还刷 `unit+0x44` 本地方柄（第二原版句柄）→ 产品无独立槽，登记缺口。

## 验收输入/预期（全自字节钉）

- V1 可走：建圈后 `refresh_frame(walkable=true,pos=[10,10,50],no takeover)` → bit4 置、`const_height=15.0`、pos 写、`|8`；`walk::refresh` 后 `z = 50+15+3.0 = 68.0`（class 1）。
- V2 不可走：`walkable=false` → bit4 清、`const_height=0.0`、pos 写；填充 `z = pos.z+0+3.0`。
- V3 脉冲接管：先可走写（bit4=1、15.0）→ `pulse_takeover_4c=true, walkable=false, pos 新值` → bit4/恒高保持 15.0，pos 更新、`|8`（填充 `z=新 z+15+3`）。
- V4 逐帧位移＋脏位消费：连两帧不同 pos → fill 位置随 pos 变；bit3 被 `walk::refresh` 消费清 0（`FN_WALKER` 站序）。
- V5 无效槽：未关联 `None`；释放后悬空关联刷新 → `None`＋关联摘除。
- 同域回归：显隐句柄保留（`pool_selvis_v1_v2_v3_lifecycle`）与释放复用（`pool_submit_lifecycle…`）原测不动照绿。

## 实现范围

- `crates/war3/src/render/terrain_cliff_fallback.rs`：新锚 `FN_CONST_HEIGHT_SETTER/FN_CONST_HEIGHT_SHELL/FN_POSITION_SHELL/FN_HANDLE_RESOLVE`＋两 setter 方法＋锚测试增补。
- `crates/war3/src/render/selection_circle/pool.rs`：新锚 `FN_PER_FRAME_REFRESH/FN_WALK_QUERY`、`FrameRefreshInput/FrameRefresh`、`refresh_frame`；模块头证据表＋未决边界改记。
- `crates/war3/src/render/selection_circle.rs`：模块头未闭边界第 2 条改记（已接刷新核；`FUN_6f66ea60` 勘误）。
- `crates/war3/tests/selection_circle_e0264.rs`：V1–V5 定向测试。
- 文档：`docs/evidence/e0264.md` 消费注记七、EVIDENCE E-0264 行 token、TRACKS/world-render 台账。

## 未决项（登记，不造占位）

1. `unit+0x44` 第二句柄（本地方）产品无独立槽——单关联槽只镜像 `+0x48` 生命周期柄。
2. `vt+0xe0`／`unit+0x4c` 数据源无产品活源——显式输入；宿主窗口接线与验收向量见本档。
3. `unit+0x4c` 清零站归属沿留（增补四 G.R1）。
4. GEAR 偏好双域现值运行期沿留（config 只承载 Profile 文档源）。
5. `.mmp` 无关；屏上发射／帧宿主／input picking／单位创建归他窗。

## 验证结果

- 定向（隔离 `CARGO_TARGET_DIR=.local/selrefresh-20261208/target`，主目录共享 target 被他窗链接占用 LNK1104）：
  - `cargo test -p war3 --features render --test selection_circle_e0264` → **12 passed; 0 failed**（新三测 `pool_refresh_frame_walkable_flag_and_offset`／`pool_refresh_frame_takeover_and_dirty_consumption`／`pool_refresh_frame_invalid_and_dangling`＋既有生命周期/SELVIS/语料 9 测）。
  - `--test render_splat_w_e0300` → 18 passed；`--test render_frame3d` → 11 passed。
  - `cargo test -p war3 --features render --lib terrain_cliff_fallback` → 4 passed。
  - `cargo check -p war3 --features render --lib` → EXIT=0（21 warning，全为他窗在途件既有面）。
- 过程中修正：V4b 断言由 `pos.z` 预期改为 `0+3.0`——`vertex_fill::fill` 非恒高支读采样角高，`pos.z` 仅恒高支参与（按证据体定谳，测试随证）；`terrain_cliff_fallback.rs`／`selection_circle.rs` 曾被他具整档转 CRLF，已按 HEAD 还原纯 LF（CRLF 0）；rustfmt 仅格式化本窗测试件，`index_body.rs` 存在他窗既存 import 序偏差未触碰。
- **全量未跑（多窗口令）**。
