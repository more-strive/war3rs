# OPTIONS-POPUPS-EV：选项页动态下拉数据源补录取证＋消费修复（OPTIONS-POPUPS-W，2026-12-09，菜单台账 R136）

## 1. 目标

用户回执：**「菜单里面的有选项的又很多下来选择的与原版对不上」**（选项页下拉选择与原版对不上）。

诊断（本窗查库先行完成）：交互机制（展开 `CMenu::Layout`/悬停/点选/分辨率确认弹窗）已按 E-0315 契约落码；差异在**三个动态填充下拉框的数据源为占位假数据**，非原版宿主枚举：

| 下拉框 | 现状（占位） | 原版机制（E-0337 钉死） |
|---|---|---|
| `ResolutionMenu` | `DEFAULT_DISPLAY_MODES` 硬码 5 条 4:3（800x600→1600x1200） | `FUN_6f299570` 读 `FUN_6f027ad0()` 最终表逐行填充；源枚举=路径 0 GDI（`EnumDisplayDevicesA(NULL,0)` 只取第一显示设备＋`EnumDisplaySettingsA` 全模枚举，门 bpp∈{16,32}∧宽≥640）；去重键 (宽,高,bpp,p0 恒 0) 同键保留 refresh 最接近 75Hz 行；项名 `%dx%dx%d`；行数>0x16 项字号切紧凑档 0x3c03126f |
| `ChatSupportMenu` | 单条 `resolve_str("DEFAULT")`＝「默认的」 | `FUN_6f299430`→`FUN_6f2a1f90/6f2a1fb0` 枚举 `ChatFontDisplayName<i>` 配置值（MENU-EV10 R135 E-0334 增补交叉印证键面） |
| `ProviderMenu` | 单条硬码「Miles Emulated 3D」 | `FUN_6f339d00`=恒 3、`FUN_6f339d10(i)` 固定三项表 `0x6fb694b4`：`Dolby Surround`/`Miles Emulated 3D`/`Creative Labs EAX2 (tm)`（能力位测只在选择处理弹窗面） |

其余 8 个静态 FDF 下拉（`ModelDetail/AnimQuality/TextureQuality/Particles/Lights/Shadows/Occlusion/SpellFilter`）直读 `OptionsMenu.fdf` MenuItem 与原版同源，无差异。

工作流：查库（库内无 body）→ 补录取证（REA 十七批）→ 登记 E-0337 → 纯消费落码 → 定向套件验证。

## 2. 证据 ID 与资源 / REA 依赖

- **查库先行引用（只引不重取）**：E-0315 事实④（CPopupMenu/CMenu 全链＋数据源一行级事实＋未决①）、E-0289 事实④⑤（填充环机制行＋`FUN_6f295030` 装载 id 表）、E-0334 事实④（CMenu 字号/高亮站）、E-0009/E-0005（偏好 id 表）、E-0129（Miles 包装层边界）、E-0139/E-0142（GDI 枚举门与择优谓词——devchain::backend 单源复用）、E-0334 增补 MENU-EV10（R135，ChatFont 键面交叉印证）。
- **本窗新取证 E-0337**：REA 共享 spool 十七批（tag a2/d/e/f/g/h/i/j/k/l/b2/c2/m/n/o/p/q；首投 a/b/c 因驱动漏扫与生成器占位符事故重投，误投 raw 不入库）：
  - 分辨率链：`FUN_6f027ad0`/`FUN_6f299570`/`FUN_6f28da40`＋表 xrefs＋`FUN_6f026e90`/`FUN_6f027660`＋`FUN_6f027960`/`FUN_6f29be20`＋`FUN_6f0278e0`/`FUN_6f0e3190`＋`FUN_6f0e7b70`/`FUN_6f0e8400`＋门 `FUN_6f0e7b00`＋提交 `FUN_6f2960d0`；
  - 聊天支持链：`FUN_6f299430`/`FUN_6f2a1f90`/`FUN_6f2a1fb0`/`FUN_6f02a380`/`FUN_6f02a420`/fallback 两体＋`%s%u` 格式字节；
  - 提供者链：`FUN_6f339d00`/`FUN_6f339d10`/`FUN_6f339510`/`FUN_6f339cd0`＋三项表字节＋三串直读。
- **登记产物**：`evidence/raw/` 17 份＋`evidence/jobs/` 20 份＋`evidence/parsers/probe_e0337_options_popups.py`→`evidence/summaries/e0337-options-dynamic-popups.txt`（31/31 PASS 双跑同哈希 `6063ee6e…`）＋`docs/evidence/e0337.md`＋`docs/EVIDENCE.md` E-0337 行（335 条）＋`docs/evidence/e0315.md` 消费注记九（未决①收口＋行字段勘正）。

## 3. 未决项（登记于 e0337.md）

1. `FUN_6f0e7b70` 的 ECX 引擎态选择（路径 0/1 真机走向）——静态不可折算，归真机验证窗；
2. `CMenu+0x1e4=1`（分辨率填充体写入）字段语义（非 bottom_up `[+0x1e8]`）；
3. 聊天支持配置键活读面（`ChatFontCount`/`ChatFontDisplayName<i>` 存储位置与缺省写入体）；
4. 提供者三项表第二/四槽与辅串指针语义；
5. case 0x17 之后偏好写入体/时机（原版只写表索引；我方持久化面 refresh 写 id4）。

## 4. 实现范围（纯消费 E-0337 契约 D1–D5；D6 沿留）

- **新** `crates/war3/src/menuflow/host_display.rs`：`finalize_mode_table`（门＋去重择优转录，谓词复用 `devchain::backend::gdi_mode_accepted`/`cache_hit_keeps_new` 单源）＋`enumerate_host_display_modes`（win32 门内 `EnumDisplayDevicesA`+`EnumDisplaySettingsA` 路径 0 转录；门外/失败返 None 不造伪模式）。
- `glue/widgets.rs`：`DisplayModeEntry` 行字段勘正文档；`match_display_mode` 重塑为 `FUN_6f29be20` 语义（adapter≠0 零匹配；(宽,高,bpp) 精确首中；撤近似回退）。
- `menuflow/options_widgets.rs`：`assemble` 增 `host_modes` 参数；`ResolutionMenu` 项名全表尾插＋`resolution_menu_item_font_height` 恒覆写（>0x16 位型 0x3c03126f/否则 0x3c343958）；`PROVIDER_MENU_ITEMS` 固定三项装填；`ChatSupportMenu` 单条默认沿留（E-0337 未决③）；`sync_from_prefs` 选择 init 四元组（先 0 后精确命中，id3=adapter 维）。
- `menuflow/assemble.rs`：headless＝None 落缺省表；真机走宿主枚举。
- `menuflow/runtime.rs`：确认提交 refresh 改写偏好 **id4**（旧 id3=adapter 误标勘正；adapter 不动；原版偏好写入时机未决⑤ 注记）。
- `menuflow.rs`：`pub mod host_display;`。

## 5. 验证结果（定向；全量未跑——多窗口令）

- 新套件 `menu_host_display_e0337`：**4/4**（t1 门/去重/75Hz 择优/首现序/项名、t2 字号位型映射、t3 真语料装配端到端〔>22 紧凑档＋ProviderMenu 三项＋adapter 零匹配〕、t4 headless 兜底）。
- 同域回归：`menu_options_widgets_e0315` **6/6**（t4 refresh 非匹配维勘正期望）·`menu_text_e0334` **13/13**（t11 ResolutionMenu 覆写字号新期望）·`menu_text_emission_e0315` **2/2+8/8**·`menu_editbox_caret_e0315` **8/8**·`font_cellplace_e0150` **7/7**·`menu_font_chain_e0334` **6/6**·`evidence_index_format` **5/5**·`menu_all_screens_seq_e0306` **9/9**·`game_client_menu_mouse` **5/5**·lib `menuflow::` **79/79**。
- `cargo check`：lib+tests 默认 EXIT=0；lib `--features win32` EXIT=0（宿主枚举真体）；bins render/fontraster EXIT=0。
- E-0337 探针 31/31 双跑同哈希。
- 全量未跑（多窗口令 2026-12-05）。
- 共享档事故记录：MENU-EV10（da3518a2）与 HUD-W10（c797e10b）两度 BLOBFILE 并档重放抹掉本窗未提交 E-0337 行——均按当前基重插（CRLF 守恒）；台账工作树陈旧基按 HEAD 字节重建后追加 R136。
