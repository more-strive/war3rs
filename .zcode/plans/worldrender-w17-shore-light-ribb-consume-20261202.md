# W17-W 纯消费写码窗：岸波 MDX 精灵呈现链 ＋ `CGxuLight` 8 槽选灯容器 ＋ `RIBB` 丝带发射/绘制核（worldrender w44⑯，2026-12-02）

## 1. 任务目标与基线

- **轨道**：世界渲染与模型资产（`worldrender` w44⑯，纯消费写码窗）。
- **消费证据**：
  - `E-0300` 增补十三 A–G 节（`docs/evidence/e0300.md`）——岸波 MDX 精灵呈现链 `FUN_6f718780`→`6f731b10`→`6f715110`→`6f713c20`→`6f139190`；
  - `E-0235` 增补·W16 事实㊶–㊸（`docs/evidence/e0235.md`）——`CGxuLight` 容器/挂入站（`6f0cb500/6f0cb5a0/6f0cc190`）与 8 槽选灯（`6f0cc650`）＋块级提交（`6f73a830`）＋`RIBB` 丝带真身（`19b0e0/19c520/19ae90/19bc20/1396d0`）；
  - 权威摘要：`evidence/summaries/e0300-w16-shore-ribb-static.txt`（sha256 `785c1c1728066e337be48a1a2fe1dcb48464cce9e370df4c950c74311afb1d7b`，`PASS=123 / FAIL=0`）与探针 `evidence/parsers/e0300_w16_shore_ribb_probe.py`。
- **开工基线**：
  - `HEAD == origin/main == 38037ae0a16e982e11881ec09d9685e3aacc14ab`（W16 已在 `e67c8de9` / `881b9ae8` / `017bd5a3` 合入）。
  - 目标二进制哈希实测吻合：
    - `War3.exe`: `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
    - `Game.dll`: `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **纪律边界**：
  - 零 REA job、零 War3.exe 启动/attach、零视觉模型/截图观感推断；
  - 独占 `crates/war3/src/render/` 与新测试套件 `crates/war3/tests/render_shore_light_ribb_w17.rs`；
  - 严禁触碰 `world_runtime/`、`script_runtime/`、`menuflow/`、`glue/`、`fdf/`、`prefs/`、`harness/`、`battle-parity-ledger.md`、`menu-parity-ledger.md`；工作树未追踪文件 `.zcode/plans/campaign-scroll-ev-20261202.md` 为他窗在途，不碰。

## 2. 证据契约与验收输入/预期（先契约后落码）

### Q1 岸波 MDX 精灵条目与五类渲染树队列（`render/terrain_water_geom/shore_sprite.rs`）

- **条目与槽链（`FUN_6f718780` → `FUN_6f731b10`）**：
  - `0x14` 字节条目 `{sprite_id: u32, x: f32, y: f32, z: f32, h: f32}`；追加容器头 `{cap, used, grow}`，扩容按粒度向上取整，返回前清 `+4/+8/+0xc` 零再写条目；
  - 模型名空串跳过，非空名仅作失败日志（`WESTRING_ERROR_NOFILE @0x6fa594d0`），精灵实例创建（`6f12a3c0(NULL)`）走默认模型 `0x6fb66e34`；
  - 装序列回调 `6f12fa50(sprite, 0x6f743c40)`，播完回重播 `"stand"`（`0x6f95b1a4`）。
- **逐帧推进（`FUN_6f715110`）**：
  - `steps = trunc(dt * 1000.0)` 毫秒整数步；
  - 动画树 `6f12ef70(sprite, steps)`：先步进模型动画（`6f77a360` 抽象回调），返 `false` 立即早退 `false`（未完成）；再检 `+0x94` `bit4 (0x10)`，未置则直接返 `true`；置位后递归子节点（`0xc` 步＋可见字节）并触发激活事件条目（`0x24` 步）；
  - 网格采样 `6f7231a0(x, y)`：`t = (w - w0) * (1/128) + 0.5`，经 `65536.0` 定点半值取偶 `k = bits(65536.0 + |t|) - bits(65536.0)`、`c = (k & 0x7FFF) >> 7`（负号还原）；无符号比较 `cx > cols || cy > rows` 返 `-1`；否则返 `table[(cols+1)*cy + cx] & 0x3FFFF`；
  - 高度解码：`0.25 * ((v >> 9) & 0x3FFF) - 2048.0 + water_h + extra_h + 0.1`（与 `f32::from_bits((v & 0x7ffe00) | 0x45800000) - 6144.0 + water_h + extra_h + 0.1` 逐位等价），写 `entry.z`；
  - 变换写入口 `6f12f270`：承载 `{sprite_id, position, scale: entry.h, dir: [0,0,1], unit_scale: 1.0, unknown_scalar_a4, unknown_scalar_a5}`，两未知标量（入 `6f12e120`）标注待桥复核边界不猜。
- **五类渲染树队列（`FUN_6f713c20` → `FUN_6f139190` → `FUN_6f137af0`）**：
  - `6f713c20` 经 `6f721d60` 守卫，双层循环槽→`0x14` 条目逐条入 `6f139190`；
  - `6f139190` 先发 pass 0（`Main`, `6f1375c0`），再判 `bit4 (0x10)` 后依次发 pass 1（`0x68`, `6f137540`）→ pass 2（`0x4`, `6f1374c0`）→ pass 3（`0x164` RIBB, `6f137790`）→ pass 4（`0x24` 事件, `6f137460`），再递归子节点；
  - 统一经 `6f137af0` 按距观察点距离平方 `dist_sq` 排入渲染队列（`0x18` 条目 `{category, dist_sq, object_id}`）。
- **验收预期**：
  - W16 12 例真字节 `FUN_6f7231a0` 采样逐例精确匹配（含 `1.9992→2`、`1.5→1`、越界 `-1`）；
  - 高度解码两写法逐位相等且命中 `0.1` 抬升与双水位项；
  - 动画树早退 0 视为未完成、`bit4` 关闭跳过子树与 pass 1–4；
  - 五类渲染队列顺序为 `0 → 1 → 2 → 3 → 4 → 子节点`，且 `dist_sq` 按观察点距离平方排序正确。

### Q2 `CGxuLight` 8 槽选灯容器与块级提交（`render/scene_lights.rs`）

- **容器与追加（`FUN_6f0cb500` / `6f0cb5a0` / `6f0cc190`）**：
  - 基构造 `6f0cb500`：头 `{cap, grow}`，对象 `{vfptr=0x6f95d4a4, data, grow(+0x14), cap(+0x18), used(+0x1c)=0}`；
  - 派生构造 `6f0cb5a0`：设 `vfptr=0x6f95d4ac` 并 `6f0cc190(NULL, 1)` 种 1 个零槽；
  - 追加 `6f0cc190(valuePtr, n)`：`n==0` 短路返 `true` 不动 `used`；`used+n>cap` 按 `max(grow, used+n-cap)` 扩容；`valuePtr` 非空时把 `*valuePtr` **重复填 n 份**。
- **选灯与块级提交（`FUN_6f0cc650` / `FUN_6f73a830`）**：
  - 格键 `ix = trunc((x + bias) * inv_scale)`、`iy` 同式、`key = (iy << 16) | (ix & 0xffff)`、桶 `key % 8191`；
  - 衰减 `div = r² * A + r * B + 1.0`，`score = intensity / div + base`（`!atten_gate` 时恒强度 `intensity + base`；方向光 `[0,0,1]` / 禁用跳过）；
  - 堆取前 `min(req, max_lights - 1)`（硬限 8），上传前 N 槽（`6f0e3410`）并**强制补零至 8 槽**（`6f0e33f0`）；
  - 脏标记＋最近格键命中时短路；格表缓存同帧命中复用选中灯集；
  - 块级提交 `6f73a830` 固定以 `req = 8` 提交块中心，与 RIBB 解耦（勘正旧注记）。
- **验收预期**：
  - `6f0cc190` 对拍 W16 真字节 4 项（`ret=1`、`used=5`、`[0xAAAA, 0xBBBB, 0x11223344×3, 0×3]`、`n=0` 短路 `used=2`）；
  - 派生构造种 1 零槽、扩容粒度 `max(grow, need)`；
  - 8 槽选灯：衰减排序、上限 `min(req, max_lights - 1)`、补零至 8 槽、同格脏标记短路与换格重算、`6f73a830` 入口；既有 `scene_lights_e0235` 全保持绿。

### Q3 `RIBB` 丝带发射/绘制核（`render/ribbon.rs`）

- **对象与配置（`0x164` POD，无虚表；`FUN_6f19b0e0`）**：
  - 段数 `n = ceil(length / seg_len)`、`time_step = 1/n`、`dv/du` 及倒数 `inv_dv/inv_du`、颜色 dword `+0x128`（alpha `+0x12b`）、宽度缺省 `10.0f`（`0x41200000`，`+0x158/+0x15c`）、脏位 `|= 3`（`+0x150`）。
- **逐帧（`FUN_6f19c520`）与发射（`FUN_6f19ae90`）**：
  - `dt = max((now - last) / 1000.0, 0.0)`；`dt >= lifetime` 触发环形复位（转存历史位姿、`head=tail=0`、`emit_acc=0`）；
  - 否则经 `6f19ad00` 弹出过期段；脏位 `& 3 != 0` 且可见时 `emit = length * dt + acc`，`emit >= 1.0` 时发射 `ceil(emit - 1.0) + 1` 段并回写小数余量；
  - `19ae90` 计算 `dir = cur - prev`、`speed = |dir|`，以抽象基向量×两宽标量产出四角（`+0xbc/+0xc8/+0xd4/+0xe0`）；基向量语义（right/up vs camera basis）留待桥复核注记不猜。
- **绘制（`FUN_6f19bc20`）与场景入口（`0x6f1396d0`）**：
  - 无段（`head == tail`）早退 `None`（原版返 0）；
  - 格式 `(0, 3)`（`6f0e38e0(0)`/`6f0e38d0(3)`）、顶点步长 `0x14`（`6f0e35b0`）、u16 索引环 `2n + 2`（`6f0e3550`，mode 4 `GL_TRIANGLE_STRIP`）、逐段 `+0x100` 步长 `0x18` 送色 `+0x128` 与 alpha `(+0x12b) << 24`（`6f0e3710`/`6f0e34b0`）、尾 `6f0e3640`/`6f0e3670` 提交；
  - 接入渲染树第 3 类 pass（`RenderQueueCategory::Pass3Ribbon`）。
- **验收预期**：
  - 配置参数与默认值 `10.0f`、脏位 3；
  - 寿命到期环复位、过期段弹出、`emit = len*dt + acc` 与 `ceil(emit-1)+1` 余量回写；
  - 发射四角与方向/速度；
  - 无段早退、有 n 段时 strip 顶点数/u16 索引数恒为 `2n + 2`、步长 `0x14`、alpha 位移 `<< 24`、设备调用边界序闭合。

## 3. 未决项（沿留，不猜）

- `FUN_6f77a360` 模型动画步进内部实现（待桥复核，消费侧抽象为动画步进回调）；
- `FUN_6f12e120` 基矩阵两标量 `a4/a5` 物理语义（待桥复核，原样透传）；
- `FUN_6f19ae90` 基向量具体空间归属（right/up vs camera basis，待桥复核，抽象为 `RibbonBasis`）；
- `FUN_6f83b730` MDX `RIBB` 块字段→`0x164` 对象偏移映射（待资产读体窗，消费侧由 `RibbonConfig` 显式供给）；
- `GEOSET_UNSUPPORTED` 8 项中与本窗均无新增可销项，保持 8 项并同步 `terrain_geoset.rs` / `terrain_water_geom.rs` 注释中「岸波 MDX 精灵呈现面已落」的边界说明。

## 4. 实现范围

- 新增：`crates/war3/src/render/terrain_water_geom/shore_sprite.rs`
- 新增：`crates/war3/src/render/ribbon.rs`
- 更新：`crates/war3/src/render/terrain_water_geom.rs`（接入并再导出 `shore_sprite`）
- 更新：`crates/war3/src/render/scene_lights.rs`（补齐 `CGxuLight` 容器/追加/完整 8 槽选灯/块级提交）
- 更新：`crates/war3/src/render/mod.rs`（声明 `pub mod ribbon;` 与注记更新，保持纯 CRLF）
- 更新：`crates/war3/src/render/terrain_geoset.rs`（同步岸波精灵说明，保持 `GEOSET_UNSUPPORTED` 8 项）
- 新增：`crates/war3/tests/render_shore_light_ribb_w17.rs`
- 文档同步：`docs/evidence/e0300.md`、`docs/evidence/e0235.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/worldrender-parity-ledger.md`。

## 5. 验证结果

- 口径：**聚焦口径，全量未跑**（遵循 `war3rs-verification-scope-focused`）。
- 验证环境：主工作区当前有并发窗口在途改动（`world_runtime/cache_hashtable/` `E0119` 与 `menuflow/mouse.rs` `E0609`），按多窗协作纪律不碰他窗文件；基于 `HEAD=83c58f6d` 构造干净隔离树（仅叠入 W17 13 个文件 + Junction 挂载只读 `testdata` + 独立 `CARGO_TARGET_DIR`，验证完即拆 Junction 并删除隔离目录）。
- 实测命令与输出：
  1. `rustfmt --edition 2021 --check`（W17 全部新增/叶文件：`ribbon.rs`、`scene_lights.rs`、`terrain_geoset.rs`、`terrain_water_geom.rs`、`terrain_water_geom/shore_sprite.rs`、`render_shore_light_ribb_w17.rs`）：**EXIT=0**；`render/mod.rs` 仅增改 3 行并保持纯 CRLF（306 行）。
  2. `cargo check --workspace --all-targets`（隔离树）：**EXIT=0**（W17 触及文件 0 warnings）。
  3. `cargo test -p war3 --lib -- render::terrain_water_geom:: render::scene_lights:: render::ribbon::`（隔离树）：**10 passed; 0 failed; 0 ignored**。
  4. 7 组聚焦集成测试套件（隔离树，合计 **47 passed; 0 failed; 0 ignored**）：
     - `render_shore_light_ribb_w17`：5 passed / 0 failed
     - `scene_lights_e0235`：3 passed / 0 failed
     - `render_terrain_water_e0300`：7 passed / 0 failed
     - `render_terrain_w13_e0300`：7 passed / 0 failed
     - `render_terrain_cliff_shadow`：16 passed / 0 failed
     - `render_terrain_cliff_stategl`：4 passed / 0 failed
     - `evidence_index_format`：5 passed / 0 failed
- 附注：在 `git archive` 隔离树中发现 Windows `core.autocrlf` 会将 `e0300-w16-shore-ribb-static.txt` 转成 CRLF，已将 `w16_summary_sha256_and_pass_count_pinned` 调整为先归一化 `\r\n -> \n` 再比对仓库 LF 登记哈希 `785c1c17…`，跨平台检出一致通过。
