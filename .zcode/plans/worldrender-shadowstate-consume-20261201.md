# 世界渲染 W11 窗（写码）：增补十 B 状态表消费——ShadowProjection 与回退 GL 站

- 开工：2026-12-01。窗=主目录（分支 main），开工基点 HEAD=`05208cbf`==`origin/main`。
- 身份核对：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；ImageBase 0x6f000000。
- 纪律：写码窗零 REA job；零 War3.exe 启动、零 attach；不猜 GL 值——全部表值/向量由 `evidence/parsers/e0300-w11-vectors.py` 对 Game.dll 真字节机械生成；期望值不手算。

## 目标

消费 E-0300 增补十 B 节状态表：落 ShadowProjection pass 与回退绘制（FUN_6f737310）的 GL 站（六位差量门＋投影/回退调用流），呈现阻塞已证据级解除。块 +0x40/+0x44 z min/max 写方不在本窗，作为独立取证未决项另窗补（增补十未决①）。

## 证据 ID

E-0300 增补十（A 表真值／B 状态机位／C 呈现闭环／D 块原点与特殊格／E 0xa0 注册方／F 脏重传）；引用 E-0106/E-0212（GL 导入面）、E-0298（X9/Y10/98304 编码）。

## 资源/REA 依赖

- 零 REA job。
- 对拍生成器（入仓）：`evidence/parsers/e0300-w11-vectors.py`——uc_emu32 真实字节导出极性 FUN_6f0ea2a0、差量门 FUN_6f0eb3c0、alpha FUN_6f0e5200、类号索引 0x6f737382..0x6f7373a4、混合表 0x6fb66c30(14 dword)；产出 `crates/war3/tests/render_terrain_cliff_stategl/vectors.rs`，PASS=9/FAIL=0。
- 表引用：ALPHAREF 0x6fb66618、CLASS_STATE 0x6fa585a0（bit9 主序）、CLASS_FMT [2;6]、BLEND_TABLE 0x6fb66c30。

## 实现范围（crates 变更）

- `render/terrain_cliff_glstate.rs`（新）：六位差量门 `effective/diff_apply/effective_mask`、`DeviceState`（base 0x7f/record/shadow 双影）＋ `apply/apply_record`；`GlCall` 全枚举；投影站 `projection_station`、回退站 `fallback_station`、类号表 `fallback_class`；混合/alpha/材质辅助。
- `render/terrain_cliff_fallback.rs`（新）：0xa0 槽注册表（ctor/dtor/克隆追加/生成/移除/全标/gate 迭代）、`FallbackObject`、`fallback_calls`（BindTexture{state,blend:2}→EmitVertexStream(fallback)→DrawIndexed{mode:4}→EndBatch）、`fallback_pass_calls`。
- `render/terrain_cliff_shadow.rs`：增补块原点 `block_origin_cell_index/decode_block_origin/block_origin_from_records`、特殊格谓词 `special_cell`（bit3 直判 + FUN_6f72e020/6f72cf30 分支）＋锚点。
- `render/terrain_fog_mask.rs`：懒重传 `MaskSet::upload`（清 needs_render/dirty、计 uploads）＋ FUN_6f0e5580 锚点。
- `render/terrain_cliff_device.rs`：`BindTexture/BindShadowTexture` 补 `state/blend` 字段；`VertexStream::fallback`。
- `render/terrain_cliff_draw.rs`：调用点补 `state:0, blend:BIND_FORMAT`。
- `render/mod.rs`：声明两新模块。
- `bin/game_client/main.rs`：审计行接块原点真值（`block_origin_from_records`）＋`gl=` 段（投影 rec0/unit1/blend2/alpha4/eff 与回退 class4 rec8/fmt2/eff），`presented=no` 保持（帧像素归 J6 他机）。
- 测试：新套件 `tests/render_terrain_cliff_stategl.rs`（4 例，消费生成向量）；`tests/render_terrain_cliff_shadow.rs` 解构新字段＋边界注记；`tests/render_terrain_cliff_band.rs` 重钉审计行（含 gl 段）。

## 未决项（本窗不写、另窗补）

1. 块 +0x40/+0x44 z min/max 写方（增补十未决①，独立取证窗）。
2. 帧内像素实值（J6 他机运行期）。
3. 投影初始值来源未证（EngineState 初值路径）。
4. 特殊格三谓词体（FUN_6f72e020/6f732f20/6f72cf30）内部未逐式。
5. 0xa0 真实注册时序（哪一帧、哪条生成链写入）。
6. BLEND 模式 6/7 越表异常观察（增补十 A 注）。

## 验证结果

- 向量生成：`python -I -X utf8 evidence/parsers/e0300-w11-vectors.py testdata/WarcraftIIIFrozenThrone/Game.dll` → PASS=9/FAIL=0，产出 vectors.rs 与真字节读数逐值一致（sha256 e04d1716…d0c3a）。
- `./war3rs.ps1 test`（全量）：**319 个块，3221 例通过，0 失败，42 ignored，退出 0**。新套件 `render_terrain_cliff_stategl` 4/4；重钉审计行套件 `render_terrain_cliff_band` 8/8（`game_client_entry_audit_lines` 含 `gl=proj(rec0,unit1,blend2,alpha4,eff3f)+fb(class4,rec8,fmt2,eff37)`）；`render_terrain_cliff_shadow` 3/3。日志：`.local/w11/test.log`。
- `./war3rs.ps1 build`：退出 0，`Finished release ... in 1m 15s`；新模块零警告（既有 13 条警告与两新模块无关）。日志：`.local/w11/build.log`。
