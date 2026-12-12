# CAM-TREEFIX-W 任务记录（2026-12-13，树纹理键修复窗，battle 台账 **R289**〔开工实读前沿 R288＝WSIM-EV23 replaceable 写侧收口窗（沿留③已被其收口＝修复契约升级为「按可破坏物名查档案行 texID/texFile」）；预取 R288 被其先落库占号＝让号实取 R289〕）

## 目标

落 R288 修复契约：texture_slot_for 键面（键 32/34 树纹理）扩＝白垫消除（R281 俯视 19.2% 白→0）。

## 证据 ID / 依赖

- R286/R287（b6070e9d/daf4bbf8）：键 32/34＝tileset 树纹理注册键＋文件源 `ReplaceableTextures\AshenvaleTree\AshenTree.blp`（87,864 B 实读钉值）。
- **R288（WSIM-EV23，ev23-a/b/c＋探针 38/38）**：注册写侧＝管理对象 0x6fbed104 间接＋记录构建体 FUN_6f6a2380←FUN_6f6a4800←FUN_6f6a12c0 CDestructableDatabase 工厂（DB=Units\DestructableData；RTTI TSHashTable<DestructableDataNode,HASHKEY_4CC>）；**键值源=Units\DestructableData.slk X8 texID（32=ATtr/CTtr/ITtw、34=NTtw 与 R286 模型侧同值对合）/X9 texFile 无扩展名干＋"Blight" 拼接＋.tga 尾回退**；勘误＝增补㉕「tileset→族映射表沿留」由其替代＝映射即 DestructableData 行本身（DotA 树=ATtr→texID 32→AshenTree）。
- E-0281 事实C（DestructableModelPath 运行期契约＝既有解析面）。

## 落码（三件）

1. `entity_model_source.rs`：`DestructableModelTable` 增 `tree_replaceable(obj_id) -> Option<(u32,String)>`＝texID（u32）＋texFile 干名拼 `.blp`（尾 .tga 行原样回退＝R288 回退面）；列常量 `TEXFILE_COLUMN`/`TEXID_COLUMN`。
2. `game_frame.rs`：`complete_replaceables(model, repl)` 纯函数（TEXS 占位项：replaceable 匹配键且 path 空→补路径并置 replaceable=0；匹配外零改动）＋`ModelFace::from_reader_with_replaceables(read, path, repl)`（from_reader_impl 穿线；from_reader 委托空表=行为零变化）＝**引擎注册施加链（注册表→键匹配写站）的装载域等价承载**（引擎=运行期按键施写，本域=装载期补全；原值保留面=沿留）。
3. `world_scene.rs`：doodad/destructable 域穿线——`push_doo_instance` destructable 支取 `tree_replaceable(obj_id)`→`classify_destructable(path, tree_tex, read)`→`ensure_model(path, tree_tex, read)`（Some=from_reader_with_replaceables、None=from_reader；doodad/mapobj 两调用点=None）。

## 验证（定向；全量未跑〔多窗口令〕）

- 修复驱动（GPU 读回 present 前字节，PANO2 临时探针已回滚）：**俯视白 19.2%→0.0%＋地面白 4.1%→0.0%**（R283/R287「HUD 白字≈4%」归因一并勘正＝地面 4.1% 系近处白垫树；HUD 面零贡献）——树冠出真实纹理（Ashenvale 树皮 blp）；SCENE-ENTITIES 109/109 loadfail=0 不变。
- 回滚探针后干净树：cargo build EXIT=0＋lib **1128/1128**＋camera_tick **10/10**＋battle_camera_fog **6/6**＋render_team_color_e0279 **19/19**＋rustfmt 触及三件幂等 CLEAN＋cargo check EXIT=0。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读（像素统计＋GPU 读回；PNG/bin 落 .local 不入仓）。

## 班中实录

- rustfmt 首跑两处折行归一（tree_replaceable 链式/world_scene match 臂）当场应用复检幂等。
- Post-fmt sanity 驱动 SCENE-ENTITIES 109/109 零回归。

## 沿留移交（R290 起）

1. 引擎 tileset→树纹理族映射表（多 tileset 地图域；本图 'C'→AshenvaleTree 声明形已验）＋Blight 变体切换（E-0259/E-0278 域）。
2. replaceable 1/2 队色 per-instance 施加（R286 设计沿留；运行期槽面）。
3. HUD 白字面：R283/R287 归因勘正后 HUD 面零白贡献——旧「String 面」项按原域独立沿留维持。
4. R279/R281 清单原样（overlay 真纹理档/九点权重带运行期值/Tick 提交臂写回位/采样器域外/PrintWindow 伪影面）。
