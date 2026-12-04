# REMAIN7-EV 任务记录（2026-12-04）

- **窗口身份**：REMAIN7-EV 纯取证窗（对局线 TR-BATTLE，零 `crates/` 行为码、零 REA job、零 `War3.exe` 启动/attach）
- **开工基线**：
  - 开工 `HEAD` = `4c0cc79fb20344c0d99bcd0c102043747ab823b3`；落档前已核最新 `HEAD == origin/main == dbbf6c89`（R81 ITEM2-EV 已入库；本窗顺延为 **R84**）
  - 目标二进制实测 sha256：
    - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（吻合）
    - `testdata/WarcraftIIIFrozenThrone/Storm.dll`：`f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`（吻合）
  - 工作树在途改动（他窗，未碰）：`LAN-SUBSCREEN`（`crates/war3/src/glue/`, `menuflow/`, `tests/menu_lan_subscreen_e0331.rs`）、`RNG-SWAP-W`（`jass_rng.rs` 等）、`AI-DRIVE-EV`（`e0330.md` 等）
  - `python -I scripts/window_stage.py sentinel --fix`：`SENTINEL: clean`
  - `python -I evidence/parsers/uc_emu32.py testdata/WarcraftIIIFrozenThrone/Game.dll --selftest`：`10/10 PASS`

## 目标

闭合桥级台账中其余 7 名 `TableUnsupported` native 的可落码契约（零桥 Capstone 静态解剖 ＋ `uc_emu32` 真字节对拍），并终裁 Q4 `StringHash`/`S2I`（及顺核 `ForceEnum*`）地址冲突：

- **Q1 事件读取三名**（`E-0328` U-M11）：`GetAttacker@0x6f1e16b0`、`GetRescuer@0x6f1e4630`、`GetConstructedStructure@0x6f1e1d90`
- **Q2 枚举包装两名**（`E-0328` U-M9）：`ForceEnumAllies@0x6f1e0d10`、`ForceEnumEnemies@0x6f1e0d50` → `0x6f210c20`/`0x6f210cb0`
- **Q3 水面两名**（`E-0314` 增补）：`SetWaterBaseColor@0x6f1f7d60`、`SetWaterDeforms@0x6f1f7da0`
- **Q4 地址冲突终裁**（勘误候选，不改 `native_table.rs`）：`StringHash`（`0x6f1f8470` vs `0x6f1f8450`）、`S2I`（`0x6f1f33c0` vs `0x6f1f3390`），以及核查 `ForceEnumAllies`/`ForceEnumEnemies` 在 `e0328.md` 行 99（`0x6f1e0f40`/`0x6f1e0fc0`）与 `native_table.rs`（`0x6f1e0d10`/`0x6f1e0d50`）的差异。

## 已有查库引用（不重取）

- `E-0328`（`docs/evidence/e0328.md`）：U-M9（`ForceEnumAllies`/`ForceEnumEnemies` 枚举体只有地址 `0x6f210c20`/`0x6f210cb0` 在档）、U-M11（事件读取三名只有键集在档）、消费注记二（`jass_tick_exec_e0211_e0231` 两处样板已改用 `tests/common/native_ledger.rs` 动态取样，本窗不动 `crates/`）。
- `E-0314`（`docs/evidence/e0314.md`）：地形通行与形变 T1–T5（16 名）；水面两名未入档。
- `E-0269`（`docs/evidence/e0269.md`）：增补段补记七（事件源读侧 `GetDyingUnit`/`GetKillingUnit`/`GetTriggerPlayer`）、补记八（`GetConstructingStructure`/`GetCancelledStructure` 与共享源解析器 `0x6f1e4e5f`）、补记九（Force 族三读＋`6f2123d0` 跳板）。
- `E-0245`（`docs/evidence/e0245.md`）与 `E-0327`（`docs/evidence/e0327.md`）：Force 容器位掩码（`+0x78`）、`ForceEnumPlayers`/`ForceEnumPlayersCounted`（`0x6f211270`/`0x6f211290`、槽 `0..11`、过滤槽 `8` `GetFilterPlayer`、联盟域 `[player+0x38]+0x38+type*0x10`）。
- `E-0300`（`docs/evidence/e0300.md` 增补十二）：水体渲染与深度色 LUT/色调调制（`FUN_6f72f6e0` 等，交叉核对水面两名的写目标）。

## 证据 ID 与增补位置（零新 E-ID）

- `E-0328`（`docs/evidence/e0328.md` 文末 `## 增补二`）：闭合 `U-M9`（`ForceEnumAllies`/`ForceEnumEnemies`）、闭合 `U-M11`（`GetAttacker`/`GetRescuer`/`GetConstructedStructure`），交付可落码契约 **M6–M7**，终裁 **Q4** 地址冲突（4 处 `e0328.md` 叙述勘误候选归并入 `U-M17`、`native_table.rs` 全对不改）与连带发现 `E-0269` 补记八共享入口勘误候选（`0x6f1e4e5f` → `0x6f1e5e10`）。
- `E-0314`（`docs/evidence/e0314.md` 文末 `## 增补一`）：交付水面两名 `SetWaterBaseColor`／`SetWaterDeforms` 写站与数据布局全链、两通道唯一写站负结论及可落码契约 **T6**（并闭合 `E-0300` 增补十二中 `[ctx+0x73c]` 语义）。
- 索引与总台账：`docs/EVIDENCE.md` 仅更新 E-0314、E-0328 两行；`docs/TRACKS.md` 仅更新 TR-BATTLE 对应句；`.zcode/plans/battle-parity-ledger.md` 追加 **R84**（并发窗 `RNG-SWAP-W` 已让号并取 R85）。

## 资源 / REA 依赖

- **REA job**：0（纯零桥 Capstone 静态扫描 ＋ `uc_emu32.py` 真字节执行）。
- **本机 War3.exe**：零启动、零 attach。
- **二进制输入（SHA-256 实测锁定）**：
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（`ImageBase = 0x6f000000`）
  - `testdata/WarcraftIIIFrozenThrone/Storm.dll`：`f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`（`ImageBase = 0x15000000`）
- **新增探针与摘要（双跑同哈希）**：
  - `evidence/parsers/probe_e0328_e0314_remain7_static.py`（sha256 `da992307cf2d927315a45fcfd8bfbe4f0832349894ccff38cc241d2c11d4a44c`）→ `evidence/summaries/e0328-e0314-remain7-static.txt`（文件 sha256 `f88a2e725fa2ec2d85e471fc4f2b2845e5ef120599733982e08943159b351110`，正文输出 sha256 `67ff878a5be2c76e64174f410a799f460cbe2ce29b3a5e4844ed9824f33aa681`）
  - `evidence/parsers/probe_e0328_e0314_remain7_emu.py`（sha256 `70f0dbaa0100aec34fdad8a2766a121f857fa9e120eb4fbe043cf314052f9f36`）→ `evidence/summaries/e0328-e0314-remain7-emu.txt`（文件 sha256 `a2b9222858eef1b51b8ef9f748e930bda8a217fad215e291734683599b9134af`，正文输出 sha256 `d9549303a665319800c248d144da5b4d27261a145b37ed12c98f19d2281ca423`）

## 发现与可落码契约摘要

### Q1 事件读取三名（E-0328 U-M11 闭合，契约 M6）
- `GetAttacker@0x6f1e16b0`（注册站 `0x6f1eaacc`）／`GetRescuer@0x6f1e4630`（`0x6f1eaae0`）：
  - 先查 ctx 槽 4（`0x6f1e5db0`→`0x6f1cf390`）非空门；为空返 `0`。
  - 读 ctx 槽 6（`0x6f1e5d90`）`+ 0x80200`：`GetAttacker` 匹 `0x80212`（玩家级 `PLAYER_UNIT_ATTACKED`）／`0x8023e`（`+0x2c`，单位级 `UNIT_ATTACKED`）；`GetRescuer` 匹 `0x80213`／`0x8023f`（`+0x2c`）；不匹返 `0`。
  - 匹配臂取 ctx 槽 5（`0x6f1e5d70`→`0x6f1d0a10`，原版不判槽 5 空）：玩家级调 `0x6f248390` 读 `[evtData+0x38/+0x3c]`，单位级调 `0x6f668640` 读 `[evtData+0x2c/+0x30]`；两者均先判 `(a & b) == -1` 哨兵→`0x6f044150`→`0x6f037350`→`[agl+0x20] == 0` 存活门→`[agl+0x54]`，再过 `0x6f2651d0(unit, 0)`；失效/死亡/未登记 `+agl` 均返 `0`。
  - 四座发射站已钉死：`0x6f65dbb0`/`0x6f65ed20` 经 `0x6f67b560` 写 `[+0x2c/+0x30]`；`0x6f242980`/`0x6f2439c0` 经 `0x6f24d000` 写 `[+0x38/+0x3c]`。
- `GetConstructedStructure@0x6f1e1d90`（`0x6f1eab58`）：**无槽 4 门**；槽 6 `+ 0x80200 ∈ {0x8021c, 0x80241}`（`+0x25`）→尾跳 `GetTriggerUnit@0x6f1e5e10`（读槽 0 栈顶，无二次 `+agl` 存活门）；空上下文或不匹返 `0`。
- 与 `E-0269` 补记七/八对照：`GetDyingUnit`/`GetConstructingStructure`/`GetCancelledStructure` 皆尾跳 `0x6f1e5e10`（非 `0x6f1e4e5f`，列勘误候选）；`GetKillingUnit@0x6f1e2dc0` 共用读体但判槽 5 非空而非槽 4 非空。

### Q2 枚举包装两名（E-0328 U-M9 闭合，契约 M7）
- `ForceEnumAllies@0x6f1e0d10`（`0x6f1eb56c`）／`ForceEnumEnemies@0x6f1e0d50`（`0x6f1eb580`）：
  - 解析 `whichForce`（`0x6f1cf750`）与 `whichPlayer`（`0x6f1d03d0`）：**任一为空/无效即早退，不清空 `whichForce`，不调 `filter`**；`0x6f1cec10` 解析可选 `filter`；调 `0x6f210c20`（Allies, mode=1）／`0x6f210cb0`（Enemies, mode=2）。
  - `0x6f210c20`/`0x6f210cb0`：检 `'+ply'`（`0x2b706c79`）后以引用计数存 `[force+0x3c] = whichPlayer`，调 `0x6f211290(force, filter, -1, mode)`，随后释放并清零 `[force+0x3c] = 0`。
  - `0x6f211290` 实证要点：清空 `[force+0x24]` 位掩码与 `[force+0x40]` 计数；严格升序扫槽 `0..11`（永不含 12..15 中立槽）；跳过 `cand == 0` 或 `[cand+0x270] == 0`（`EMPTY`，`LEFT=2` 参与）；**先压 ctx 槽 8（`GetFilterPlayer`，对比 E-0269 补记九 `ForForce` 槽 11 `GetEnumPlayer`）调 `filter->vt[+0x78]()` 再弹槽 8，之后才判联盟**（非盟友槽也触发 `filter` 回调）；联盟方向为 **`0x6f1c4fe0(cand_slot, ref_slot)`＝`IsPlayerAlly(cand, whichPlayer)`**（候选者对参考玩家的 `ALLIANCE_PASSIVE` 位，单向结盟时不对称）；mode 1 需真、mode 2 需假；`whichPlayer` 可为 12..15 中立槽。15 组真字节向量全过。

### Q3 水面两名（E-0314 增补一，契约 T6）
- 目标单例：`[0x6fbee158]`（`CTerrain*`，`size=0x22f0`，懒建 via `0x6f771060`→`CTerrain::ctor@0x6f70be00`）。
- `SetWaterBaseColor(r,g,b,a)@0x6f1f7d60`（`0x6f1ef16c`）→`0x6f76f890`→`0x6f73d9d0`：各通道**无 `[0,255]` 钳位**，直接 `& 0xFF`（`movzx reg, al`）打包为 `((a&0xFF)<<24)|((r&0xFF)<<16)|((g&0xFF)<<8)|(b&0xFF)`（`0xAARRGGBB`，小端 `[B,G,R,A]`）写 `[CTerrain+0x324]`；ctor 默认值 `[0x6fb6a508] = 0xFFFFFFFF`；下游读方见 E-0300（`FUN_6f72f6e0@0x6f72f71b`、`FUN_6f7425e0@0x6f74267e`）。两通道负结论证为全盘唯一运行期写站。
- `SetWaterDeforms(val)@0x6f1f7da0`（`0x6f1ef180`）→`0x6f76f8a0`：原样写 32 位 `val` 至 `[CTerrain+0x73c]`（不做 `!=0→1` 归一化）；ctor 默认值 `0`；下游门控为 `FUN_6f72f790@0x6f72f7cb`（`cmp [edi+0x73c], 0; je skip`），控制是否把 `CTerrainDeformation` 高度（`0x6f725ca0(0)`→`0x6f727660`）叠加至水体顶点 Z。两通道负结论证 `0x6f76c650` 为全盘 0 调用/0 指针引用的孤立死函数，本链为唯一可达运行期写站。

### Q4 地址冲突终裁（不改 `native_table.rs`，列勘误候选）
- `crates/war3/src/jass/native_table.rs` 四址全对：`StringHash=0x6f1f8470`、`S2I=0x6f1f33c0`、`ForceEnumAllies=0x6f1e0d10`、`ForceEnumEnemies=0x6f1e0d50`（经主注册块 `0x6f1e9a50`、序言 `0xcc+55 8b ec`、IAT `Storm.dll!#590`／`MSVCR120.dll!atoi` 及 `uc_emu32` 12/12 确证）。
- `docs/evidence/e0328.md` 叙述 4 处地址（`0x6f1f8450`／`0x6f1f3390`／`0x6f1e0f40`／`0x6f1e0fc0`）实为邻近函数体中段或未注册助手，列勘误候选（归并入 `U-M17`）。

## 实现范围

- **纯取证窗，零 `crates/` 改动**（不碰 `native_table.rs`、`tests/common/native_ledger.rs` 或任何行为码）。
- 产出文件（9 项）：
  1. `evidence/parsers/probe_e0328_e0314_remain7_static.py`
  2. `evidence/parsers/probe_e0328_e0314_remain7_emu.py`
  3. `evidence/summaries/e0328-e0314-remain7-static.txt`
  4. `evidence/summaries/e0328-e0314-remain7-emu.txt`
  5. `docs/evidence/e0328.md`（仅文末追加增补二）
  6. `docs/evidence/e0314.md`（仅文末追加增补一）
  7. `docs/EVIDENCE.md`（仅改 E-0314、E-0328 两行）
  8. `docs/TRACKS.md`（仅改 TR-BATTLE 对应句）
  9. `.zcode/plans/battle-parity-ledger.md`（文末追加 R84）＋本任务记录 `.zcode/plans/battle-remain7-ev-20261204.md`

## 未决项与待裁决项

- **已闭合**：`E-0328` `U-M9`、`U-M11`；`E-0300` 增补十二中 `[ctx+0x73c]` 语义（`SetWaterDeforms` 门控）。
- **新登/沿留非阻塞未决**：
  - `U-M11-A`：原版 `GetAttacker`/`GetRescuer` 对槽 5 为空不做判空（假定配对事件必同时压槽 4 与槽 5）；消费写码窗在 Rust 侧遇到槽 5 空可安全返 `0`（零未定义行为）。
  - `U-W1`（`E-0314` 增补一）：水面像素着色与顶点网格实际渲染面按任务书边界不碰（仅到 `CTerrain+0x324/+0x73c` 写站、默认值及下游入口门控）；真机/运行期验证为零。
- **待后续文档勘误批裁决（非阻塞，用户不在线已记录）**：
  1. `docs/evidence/e0328.md` 四处旧叙述地址笔误（`StringHash 0x6f1f8450→0x6f1f8470`、`S2I 0x6f1f3390→0x6f1f33c0`、`ForceEnumAllies 0x6f1e0f40→0x6f1e0d10`、`ForceEnumEnemies 0x6f1e0fc0→0x6f1e0d50`）已列为 `U-M17` 勘误候选，不改 `native_table.rs`；是否在文档勘误窗原地修订或维持增补勘误表由用户/账目窗裁决。
  2. `docs/evidence/e0269.md` 补记八记 `GetConstructingStructure`/`GetCancelledStructure` 尾跳 `0x6f1e4e5f`，零桥实测真目标为 `0x6f1e5e10`（`GetTriggerUnit`），已列勘误候选（本窗按红线未碰 `e0269.md`）。

## 验证结果（聚焦口径——纯取证零行为代码，按项目纪律不跑全量）

1. `python -I evidence/parsers/uc_emu32.py testdata/WarcraftIIIFrozenThrone/Game.dll --selftest`：`10/10 PASS`
2. `python -I evidence/parsers/probe_e0328_e0314_remain7_static.py --check`：`PASS=175/175 FAIL=0 sha256=67ff878a5be2c76e64174f410a799f460cbe2ce29b3a5e4844ed9824f33aa681` / `DOUBLE-RUN: ALL-MATCH`
3. `python -I evidence/parsers/probe_e0328_e0314_remain7_emu.py --check`：`PASS=73/73 FAIL=0 sha256=d9549303a665319800c248d144da5b4d27261a145b37ed12c98f19d2281ca423` / `DOUBLE-RUN: ALL-MATCH`
4. `cargo test --workspace --test evidence_index_format`（工具链 `D:\c-migrated\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin`）：**5 passed; 0 failed; 0 ignored**（0.02s）
5. 真机/运行期验证：零（本机禁止无批准启动/attach War3.exe；纯静态＋Unicorn 真字节取证窗）。
6. 提交号：待落库后记录于收班报告（落库走 `window_stage.py commit`，共享档使用 `HEAD + 本窗增量` blobfile，零卷入他窗在途改动）。

