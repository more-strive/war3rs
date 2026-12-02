# S5 纯取证窗任务记录：Skirmish 深层三子面板全链（E-0321）

- **日期**：2026-12-02
- **开工基点**：`083da78e`（M19 单人四子页消费刀提交后）
- **目标**：纯取证铺满 Skirmish 屏（5）三大深层子面板（`CAdvancedOptionsPane` 切换/7 对控件/默认旗标、`CTeamSetup`/`CPlayerSlot` 9B 槽记录带/10 帧名/观战门、`CMapInfoPane` 配置查表与 `MinimapImage` 预览加载优先级），闭合 E-0243 未决①完整表、E-0277 未决③④、E-0317 未决①，交付首批可落码契约 C1–C4。零 REA job、零 `crates/` 行为码、零 War3.exe 启动/attach。
- **目标二进制哈希复核**：
  - `War3.exe` = `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `Game.dll` = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- **证据 ID**：新登记 **`E-0321`**（建档前全库 grep 零占用）；查库引用 E-0123/E-0229/E-0243/E-0277/E-0317。
- **探针与摘要**：
  - `evidence/parsers/probe_e0321_skirmish_deep_emu.py`（sha256 `0fe2d67fde25918051604a193555843f2f95018bdca8908a3e8fd08407fd4af4`）
  - `evidence/summaries/e0321-skirmish-deep-emu.txt`（sha256 `e37d9cde3f54bb0b31eee125f7303288b03acdcf421d9d0fc597be455dda49da`）
- **主要结论与勘正**：
  1. `CSkirmish` 面板切换 `FUN_6f2e94c0`（0=MapInfoPanel / 1=AdvancedOptionsPanel；构造尾 `[+0x440]=0`；case 9 `FUN_6f2c7160` 推 0、case 10 `FUN_6f2d9540` 推 1）；
  2. `CAdvancedOptionsPane::slot55`（`0x6f2b7180`）7 对控件完整名表、默认旗标 `0x648`（`FUN_6f2e5de0`）、`FUN_6f2b4730` 七对开关（Skirmish 禁用 3/5）；勘正 E-0229⑤（`+0x198=ObserversMenu`、`+0x19c=MapVisibilityMenu`）；
  3. `CPlayerSlot::slot55` 10 帧名、`FUN_6f29a690` 9B 槽记录带逐字段（闭 E-0277 未决③）、`FUN_6f29eac0` 观战门（闭 E-0277 未决④）、精化 E-0277② 三个 setter 角色与残障档 `[60,69]→4, <60→5`；
  4. `0x6fb6a310..0x6fb6a4d0` 配置档表（运行时 `flag=1` 恰 3 档：`UI\MiscData.txt` / `UI\WorldEditData.txt` / `UI\WorldEditGameStrings.txt`）、`FUN_6f701fe0`/`FUN_6f702230` 查表规则（登记 M18 手写 `map_size_label`/`tileset_label` 为勘误待替换项）、`FUN_6f294f60`/`FUN_6f76e450`/`FUN_6f6e90d0`/`FUN_6f29c760` 小地图预览优先级（闭 E-0317 未决①）。
- **未决项**：① `war3map.mmp` 图标叠加光栅细节；② `FUN_6f282960` 多人权限使能全表。
- **验证结果**：
  - `probe_e0321_skirmish_deep_emu.py`：**30/30 PASS**，双跑同哈希 `e37d9cde…dda49da`；
  - `cargo test -p war3 --test evidence_index_format`：**5/5 PASS**（见收尾实跑）。
