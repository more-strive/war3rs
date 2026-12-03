# 任务记录：TAIL-WIN-AUDIO-RENDER-W 纯消费窗（2026-12-03）

- 轨道：TR-WIN / TR-AUDIO / TR-RENDER
- 性质：纯消费写码窗（TAIL-WIN-AUDIO-RENDER-W；零 REA job、零 E-ID、零 War3.exe 启动/attach）
- 开工基线：HEAD = `c21d28a2`（>= c21d28a2 满足）；`646291ca`（尾项取证提交）确认为 HEAD 祖先
- 权威摘要：`evidence/summaries/ui-audio-render-tail-static.txt`（90/90，sha256 `ad15e525…858801b`）、
  `ui-audio-render-tail-emu.txt`（37/37，`d81071e4…d25e43`）
- 目标二进制：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`

## 任务目标

### 1. TR-WIN（E-0169 2026-12-03 增补 Q1）
- 修正 E-0198④ 粘滞字写方指令起点锚（glue/ctrlrt + window/ 分发处）：
  - `FUN_6f0932b0 +0x1d8=1` 四站 **0x6f093610/62c/64b/66a**（旧记 0x6f093612/2e/4d/6c 为 disp32 字段地址）
  - `+0x1c8..+0x1d4` 拷贝带（`+0x1cc←[edi+0x12c]`、`+0x1d0←[edi+0x130]`、`+0x1d4←xmm0`、`+0x1c8←[edi+0x128]`，0x6f0935ec 带）
- 落地四类别键 0x40090067 / 0x40090068 / 0x400e0064 / 0x400e0065 注册/注销对与触发/分发/接收：
  - 0x40090067：`FUN_6f0bf060`（挂=setB(8)+vt+8 三参，摘尽=6f056e00→查 6f0566d0→clearB(8)）；接收 `FUN_6f0ab260`
  - 0x40090068：trigger `FUN_6f0befd0`、fire `FUN_6f0be4f0`、注册 `FUN_6f0bf1d0`
  - 0x400e0064/65：分发器 `FUN_6f0ad940`（域A bit0 门+event+8 键 switch）、接收 `FUN_6f0b339a`
  - 0x400e0065 零接收边界
- 保留域B bit8/bit4 未决不猜。

### 2. TR-AUDIO（E-0279 2026-12-03 增补 Q2）
- audio.rs / soundinfo.rs 落地：
  - `FUN_6f33bc20` 34 站点击音权威表：30 静态标签站 + 4 动态站（命令反馈 8 错音 switch @0x6f34fd0c
    + 调用方参数 @0x6f35a0d9 + PlaceBuilding/ConstructingBuilding 种族后缀构建体 6f3255d0 @0x6f3c401a/0x6f3c420f）
  - master sound 门 0x6fb694a4 bit3
  - 三包装体：`FUN_6f33b500`=GlueScreenClick（68 直接站）/ `FUN_6f33b4f0`=InterfaceError（3 站）/
    `FUN_6f33b330`=ConstructingBuilding+种族后缀（3 站）
- 主指针表 0x6f988698 槽 50..56 遍历体 `FUN_6f32fb20`（勘正索引 50）+ `.slk`/`.db` 拼接体 `FUN_6f17c020`
- 明确死亡音走调用方参数不经 SoundInfo 表。

### 3. TR-RENDER（E-0234 2026-12-03 增补 Q3 + E-0326 未决②）
- render/device/submitband.rs 复核锁定：
  - ea2a0/eb3c0 深度写唯一状态路（state bit3=1、块 d0 bit3=0 为强制关掩码）
  - 混合趟 eb230 零 glDepthMask 断言
  - 标注 FUN_6f13ac00 为纯纹理通道装载器（E-0291 未决①裁定）
- 消费 E-0326 未决②：将已有 Particle2System (PRE2) 与粒子密度偏好接入角层模型与对局单位模型渲染路径
  （render/world_scene.rs、render/frame3d.rs、render/model3d.rs、render/particle2.rs），
  缺省未应用偏好态=1.0f 零破坏既有菜单像素回归，严禁给 ribbon.rs 加密度缩放。

## 独占源码文件面
- crates/war3/src/glue/ctrlrt.rs、glue/ctrlrt/*、window/*
- crates/war3/src/audio.rs、soundinfo.rs
- render/device/submitband.rs、particle2.rs、world_scene.rs、frame3d.rs、model3d.rs
- 新增测试：crates/war3/tests/tail_win_audio_render_20261203.rs

## 并行严禁触碰
world_runtime/、script_runtime/、entity_store.rs、glue/mod.rs、glue/w3gs*、menuflow/、
render/ribbon.rs、render/terrain_*、bin/、tests/native_coverage_audit_e0211.rs

## 验证与收尾
- 聚焦验证：tail_win_audio_render_20261203 + ctrlrt_texrows_e0169_e0198 + ctrlrt_kbdnav_e0094 +
  soundinfo_e0279_e0280 + render_device_e0106 + menu_particles_e0326 + render_w19_ribb_geoset_prefs +
  evidence_index_format + cargo check --workspace --all-targets + 单文件 rustfmt --edition 2021 --check
- 登记消费注记至 e0169.md / e0279.md / e0234.md / e0326.md
- 共享文档走 HEAD+增量 blob 经 window_stage.py commit 提交并 push

## 验证结果（聚焦口径，全量未跑）
- **新套件** `tail_win_audio_render_20261203` **17/17**（TR-WIN 5 + TR-AUDIO 7 + TR-RENDER 5）。
- **回归**：`ctrlrt_texrows_e0169_e0198` 15/15（粘滞字锚测试同步勘正）·`ctrlrt_kbdnav_e0094` 19/19·
  `soundinfo_e0279_e0280` 6/6·`render_device_e0106` 17/17·`menu_particles_e0326` 8/8（含 WARP）·
  `render_w19_ribb_geoset_prefs` 6/6·`evidence_index_format` 5/5。
- `cargo check --workspace --all-targets` 零错误（EXIT=0）。
- `rustfmt --edition 2021 --check` 触及文件全 clean（model3d.rs 为 i/crlf 约定，保持 CRLF，仅 32 行增量）。
- 活档字节直读核对（Game.dll e04d1716）：粘滞四站 `c7 83 d8 01 00 00 01`、宿主 `55 8b ec`；音频 34 站
  `E8→0x6f33bc20` 零失配；SoundInfo 表头 `{1,3,-1,2,-1,0}`/槽50→UnitAckSounds/`.slk`·`.db`/HDATABASE；
  ctor `+0x388=0x7f`@0x6f0e43d7、glDepthMask IAT 三站 disp32→0x6f94e544；装载器 0x6f13ac00 `55 8b ec`。
- 全量 `./war3rs.ps1 test` 与 build 未跑（聚焦口径）。

## 真实现状
- 源码改动仅触及本窗独占文件面（见上「独占源码文件面」）；共享证据档 e0169/e0279/e0234/e0326 只追加
  2026-12-03 消费注记；未改 EVIDENCE.md/TRACKS.md（12-03 闭标记已由取证窗落）。