# 菜单线 R126：屏 9 `MinimapImage` 归档真图解码与 `.mmp` 图标叠加消费窗（2026-12-08）

产品窗：MENU-MINIMAP-W。纯消费，零新 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、
零视觉模型/OCR/截图推断。基线 `main` 5b6c6a39（本地），开工实际 HEAD 以 `git log -1` 为准。

## 目标

把已有契约接到屏 9（局域网创建游戏）地图选择的正常路径上：
`CMapInfoPane::MinimapImage` 从「只发射占位贴图」推进到「按 E-0321 Q3 优先级链从地图归档解码真图」，
Map 底图支叠加 `war3map.mmp` 图标（E-0329 Q4 光栅合成），并复用 16×16 BGRA 图标缓存与合成能力。

## 证据契约（写码前先定，含输入与预期）

### C1 MinimapImage 全链与四路分支（本窗唯一调用面＝屏 9 `CMapInfoPane`）

- 站序：`FUN_6f294f60` → `FUN_6f76e060` → `test byte [结构+0x440],1` → `FUN_6f76e450(路径,1,&out)`
  → `FUN_6f29c760(out)` 贴帧 → `FUN_6f04f1a0` 释放（E-0169 增补／e0317/e0321；站址 0x6f294f86..ffe）。
- 四路（E-0321③ Q3-E3..E6，Unicorn 真字节）：
  1. `path == NULL` → `FUN_6f0a3a10(0,-1,0)` 清空贴图（→ 产品 `Cleared`，零叠层）；
  2. `.w3i` `flags & 1`（`MAP_HIDE_MINIMAP`，结构 `+0x440`）或 `force_unknown != 0` → **跳过**预览装载，
     落占位 `UI\Widgets\Glues\Minimap-Unknown.blp`（0x6f975d14）；
  3. 否则走装载链（下条）；
  4. 全部失败 → 占位（E-0321③ 3「全部失败落占位贴图」字面）。
- 候选链（E-0321③ Q3-S2 常量＋E-0252⑤ 体级）：
  - Preview 支（本面 `支旗=1`）：`"war3map"(0x6f950d34) + "Preview.tga"(0x6fa56d7c)`；
  - Map 支：`"war3map" + "Map.tga"(0x6fa56d74)`；
  - 两侧共用装载器 `FUN_6f6fe6d0`，后缀循环表 `0x6fa53854 = {".tga", ".blp"}`（**`.tga` 先试，
    `.blp` 后试**，E-0252⑤2/⑤3 单一后缀循环序）⇒ 候选序＝`Preview.tga → Preview.blp → Map.tga → Map.blp`。
    **勘正**：`MINIMAP_PREVIEW_CANDIDATES` 原承载 `Map.blp` 在 `Map.tga` 之前，与本序相反，本窗改正。
  - Preview 装载失败 → 回退族 `FUN_6f6f0640 → FUN_6f6ef6b0 → FUN_6f6ee3d0`（E-0252⑤1 链序）。
- **`.mmp` 条件**：`FUN_6f6ee3d0` 只出现在 Preview 支的失败回退族内（同上链序），故本面
  **Map 底图 ≡ 叠 `war3map.mmp`**；Preview 命中**不叠**（预览图自带图标）。
  支旗==0 的 `FUN_6f6fe6d0` 直通支（caller 世界装载 `FUN_6f76dbb0`，E-0212 A5）不在本窗调用面，零改动。
- 解码失败续走：引擎装载器对「读失败」与「解码失败」同返 null ⇒ 同一回退族；产品按同一续走处理
  （Preview 单档失败 → 下一候选）。本条证据粒度只到「装载失败」——见未决①。

### C2 `war3map.mmp` 光栅叠加（E-0329④ Q4；纯复用）

- 记录：`u32 version`（读后忽略）＋`i32 count`（`<=0` 即完）＋`count × 16B {u32 icon_type, i32 x, i32 y, u32 bgra_color}`；
- `icon_type > 4` 跳过；`bgra_color != 0xFFFFFFFF` 时 4 通道 `(icon*color)/255` 着染；
- `dx0 = clamp(x-8, 0, w)`、`dy0 = clamp(y-8, 0, h)`，16×16 严格 f32 alpha 混合、
  `cvttss2si` 向零截断、**目标 `dst.A` 不变**；12 组真字节向量已在 `menu_sp_closure_e0329` T4 在案。

### C3 `WorldEditArt` 五键图标源

- 键名（`0x6fa56d64`，E-0329 Q4-S2）：`MinimapIconGold` / `MinimapIconNeutralBuilding` /
  `MinimapIconStartLoc` / `MinimapIconCreepCampSmall` / `MinimapIconCreepCampLarge`（下标＝`icon_type`）。
- 所在配置档（E-0321③ Q3-S1：运行态 `flag==1` 恰 3 档；本机语料解析定址）：**`UI\WorldEditData.txt`
  `[WorldEditArt]` 节**——`UI\MiscData.txt` 与 `UI\WorldEditGameStrings.txt` 零命中（本机 parse 实测）。
- 本机语料解析锚（本窗资源面，写入详情档）：

  | 键 | 归档成员 | 字节 | 源尺寸 |
  |---|---|---|---|
  | MinimapIconGold | `UI\MiniMap\MinimapIcon\MinimapIconGold.blp` | 1350 | 8×8 |
  | MinimapIconNeutralBuilding | `UI\MiniMap\MinimapIcon\MinimapIconNeutralBuilding.blp` | 1350 | 8×8 |
  | MinimapIconStartLoc | `UI\MiniMap\MinimapIcon\MinimapIconStartLoc.blp` | 1862 | 16×16 |
  | MinimapIconCreepCampSmall | `UI\Minimap\MinimapIconCreepLoc.blp` | 1862 | 16×16 |
  | MinimapIconCreepCampLarge | `UI\Minimap\MinimapIconCreepLoc2.blp` | 3910 | 32×32 |

- 后缀规则：值串无扩展名时按 `{".tga", ".blp"}` 序补（E-0252⑤2 后缀表）；本机 5 值均自带 `.blp`。
- **缩放缺口**：`FUN_6f7082b0` 仅定性「缩放到 16×16 BGRA 缓存至 `0x6fbeda10[0..4]`」，**缩放滤波体级未逐**
  ⇒ 本窗只承载源尺寸恰 16×16 的恒等装载；8×8 / 32×32 三类登记 `Pending`（交独立取证窗），不猜滤波器。

### C4 通道转换

BLP 解码产物 `Pixels::Bgra`（`assetflow::decode_blp_bytes`）与 TGA 解码产物 `TgaImage.bgra`
（`tga::decode`，E-0046 后缀/行序域）均＝BGRA 8bit/通道；`overlay_mmp_icons_bgra` 的图标缓存域＝
`u32` 小端 `(A<<24)|(R<<16)|(G<<8)|B`。⇒ **零通道交换**，逐字节 `from_le_bytes` 直装。

### C5 消费面限制（本窗只动已核证调用面）

- 解码只在屏 9（`screen_id == 9`）装载；屏 5/6/10/13/14 的占位面、屏 8/11 子屏面行为零变化。
- 候选序改正属同一共享函数（`resolve_minimap_preview`）的证据改正，正向影响所有消费面；
  既有断言（`menu_skirmish_deep_e0321` T4）只在「仅 blp 存在」向量上取序无关结果，不受影响。

## 输入与预期（验收向量）

1. **有效 Preview**：DotA 语料 `war3mapPreview.tga`（196,652 B，256×256）→ 解码成功、`mmp_overlaid=false`、
   贴图 key 稳定；像素字节＝`tga::decode` 逐字节。
2. **Map 底图＋图标叠加**：语料 `war3mapMap.blp`（10,650 B，256×256）＋`war3map.mmp`（408 B，25 条）→
   `mmp_overlaid=true`；`icon_type` 分布实测 **{1:14, 2:11}**（写码前预估的 {1:19, 2:6} 为误读，
   以 parse 实测为准）；其中仅槽 2（`MinimapIconStartLoc` 16×16 恒等）可叠 ⇒ 叠加计数 **11**；
   叠后 `dst.A` 与底图逐像素相等；叠加像素值＝测试内独立按 E-0329④ 公式复算。
3. **隐藏 / 强制未知**：`flags&1` → 占位 `Minimap-Unknown.blp`，零解码调用；`force_unknown` 同。
4. **清空**：`path=None` → `Cleared`，零叠层、值帧全空。
5. **失败分支续走**：Preview 成员存在但字节非法 → 续走 Map 底图（含 `.mmp`）；全候选非法 → 占位。
6. **连续切换**：A（Preview）→ B（Map 底图）贴图 key/payload 全换；回切 A 复用同一 key（身份稳定）。
7. **正常入口驱动**：屏 9 地图列表选中 DotA 行（真实点击路径）→ 刷新帧内出现且仅出现一枚
   `mapminimap://` 贴图 quad，quad 矩形＝`MinimapImage` 帧矩形，payload＝上列像素字节。

## 未决（本窗登记，不猜）

- ① Preview/Map 单档内「读成功但解码失败」是否等同「装载失败」：证据只到引擎装载器返 null 粒度；
  产品按同一回退支承载（登记面）。
- ② `FUN_6f7082b0` 16×16 缩放滤波体级（8×8 放大 / 32×32 缩小）＝独立取证窗。
- ③ `WorldEditArt` 键在 3 档运行时配置中的合并优先级（本机语料仅 `WorldEditData.txt` 命中，
  路径未被触发）；产品按单档承载。

## 实现范围（落码文件与每文件职责）

| 文件 | 落码 |
|---|---|
| `crates/war3/src/menuflow/minimap.rs`（新） | `MinimapBitmap`（叠加域 `bgra`＋上传域 `payload`＋`texture_key`）/`MinimapImageSource` 四路枚举/`decode_minimap_image`/`compose_minimap_bitmap`/`resolve_minimap_image`/`load_icon_art`；文件头四段式证据契约＋三条未决 |
| `crates/war3/src/menuflow.rs` | `pub mod minimap;` |
| `crates/war3/src/glue/mmp.rs` | `MMP_ICON_SLOT_DIM`/`TEX_SUFFIX_ORDER`/`art_texture_candidates`/`IconArtAbsent`/`MinimapIconArt`/`MinimapIconArtCache`＋R126 消费注记 |
| `crates/war3/src/glue/mapinfo.rs` | `MINIMAP_PREVIEW_CANDIDATES` 候选序**勘正**（`Map.tga` 先于 `Map.blp`）＋`minimap_entry_overlays_mmp`/`MINIMAP_MAP_ENTRY_PREFIX`＋`WorldEditLookupTable.world_edit_art`（`[WorldEditArt]` 节） |
| `crates/war3/src/menuflow/maplist.rs` | `MapMinimapReadFn`＋四字段（reader/art/art_loaded/image）＋`set_minimap_*`/`minimap_bitmap`/`minimap_source`/`ensure_minimap_art`/`refresh_minimap_image`＋`tick_map_info` 同拍重算＋`Clear` 支清空＋`print_minimap_source` 审计行 |
| `crates/war3/src/menuflow/lan/mapinfo_pane.rs` | `MapInfoPaneSync`＋`sync_map_info_pane_with_minimap`（既有两入口签名/返回值不变）＋`sync_for_screen` 增末参＋`overlay_with_icons` 改写双表 |
| `crates/war3/src/render/frameui/widgets.rs`／`walk.rs`／`render/mod.rs` | `MapMinimapOverlay`＋`WidgetRenderOverlay.map_minimap`＋发射环（`texture_index`＋`intersect_px`） |
| `crates/war3/src/menuflow/runtime.rs` | 屏 9 取 `minimap_source()` 传入 `sync_for_screen`；屏 8/11 传 `None`（占位面零变化） |
| `crates/war3/src/menuflow/lan/subscreen.rs` | `composite_screen` 载荷预插环＋屏 9 验收套件三测 |

## 落码期勘误（自纠）

1. **上传域通道**：初版把叠加域 BGRA 直接塞载荷缓存；核 `render::texture::rgba8_payload` 对
   `Pixels::Bgra` 走 `bgra_to_rgba` 重排（E-0112 事实①，上传格式 `0x1908 = GL_RGBA`）⇒ 会红蓝互换。
   改为 `MinimapBitmap` 双域承载（`bgra` 叠加域／`payload` 上传域，合成期一次换算），
   `MapMinimapOverlay.bgra` 更名 `payload`。
2. **图标缓存开链入参**：初版以 `format!("{}\\", gamedir)` 直喂 `open_install_root_default`，
   与装配期 `normalize_gamedir`（canonicalize→`\\?\` 形）不同形 ⇒ 装载器早退、`applied=0`。
   改走 `assemble::normalize_gamedir` 同源形，并加 `MINIMAP-ART-ERROR` 审计行。

## 实跑结果（本窗）

```
cargo test -p war3 --lib menuflow::                    → 68 passed; 0 failed
cargo test -p war3 --test menu_skirmish_deep_e0321      → 19 passed
cargo test -p war3 --test menu_sp_closure_e0329         → 7 passed
cargo test -p war3 --test menu_lan_subscreen_e0331      → 4 passed
cargo test -p war3 --test menu_s9rows_consume_e0169     → 6 passed
cargo check -p war3 --lib                               → EXIT=0（21 warning 全为他窗在途件既有面）
rustfmt --edition 2021 --check（本窗八件）              → 0 hunk（`maplist.rs` 仅余他窗 import 块一处既存偏差）
行尾：差分只含本窗行（`git diff --numstat` 逐文件 2..436 行，无整档行尾翻转；
`core.autocrlf=true` 下工作树 LF/CRLF 两档并存属既有面，不需改）
```

屏 9 三测（`menuflow::lan::subscreen::tests`）：

- `t_screen9_minimap_texture_from_map_archive_preview_then_map_bottom`：正常入口驱动 A/B/C 三段——
  Preview 支 `war3mapPreview.tga` 256×256（`!mmp_overlaid`，key `mapminimap://war3mapPreview.tga/256x256/21f41d08`）
  → Map 底图支 `war3mapMap.blp`（`records=25`/`applied=11`，key `…/war3mapMap.blp/256x256/842fd668`，
  叠加中心像素 `[00,c0,20,ff]`＝记录[14] `0xff20c000` 着染色，底图原字节 `[4e,23,15,ff]`，叠加改写 718 B）
  → A→B→A 身份键复用；三段均「恰一枚 `mapminimap://` quad、`dst`＝`MinimapImage` 帧矩形、帧载荷＝上传域字节」。
- `t_screen9_minimap_failure_continuation_and_placeholder`：Preview 成员在场但解码拒绝 → 续走
  `war3mapMap.blp`；全候选缺席 → `Placeholder(Minimap-Unknown.blp)`（零 `mapminimap://` quad）。
- `t_screen9_minimap_hidden_flag_and_cleared_selection`：`.w3i flags` 位 0 置起（体内唯一 4B 模式定位
  ＋重解析自证）→ 占位；无有效选中 → `Cleared` 零叠层。
- 装载器审计读数（本机语料实数）：`MINIMAP-ART slots=2 pending_scaling=3`（仅 StartLoc／CreepLoc
  两槽 16×16 恒等装载；Gold／NeutralBuilding 8×8 与 CreepLoc2 32×32 挂起）。

## 沿留

- `slot.payload_cache` 按内容 `crc32` 建键，切换不同地图会长期驻留各自 256×256 载荷（原版只持 1 张贴图）；
  缓存回收/上限归全局渲染窗，本窗不改缓存策略。
- 未决①②③ 原样保留（缩放滤波体级／解码失败等同装载失败粒度／三档配置合并优先级）。
