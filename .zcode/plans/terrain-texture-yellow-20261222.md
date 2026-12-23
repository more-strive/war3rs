# 山峰与沟壑贴图仍发黄（2026-12-22；2026-12-23 续查）

## 目标

核查「地形悬崖贴图发黄」的资源映射、BLP 分量顺序、材质绑定、逐块光源供给与 GPU 消费证据链；只有证据闭合的条目才允许最小落码，未闭环项保持地形渲染行为不变并登记阻塞。

## 证据与输入（原始资源与 REA）

- 目标 `War3.exe` SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；`Game.dll` SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；`Storm.dll` SHA-256 `f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`。
- 本轮 REA job：`evidence/jobs/job-e0304-scene-light-terrain-chain.json`；原始输出：`evidence/raw/out-20261222095436-e0304-scene-light-terrain-chain-bho5.json`，SHA-256 `8B796AC1ECD314116B1B50CDC6A4D3ED71EE498E1BB5FC206E7B66C6F18EA75D`。解析 `content[].text` JSON 与 `normalized_result`：6/6 反编译成功，xref 三项有结果。
- 新反编译（`.local/e0304_job_pseudo.txt` 临时转录）：`FUN_6f0cc450` 建 `CGxuLight`（+0x28 初值 +inf）；`FUN_6f13d9c0` 写 LITE 灯色/强度/环境域；`FUN_6f77f2d0` 更新灯可见度/世界位置；`FUN_6f73a830(vc)` 取块中心后调 `FUN_6f0cc650`；`FUN_6f737860` 与 `FUN_6f7370a0` 均在绘制条目/悬崖主体前先 `FUN_6f73a830`。
- E-0130 已记录：DotA `w3i +0x444=0x43('C')`；`War3x.mpq` 块 475 为 `C.mpq`（offset 41936086、len 2302821、flags 0x80000000，sha256 `766eeb06…`）。本轮从原始嵌套卷数据独立复读：
  - `ReplaceableTextures\Cliff\Cliff0.blp` sha256 `aa0eef267f94241cb99aa07a959afde8606ad6aec7b6874dc07bd94ae95f9a8a`（67216 B），`Cliff1.blp` sha256 `92d71cade17d86bf653291d8bca3d6071a63702f8da4fbdd595efe45fc17a08a`（71170 B）。
  - 两者均为 BLP1 `kind=0`（JPEG 路）、256×256、`tag=5`、`alpha_depth=0`、4 分量、无 Adobe APP14；raw JPEG 分量均值 `Cliff0=(B 44.70,G 49.76,R 34.58,A 255.0)`、`Cliff1=(B 28.08,G 47.86,R 16.44,A 255.0)`。
  - 按 E-0305 映射（JPEG 库输出 `c=255−raw`，`R=255−c2`、`G=255−c1`、`B=255−c0`、`A=255−c3`）得到 RGBA 均值 `(34.6,49.8,44.7,255)`、`(16.4,47.9,28.1,255)`，为暗绿系；与 C.mpq 既有均值 `(34,49,44)/(16,47,28)` 一致，与旧 war3.mpq 同名件均值 `(134,97,61)/(70,114,45)`（棕黄）显著不同。
  - 经 `AssetFlow::open_terrain(root, Some(b'C'))` → `decode_blp_bytes(0)` → `rgba8_payload(0)` 的固定 RGBA 哈希：`Cliff0=78582602ad624ad15a536b12a5247930b678f686a4bb90b48c1ff1f73369b554`，`Cliff1=299c166fdfc6796d5d40aca04bcb084a83a29c785da97b2882a6b9bfe8f01ebd`（与 `e955c9cf3` 已落码断言一致）；alpha 通道恒 255（E-0305 alpha_depth=0 行为）。
- 既有 E-0300：`CliffTypes.slk` 的 `combo_path = texDir\texFile.blp`，`replaceable_id==0xb` 替换槽纹理；`FUN_6f737860` 地面条目绘制 fmt `{首 0/后续 2}`；`FUN_6f736c20` 悬崖组纹理 fmt=2；过渡/悬崖/水面绘制把位置、法线、UV 交给 `FUN_6f0e35b0`/`FUN_6f705090`；`FUN_6f737500` 投影 pass record=0 ⇒ 采用基态 `0x7f`（bit0 GL_LIGHTING on）。E-0304 增补四进一步确证基态光照与设备灯环：`GL_LIGHT_MODEL_AMBIENT` 恒黑、材质 A&D/EMISSION 语义、每灯 `GL_AMBIENT/DIFFUSE` 与二次衰减 0.0005。
- E-0304 ③/㉓（v5 勘正，较 E-0235 W16 旧读数为准）：选灯 `FUN_6f0cc650` 的 `cap=min(ecx,[0x6fb6653c])`；堆为 1 基、下标 0 为占位槽，稳态上传 `n=min(cap, 入堆灯数 k)`；点光（`+4≠0`）位置恰为 `(0,0,1)` 时跳过；方向光（`+4==0`）权重 `intensity+base` 且类型 0 优先；点光权重 `intensity/(1+d·a+d²·b)+base`；上传前 n 槽整灯，其余槽 `FUN_6f0e33f0` 补零至 8 槽。运行期主菜单读数（E-0304 ㉘）独立验证 5 盏点光全上传、八槽 5 使能+3 禁用。

## 候选根因判别

1. **贴图资源来源错误（已闭）**：旧通用四档解析取到 war3.mpq 的棕黄 `Cliff0/Cliff1`；`e955c9cf3` 按地图地形字母挂载嵌套 `C.mpq` 后得到暗绿 C 版，固定解码哈希与原始 C.mpq 数据一致。这是用户所见「发黄」的资源侧根因，且改动已在 HEAD。
2. **BLP 通道/alpha 解释错误（排除）**：4 分量无 APP14、tag=5、alpha_depth=0；原始第 4 分量恒 255，按 E-0305 通道映射后为暗绿而非发黄；无需改 `blp` 解码或通道顺序。
3. **地形材质绑定/混合错误（无证据支持）**：`CliffTypes.slk` 路径组合、replaceable 替换与 fmt0/2 混合态由 E-0300/E-0305 闭合；C.mpq 解码后哈希即暗绿，材质绑定不是发黄原因。alpha 阈值按 `ALPHAREF[2]=4`（4/255）与 `SRC_ALPHA/ONE_MINUS_SRC_ALPHA` 由既有证据锁定。
4. **地形光照/法线 GPU 消费缺失（确认缺口，但发黄色偏归因未闭）**：`terrain_geoset_gpu.rs` 顶点流收到法线但 shader 仅取 pos+uv，未消费法线或灯光；原版逐块先提交灯再绘制。缺光照会影响明暗，但当前未有真实关卡灯表值/运行期灯色读数，也不能证明它会将 C 版暗绿贴图变成黄色；该实现仍阻塞。
5. **发现实现与原版证据冲突（证据已闭，可最小修复）**：`crates/war3/src/render/scene_lights.rs` 仍按旧读数 `min(req, max_lights-1)`、把 `pos==(0,0,1)` 一律当「方向光」跳过（连 `atten_gate==false` 的方向光也跳过），且 `max_lights` 默认构造注记仍用 9 对应 8；与 E-0304 ③/㉓ v5 直接冲突。方向光权重/堆优先级已在 E-0235 事实㊹/㊻ 与 E-0304 ㉓ 闭合，按规则对齐为稳定状态（不改地形渲染路径，仅修正选灯模型与测试）。

## 本轮最小修复（仅证据闭合处）

- `scene_lights.rs`：按 E-0304 ③/㉓ 改为：仅跳过禁用灯与「`atten_gate`（点光）且 pos==(0,0,1)」；方向光（`!atten_gate`）保留且权重=`intensity+base`、类型 0 优先；`limit = min(req, max_lights.min(8))`，实际弹出数 `min(limit, k)`；构造函数 clamp `max_lights <= 8`；保持 8 槽补零、脏标记与格缓存行为。
- 更新既有测试中按旧规则写死的期望（`render_shore_light_ribb_w17.rs` 的 `min(req, max_lights-1)` 与「方向光特判」注释；`scene_lights_e0235.rs` 注释）。
- 新增定向套件 `crates/war3/tests/terrain_cliff_yellow_e0304.rs`：Cliff0/Cliff1 资源身份与固定解码 RGBA 哈希/alpha 恒 255；无灯块；单方向光；点光+方向光混合（方向优先、点光权重降序、原位点光跳过）；>8 候选灯 8 槽选灯；上限设置 min(cap,k) 与补零；相邻块选灯集合变化；地形混合/alpha 边界常量。

## 未决与下一步取证输入

- 当前关卡全局灯表（`DAT_6fbba154` 数组）实际灯对象、使能、位置/方向、颜色、强度与每块选灯结果未在档；需干净 1.26 运行期只读采样或可追溯原始数据，不能用人工挑选颜色/强度代替。
- 地形绘制站（`FUN_6f737860`/`FUN_6f7370a0`）对 `FUN_6f0e35b0` 的材质 A&D/EMISSION/NORMALIZE 设置与光照态 record 逐值尚未完全闭合；须补函数体证据后才可接 shader 法线/灯光消费。
- 用户反馈的实际画面点（地图/时段/视角）未在证据中登记；若 C.mpq 资源挂载后仍有黄斑，需登记可通过原版运行期读值或原始输入复现的坐标/对象。
- 未启动/附加 `War3.exe`、未加新 REA job；地形 GPU 光照未改，仍保持产品地形渲染行为不变。

## 复用的现有实现/符号

- 资源与解码：`war3::assetflow::{AssetFlow::open_terrain, read_asset, decode_blp_bytes}`、`war3::blp::Header::parse`、`war3::render::texture::rgba8_payload`（未新增资源或解码替代实现）。
- 灯光：`war3::render::scene_lights::{CgxuLight, AttenCoeffs, LightCellSelector, evaluate_tile_intensity, submit_block_center_lights, SlotApply, TILE_SCALE_E0235, LIGHT_SLOT_COUNT_E0235}`、`war3::render::terrain_block_bounds::BlockSphere`（复用现有 8 槽选灯/堆/格缓存/块中心提交原语）。
- 地形混合/alpha：`war3::render::terrain_geoset::GeosetBlendPlan::e0300_o`、`war3::render::terrain_cliff_glstate::{alpha_ref, blend_src, blend_dst}`、`war3::render::device::submitband::{BlendModeE0234, alpha_ref_e0234}`（复用既有 E-0300/E-0234 常量表，不引经验色值）。

## 定向验证（2026-12-23，全量未跑（多窗口令））

- `cargo check -p war3 --lib --bin game_client`：通过（Finished dev profile；仅既有 warning）。
- `cargo test -p war3 --test terrain_cliff_yellow_e0304`：7 passed；0 failed（新套件：Cliff0/Cliff1 原始与解码哈希/alpha；无灯块；单方向光；点+方向混合；>8 候选 8 槽与 cap=4 补零；相邻块集合变化与同帧格缓存；混合档与 4/255 阈值边界）。
- `cargo test -p war3 --test scene_lights_e0235`：3 passed；0 failed。
- `cargo test -p war3 --test render_shore_light_ribb_w17`：5 passed；0 failed。
- `cargo test -p war3 --lib render::scene_lights`：6 passed；0 failed（1331 filtered out）。
- `cargo test -p war3 --test assetflow_e0157 terrain_archive_resolves_cliff_by_w3i_letter`：1 passed；0 failed。
- `cargo test -p war3 --test render_terrain_geoset_e0300 synthetic_alpha_plan_discards_below_four_255`：1 passed；0 failed。
