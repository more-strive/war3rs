# W15 消费写码任务记录：水体几何／深度色 LUT／帧动画／岸波门／绘制提交全链（E-0300 增补十二／w44⑭）

- **日期**：2026-12-01
- **窗口**：W15（纯消费写码，世界渲染线）
- **开工基点**：`HEAD = origin/main = 92644a794a9f142e0c633234732f8d2780b54f9b`（主目录在途改动 `world_runtime/hero*`、`tests/battle_hero_e0308.rs`、`.zcode/plans/battle-hero-consume-20261201.md` 归 H2-W，不碰）
- **目标二进制核对**：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **红线**：零 REA job、零 War3.exe 启动／attach；只动 `crates/war3/src/render/{terrain_water_geom.rs,terrain_water_table.rs,terrain_geoset.rs,mod.rs}` 与 `crates/war3/tests/render_terrain_*`；严禁碰 `world_runtime/`、`world_state.rs`、`script_runtime/`、`menuflow/`、`glue/`、`render/frameui.rs`、`render/model3d.rs`。附加形变层 `ctx+0x73c` 与岸波 MDX 精灵呈现不猜。

## 目标与证据契约

消费 `docs/evidence/e0300.md` 增补十二 A–D 节（W14 w44⑬ 交出的完整水体契约；权威摘要 `evidence/summaries/e0300-w14-watergeom-probe.txt` sha256 `858038e7012aa89ea36b60c64a2cbe54bd26132899fc7f793819b2ed0503902f`，复跑 `--check` `PASS=12 / FAIL=0`；探针 `evidence/parsers/e0300-w14-watergeom-probe.py`）：

1. **水体深度色 LUT（`FUN_6f72b270`／`6f71ef30`／`6f742f80`）**：从 `UI\MiscData.txt` `[Water]` 读 `MinDepth`/`MaxDepth`/`DeepLevel`，算 `mid = trunc(((DeepLevel - MinDepth)/(MaxDepth - MinDepth))*255.0f)`，两段线性插值生成 256 项 RGBA LUT（`[0..=mid]` `SMin→SMax`、`[mid..=255]` `DMin→DMax`）与 `lookup_water_color(depth)`。
2. **水格谓词与每块网格构建（`FUN_6f71a0f0`／`6f718a70`）**：4 角任一 `FUN_6f72e430(rec, layer, 0.0f) != 0` 判水格；逐水格生成 `4N` 顶点位置 `(x, y, water_z)`、UV `((col%cells)+dx)/cells`（有符号余数）、顶点色 `lookup(water_z - full_z(7))`、`6N` u16 索引 `[4q,4q+1,4q+2,4q+2,4q+1,4q+3]`。
3. **帧动画步进（`FUN_6f715270`）**：Z 振荡（`maxZ`/`minZ` 钳界翻向）、U/V 步进（`revX`/`revY` 往复或 ±1.0 环绕）、纹理帧索引 `period = numTex / texRate` 截断取余＋`texOffset` 模 `numTex`；岸波步进推进边界记录（`FUN_6f715110` 毫秒步长 `dt*1000.0` 与 Z 叠加 `z_off + 0.1`）。
4. **岸波门与 16 项掩码表（`FUN_6f721d60`／`6f718780`）**：`964 && (968 || 96c)`、`968`/`96c` 按 `FUN_6f72cf30` 分流悬崖/缓坡岸波、4-bit 掩码位权 `[2,1,8,4]`（`0x6fa583e4` 4×u8）查 `0x6fa59450` 16 项 `(kind, angle_deg)` 表（转弧度 `×0.017453292`）；岸波 MDX 精灵渲染体 `6f12a3c0/6f12ef70/6f12f270/6f139190` 保持显式边界不猜。
5. **脏门与绘制提交全链（`FUN_6f721a50`／`6f714040`／`6f737960`／`6f72f790`／`6f72f6e0`／`6f63e110`／`6f73a830`）**：`0x8000`/`bit1`/`bit6` 脏重建门、逆序水层遍历可见块以优先级 `-100` 投入排序提交、逐帧 Z/UV 偏移与纹理选帧、顶点色两步 `FUN_6f63e110` `(a*b)//255` 调制（全局色调 `ctx+0x324` × 迷雾色强置 `alpha=0xff`）、块球心光源提交 `6f73a830→(8, center)` 与设备调用流（格式 `(0,3)`、常量法线 `(0,0,1)` stride 0、`bind_texture(tex, +0x158, +0x154)`、`draw_indexed(mode=3, bucket=1)`、`end_batch`）。
6. **注册表同步（`terrain_geoset.rs` 9→8）**：销案 `LayerRingBand`（注记留明「水体几何/LUT/动画/提交全落；岸波 MDX 精灵子系统归精灵呈现面」）；同步 `render/mod.rs` 声明（保持 CRLF）及 5 处注册表断言测试（`terrain_geoset` 单测 + `render_terrain_{w13_e0300,cliff_shadow,cliff_band,geoset_source}`）。

## 证据 ID 与资源/REA 依赖

- 证据 ID：`E-0300`（增补十二 A–D 节；前置复用增补九/十/十一）。
- 探针与摘要：`evidence/parsers/e0300-w14-watergeom-probe.py`、`evidence/summaries/e0300-w14-watergeom-probe.txt`（sha256 `858038e7…`）。
- 外部向量生成器：`.local/w15/gen_vectors.py`（直接运行 `e0300-w14-watergeom-probe.py` 逻辑及 `uc_emu32` 读取 `Game.dll` 真字节表 `0x6fa59450`/`0x6fa583e4`，零手抄，产出 `crates/war3/tests/render_terrain_water_e0300/vectors.rs`）。
- 资源依赖：`UI\MiscData.txt`（`[Water]` 节，MPQ 级联语料测试；缺语料 skip）。

## 未决项（沿留边界，不猜）

1. 附加形变层 `ctx+0x73c`（`FUN_6f727660`）保持显式空态／入参边界，不猜非空分支。
2. 岸波 MDX 精灵渲染体（`FUN_6f12a3c0/6f12ef70/6f12f270/6f139190`）与可见提交 `FUN_6f713c20` 精灵渲染归精灵呈现面，本模块只保留岸波开关、分流判定、16 项掩码查表与槽元数据。
3. 逐顶点迷雾色采样实值 `FUN_6f725d90(pos)` 为调用方显式入参（调制时强置 `alpha = 0xff`）。
4. 运行期 J6（他机像素）与待桥 43 体维持沿留。

## 实现范围

- `crates/war3/src/render/terrain_water_geom.rs`（必要时按职责拆子模块）
- `crates/war3/src/render/terrain_water_table.rs`（同步文档注记与 `ShoreWaveFlags::any_active`）
- `crates/war3/src/render/terrain_geoset.rs`（销案 `LayerRingBand`，9→8）
- `crates/war3/src/render/mod.rs`（增 `pub mod terrain_water_geom;`，保持 CRLF）
- `crates/war3/tests/render_terrain_water_e0300.rs` + `crates/war3/tests/render_terrain_water_e0300/vectors.rs`（新验收套件）
- `crates/war3/tests/render_terrain_{w13_e0300,cliff_shadow,cliff_band,geoset_source}.rs`（注册表 9→8 同步并注明依据 W14/W15）
- 账目：`docs/evidence/e0300.md`、`docs/EVIDENCE.md`、`.zcode/plans/worldrender-parity-ledger.md`、`docs/TRACKS.md`

## 验证结果

1. **探针复核**：`python -I -X utf8 evidence/parsers/e0300-w14-watergeom-probe.py --check` → `PASS=12 / FAIL=0`，摘要 sha256 `858038e7012aa89ea36b60c64a2cbe54bd26132899fc7f793819b2ed0503902f`。
2. **TDD 先红后绿**：先落 `tests/render_terrain_water_e0300.rs`＋机械生成向量 `vectors.rs`（`.local/w15/gen_vectors.py`），在隔离树首跑 `cargo test --workspace --test render_terrain_water_e0300 --no-run` 按预期红（`EXIT=101`，未解析 `terrain_water_geom` 与 `ShoreWaveFlags::any_active`）。
3. **定向与同域回归（隔离树 `.local/w15-iso/`）**：
   - `render_terrain_water_e0300`：**7 passed / 0 failed**（`lut_sha256=cca9750b072c19fd`、`geom_sha256=c483824d8a4e5e04`、9 点查表、真档 `UI\MiscData.txt` `[Water]`、岸波 8 组合＋16 项表、动画 2 组×5 步逐位、`6f72f790`/`6f72f6e0`/`6f63e110`/`6f73a830 (8,1280,2304,100)` 与调用流、8 项注册表）
   - 同域 8 套件全绿：`render_terrain_w13_e0300` 7/7、`render_terrain_cliff_stategl` 4/4、`render_terrain_cliff_shadow` 16/16、`render_terrain_cliff_band` 8/8、`render_terrain_geoset_e0300` 6/6、`render_terrain_geoset_source` 5/5、`render_terrain_gpu_e0212` 4/4、`evidence_index_format` 5/5
   - 库内单测 `cargo test --workspace --lib render::terrain_`：**81 passed / 0 failed / 0 ignored**
   - `cargo check --workspace --all-targets`：**EXIT=0**（本窗新增模块零警告）
   - `rustfmt --edition 2021` 单文件格式化本窗新增/改动文件；`render/mod.rs`（301 行）与 `docs/evidence/e0300.md` 均经字节计数确认保持纯 CRLF。
4. **隔离树正式全量门**（基准：任务书指定基线 `92644a79`＋本窗全部文件＋`EVIDENCE.md` 增量，testdata 用 Junction）：
   - `./war3rs.ps1 build`：**EXIT=0**（release 28.66s，日志 `.local/w15/full_build_92644a79.log` sha256 `e27b173506f223e888f1203c05c4b28d66c8d523bca55a361b35637d89cd2df0`）。
   - `./war3rs.ps1 test`：EXIT=101，在第 174 块停于上游既有失败 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（`part#13` 像素 4331 vs 4446，系前序 `45c1a4df` 菜单模型 TEXS wrap 修改波及，与 W15 地形/水体零交集，按红线不碰菜单域）。
   - 补跑 `cargo test --workspace --no-fail-fast` 走完全部 **325 块：3256 passed / 1 failed（仅上述既有菜单测试）/ 0 ignored / 0 SKIP_ENV / 0 LNK1104**（日志 `.local/w15/full_nofailfast_92644a79.log` sha256 `d2ea6eeb23fc3bafffb7b22fe8e5cb0a4fe0f38c8f8a7a309786fa2e96d03fcf`）。
   - 另在最新上游 `6ce6e3d4`＋本窗文件跑全量门：`./war3rs.ps1 build` **EXIT=0**（release 1m 08s，日志 `.local/w15/full_build.log` sha256 `e3c3dad2…`）；`./war3rs.ps1 test` 另命中上游对局回归 `melee_e0278::structured_rejections_carry_evidence`（`3b7ffcd2` 桥接 `CachePlayerHeroData` 所致，不代修）。
