# 任务记录：菜单台账第 46 轮——E-0303 落码契约消费窗（写码窗）

日期：2026-11-25。基点：main `6262a4f2`（=origin/main，开工 fetch 核）。零 REA job（写码窗纪律）；基准身份双哈希符；工作树开工仅 `.gitignore`（他窗在途）+`out-…dw7c.json`（非本窗，不碰）。

## 目标

消费 `docs/evidence/e0303.md`「落码契约（写码窗只认本段）」六项：闭可闭项、注记沿留项、登记语料新事实与静态色未决。

## 证据契约（写码前预登记）

**消费前提语料事实（零桥探针=临时 rust 测试跑真档 8 模型，事实转永久锚测试）**：
- **KGAC 轨：菜单 8 模型全域零**（MainMenu3d V0=12 GEOA/exp V1=8/TL V0=67/TL V1=73/TR V0=43/TR V1=51/Logo V0=0/Logo V1=0，全部记录 color_track=None）⇒ b7a0 无轨不写（FUN_6f77a9e0 首检返 0）⇒ **色基全部件=FUN_6f12ae10 缺省恒等白**（e0303 契约 1 的语料现实）。
- 非白静态色（flags=0x2 记录）：MainMenu3d V0=7（gs5/6/13/16/27/28/29）、exp V1=3（gs6/12/13）、TL V0/V1=1、TR V0/V1=1；**MainMenu3d 穹顶 gs14 静态色=(1,1,1) 白**（穹顶无 tint——与第 44 轮读数一致性互证）。
- **静态色 [+0x50..] 的消费站未注册**（b7a0 只写轨采样值；缺省读法 b7a0 locals=(0,0,0) 的语义与静态色读者均未证）⇒ **不落码，登记未决**（红线：证据不闭合不写猜测回退）。

**刀面（逐项对应落码契约）**：
- A（契约 3）：`glue/spritelayers.rs` 注记勘正——FUN_6f0a3930「1/x→+0x1a8」「×2 倒数存」两条过时注释按 E-0303 事实③改正（+0x1a4=1 使能、+0x1a8=**原值** 0.5）；`BACKGROUND_ALPHA`/`alpha` 字段 doc 改述=CSpriteFrame 帧态域 record-only，模型带零读者（E-0303③ 扫描），不进模型亮度链。**行为零变更**（本来无消费点）。
- B（契约 2）：`render/geoset_anim.rs` 增 `FRAME_BYTE_DEFAULT: u8 = 255`（FUN_6f77c440 无轨缺省 1.0→量化 255；FUN_6f77a940 default 0x3f800000；FUN_6f12ae10 恒等白——E-0303①②）；`visible()` 用常量；模块头补帧字节写方行。**行为零变更**（缺省 255 已在两处生效）。
- C（契约 4）：`render/model3d.rs` 混合档注记改述——E-0290①「剥位直写相邻域直通」被 E-0303⑥ 改述（剥位落 ctx+0x38c predraw 纹理域不消费；**混合档=注册站 EDX，静态穷尽**〔callers ∅+地址字节全镜像 ∅，E-0303 增补〕）；现行剥位值=**fmt 候选值承载**（filter∈{2,3} 与观测面 fmt=2 重合、filter=0/1 分歧待运行期探针 ctx+0x3a0）；简路门注记（FUN_6f1387e0 fmt<2→q2）；**shader fs 注释刷新**（「写方未证沿留」已过时——E-0303①② 闭写方，菜单语料=恒等白+帧字节=KGAO 表）。行为零变更（不换管线）。
- D（契约 1）：`render/drawpass.rs` 增 `ColorEntry`+`COLOR_ENTRY_DEFAULT`（0x10 步条目消费端形状+ae10 缺省恒等白+文档）+恒等测试；`geoset_anim.rs` 增 `quantize_byte` 薄包装（b7a0 同式量化，休眠 KGAC 路径用）。**GPU 注入沿留登记**（KGAC 语料零触=注入面无对拍站；静态色消费未证）。
- E（契约 5/6）：灯雾=菜单链零置位已在库（e0303④），零改动核实（menuflow/model3d 无灯雾引用）；shading 不映射=维持。

## 验收输入/预期（预登记）

- 新锚测试 `menu_corpus_kgac_zero_anchor`（geoset_anim_e0235 套件）：8 模型全 GEOA 记录 color_track==None；逐模型 GEOA 计数 {12,8,67,73,43,51,0,0}；MainMenu3d gs14 静态色==(1,1,1)；非白静态色计数 {7,3,1,1,1,1,0,0}。
- `quantize_byte` 锚=visibility_byte 同值（0→0/0.25→63/0.5→127/1→255）。
- `COLOR_ENTRY_DEFAULT` × pass_color(·,·,255)=[255,255,255,255]（恒等）。
- 行为零变更 ⇒ 全量门测试数=第 44 轮基线（2919）+本窗新增测试数，零红。
- 验证：定向套件（geoset_anim_e0235/drawpass_e0274/spritelayers_e0233/model_mesh_segments_e0285/render_e0295/model_mdlx_e0235）+全量 `war3rs.ps1 test` EXIT=0（ps1 实际输出，工具链三件显式带）。

## 未决（本窗登记）

1. **GEOA 静态色 [+0x50..] 消费站**（b7a0 缺省读法 (0,0,0) 与静态色读者均未证）——若运行期对拍显示原版对 flags=0x2 部件有 tint 而我方无，此为第一候选站。
2. KGAC dim3 采样与 GPU 基色注入=休眠（语料零触；注入站点待有轨语料或对拍证据）。
3. 混合档实值/灯雾初值/环境块=运行期探针班（e0303 未决④，需用户批准口径）。

## 验证结果（收班回填）

- 定向套件（default 门内）：`--lib` 582/0 + geoset_anim_e0235 **6/0**（含新锚
  `menu_corpus_kgac_zero_anchor` 真档跑通）+ drawpass_e0274 19/0 +
  spritelayers_e0233 5/0 + model_mesh_segments_e0285 10/0 + model_mdlx_e0235
  14/0——EXIT=0。
- **全量门**：`war3rs.ps1 test` **EXIT=0，289 套件 2938 passed / 0 failed**
  （第 44 轮基线 2919+本窗新锚 1+他窗落库增量；日志 `.local/fullgate46c.log`）。
  LNK1104 风暴在档配方收敛：`cargo test --workspace --no-run` 循环 57 轮
  （首跑用 `-p war3` 未盖全 workspace 是本轮新坑——ps1 的 workspace 首链
  新目标被 AV 逐个锁，须全 workspace 预热）。
- 行为零变更确认：全量测试数增量=新增锚测试，既有测试零改断言零红。

