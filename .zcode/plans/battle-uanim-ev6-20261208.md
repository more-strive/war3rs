# UANIM-EV6（2026-12-08 对局线纯取证窗·对局台账 R190）：R187（UANIM-W6）沿留五面清账定谳

- **开工核对**：开工拉取时 HEAD=`a21ecf06`→`9814dcdb`（菜单台账 R128/R129 落库；对局台账末节 R187=`68c74575` UANIM-W6）；收尾前复核 HEAD=`14feb542`（班中 INPUT-FHDRV-EV 落 R188 `f2d0c8ea`、Q8B-EV5 落 R189 `6869918a`、SPLAT-W4 落世界渲染 w44 第㉜轮 `14feb542`）⇒ 本窗按「先落保号/后到让号」顺延认领 **R190**。
- **目标二进制核对**：`testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（与 `docs/EVIDENCE.md` 基准身份一致）。
- **红线与通道**：纯取证窗——**零 `crates/` 触碰、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断/OCR**。开工查共享 REA 桥状态=`冷（驱动未运行，队列 2 任务）`，已先报用户，全程未预热未投 job，全部结论走零桥 capstone 5.0.7 字节直读＋`uc_emu32` 真字节执行对拍。主目录他窗在途件（`render/terrain_cliff_fallback/index_body.rs` 等）零触碰零卷入。

## 目标

对 `docs/evidence/e0336.md`「消费注记四（UANIM-W6，R187）」所列五项沿留完成静态字节与真字节执行定谳，交付可直接消费的落码契约（C-EV6-1..C-EV6-5）给后续纯消费写码窗：

1. **① ByName 接线**：定谳 `CreateUnitByName`/`CreateUnitAtLocByName` 的注册对、完整体（含 `jne` 后尾跳）、门序（交叉 E-0251/E-0253 §3）及产品归属与接线契约。
2. **② 共享体其余 30 方无尾站**：普查 `FUN_6f630f20` 全镜像调用方＋`FUN_6f65a140` 全 31 站 CFG 定界与全函数体后继动画请求。
3. **③ `FUN_6f1c3200`/`FUN_6f2651d0` 句柄注册深体与 `FUN_6f0527e0` 朝向链**：体级转录＋`param_2` 语义＋交叉 E-0211 增补V/E-0318 V5/E-0250 增补三·六·八＋`uc_emu32` 逐位对拍。
4. **④ 首帧环可见态**：完整静态时间线闭环＋`uc_emu32` 双组（经 `FUN_6f630f20` vs 直调 `FUN_6f65a140`）首帧选序对拍；运行期需他机配方项维持登记不取。
5. **⑤ `init 块` 真值缺省零登记**：复核 R124（UANIM-W4）与 R141（UANIM-EV4）两次裁定并作终裁。

## 证据 ID 与资源/REA 依赖

- **主归属条目**：**E-0336**（`docs/evidence/e0336.md` 增补（UANIM-EV6）节，不占新号）。
- **查库复用（零重复取证）**：E-0336（事实①–⑩、增补 EV3/EV4/EV5、消费注记一–四）、E-0332（请求环/序列初始化体 `FUN_6f183a30`）、E-0211 增补V（`evidence/summaries/e0211v-cfgmain-callees.txt`：`FUN_6f1c3200`/`FUN_6f2651d0` 伪码）、E-0250 增补三/五/六/八（`FUN_6f0527e0` `soft_mul`、`FUN_6f053df0` `soft_fmod`、`FUN_6f11fe70` `fold`、`FUN_6f667c10` `movetp` 9 档全表）、E-0251（`FUN_6f1d03d0` 玩家门）、E-0253 §3（`CreateUnitAtLoc` 薄转发）、E-0318（`e0318-unit-static.txt` ByName 入口表、V5 句柄登记）、E-0256（`FUN_6f3f0360` 训练完成）。
- **本窗零桥产物（双跑同哈希，`--check` 逐字节一致）**：
  - 静态探针 `evidence/parsers/probe_e0336e_uanim_ev6_static.py`（sha256 `8e8d58555c994408838d8357724f3aa31a8d8f92f13c7592f22d1cb5e2523d6a`）→ 摘要 `evidence/summaries/e0336e-uanim-ev6-static.txt`（49,562 B，**18/18 PASS**，sha256 `50ff93f7808886a9923c940d5ce3d93d4b5b9bd9dd901843247148d59199ce6e`）。
  - 执行探针 `evidence/parsers/probe_e0336e_uanim_ev6_emu.py`（sha256 `cea23c517588365596b63dbef8d99dac0d7545f256d0e60890fc33ff1a91320b`）→ 摘要 `evidence/summaries/e0336e-uanim-ev6-emu.txt`（4,552 B，**10/10 PASS**，sha256 `90a3f6a1e9c492fdfeec76d113d035fbb2dacd8b1ce6af43be4d7e5c7432caa7`）。

## 五面定谳与勘正要点

1. **① ByName 接线（C-EV6-1）**：
   - `CreateUnitAtLocByName`=`0x6f1defa0`（覆写 `[ebp+0xc]`→`jmp 0x6f1def50`）、`CreateUnitByName`=`0x6f1defd0`（覆写 `[ebp+0xc]`→`jmp 0x6f1deef0`）——**勘正 EV5 摘要行 594/607 两标签互反与 `jne` 处截断**。
   - 门序：`FUN_6f0516f0`+`FUN_6f1c2870`（null/miss→`-1`→返 `0`）**先于** `loc`/`player` 门；成功与 `CreateUnit`/`CreateUnitAtLoc` 100% 同漏斗、同三站请求集。
   - 归属：`q5_q6.rs:861-894` 现行 `CreateUnitByName`/`CreateUnitAtLocByName` 调 `core.create_unit_world_crate(...)` 漏登记 `mark_creation_station(h)` 且 `AtLocByName` 先判 `loc` 后判 `typed_unit_id`；下一纯消费写码窗须将 `mark_creation_station` 升为 `pub(crate)` 接入两臂并调整 `AtLocByName` 门序。
2. **② `FUN_6f630f20` 全 5 站 + 共享体 30 方普查（C-EV6-2）**：
   - **重大勘正（R187 沿留与 `units.rs:191-193`）**：`FUN_6f630f20` 全镜像恰 5 E8 / 0 E9 / 0 dw：`CreateUnit`（漏斗 4 名）、`CreateBlightedGoldmine`×2（`'ngol'`@`0x6f1dd93d` 隐藏＋`'ugol'`@`0x6f1dd965`）、`CreateCorpse`（`0x6f1ddab0@0x6f1ddaeb`，顺勘 `e0328.md` 行 90 `0x6f1dd9e0` 笔误）、`PlaceRandomUnit`（`0x6f222910@0x6f2229ef`）。**后三者均经 `FUN_6f630f20` 带尾站 `(4,0,0)`**，不属于无尾站集合；真直调 `FUN_6f65a140` 的 JASS native 创建入口是 **`RestoreUnit`**（`0x6f227d92`）。
   - `FUN_6f65a140` 全 31 站 CFG 定界 **31/31（0 UNRESOLVED）**（修复 `[20] 0x6f5b8e90` 因 `0x6f5b8c3f` 指令内 `0xCC` 字节伪切分→`CAbilityElementalFury::vt+0x428`）：其余 30 站中 **0 站带无条件 `vt[0x8c](4,0,0)`**，仅 2 站异形后继（`[10] FUN_6f52ce40` `'Aegm'` 条件 `(4,0,1)`、`[22] CAbilityExhume` 腐朽 `(2,0x200,1)`），余 28 站（含 `[01]`/`[25]` 全部一跳调用方）零动画请求。
3. **③ 句柄注册深体与朝向链（C-EV6-3）**：
   - `FUN_6f2651d0(obj, param_2)`：句柄基 `0x100000`、空闲栈 LIFO `[+0x184]`、幂等查 `[ecx+h*12-0xbffffc]==obj`（不递增 `[slot+0]` 不覆 `[slot+8]`）、挂 `0x80267` 监听；释放体 `FUN_6f26c6a0@0x6f26c6c8` 检 **`[slot+8] != 0`** 才自动调 `obj->vt[+0x5c]()`（`CreateUnit` 传 0、计时器传 1）。E1 4/4 真字节实证。
   - **术语/机制勘正**：`FUN_6f0527e0(&rad, &deg, 0x6fb5943c)` 仅是 `soft_mul(deg, 0x3c8efa35)`（度→弧度），不是归一；**真实朝向归一在下游 `FUN_6f10c720`**（`FUN_6f634ef0@0x6f634f3e`→`FUN_6f03d5c0`→`CPoPosCl::vt[+0x4c]`→`FUN_6f10c720`）：`|x|≥2π` 调 `FUN_6f053df0` (`soft_fmod`)、`x<0` 调 `FUN_6f0529d0` (`soft_add(+2π)`) 写 `[P+0x8c]`，再由 `FUN_6f11d440` 对齐 `[P+0xc8]`。E2 13 点全链＋4 点直调边界 0 ULP 对拍通过（含 `360°→0x40c90fda`、`-360°→0x35000000`、`+2π→0x35490fdb`、`-2π→0x40c90fdb` 软倒数表微段特性）。
4. **④ 首帧环可见态静态收尾（C-EV6-4）**：
   - `FUN_6f66c930@0x6f66ca86`→`FUN_6f634ef0@0x6f634f2a`→`FUN_6f6a0d80` 当场建 `[unit+0x28]` 精灵（S8.1/S8.2）→`0x6f66ceb9` `FUN_6f66b7b0(rec,1,1)`→`FUN_6f66c930` 后段与 `FUN_6f65a140` 尾段零动画调用→`FUN_6f630f20@0x6f630f51` 无条件 `vt[0x8c](4,0,0)` 截队至深 1 `[stand]`。
   - E3 真字节双组实测：经 `FUN_6f630f20` 组深 1 `[(0,4,[4])]` 首帧选中 `stand(4)`；直调 `FUN_6f65a140` 无尾站组深 2 `[(0x200,0,[0]),(0,4,[4])]` 首帧选中 `birth(0)`。
5. **⑤ `init 块` 真值终裁（C-EV6-5，推翻 R141 EV4 定谳）**：
   - **推翻 R141 EV4 §(六)「`[block+0x184/0x188]` 帧栈残留拷贝（未初始化域）」**：EV4 仅扫 `mov`，遗漏 `FUN_6f65aea0` 处 `0x6f65b0ad` (`d9 9b 84 01 00 00 fstp [ebx+0x184]`) 与 `0x6f65b0bc` (`d9 9b 88 01 00 00 fstp [ebx+0x188]`)！
   - 完整 SLK 链闭环：`block_6c`=`units\UnitData` `"movetp"`（经 `FUN_6f667c10`→`[rec+0x1a8]`）、`f2f8`=`units\unitUI` `"walk"`（`[rec+0x21c]`）、`f2fc`=`units\unitUI` `"run"`（`[rec+0x220]`）、`f280_bit4`=`units\unitUI` `"scaleBull"`（`[rec+0x1a4]`）；附证 K5 门 `[block+0x68]`=`units\UnitBalance` `"spd"`（`[rec+0x1d4]`）。仅类型表未命中时返 0/0.0f（E4 零替身真字节验证）。后续消费窗应以对象库 SLK 实值取代「缺省零登记」。

## 实现范围

纯取证窗，零代码改动。交付文件：
- `evidence/parsers/probe_e0336e_uanim_ev6_static.py`、`evidence/summaries/e0336e-uanim-ev6-static.txt`
- `evidence/parsers/probe_e0336e_uanim_ev6_emu.py`、`evidence/summaries/e0336e-uanim-ev6-emu.txt`
- `docs/evidence/e0336.md` 增补（UANIM-EV6）节
- 共享三文档（BLOBFILE 自 HEAD 字节构造）：`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/battle-parity-ledger.md`
- 本任务记录 `.zcode/plans/battle-uanim-ev6-20261208.md`

## 未决项（沿留）

1. 首帧环可见态运行期观察（`CreateUnit` 返回至首次 `FUN_6f182300` 绘制之间是否另有运行期回调介入，以及 E-0332 未决 4 首帧 delta 真值）——属运行期配方，归他机，本窗不取。
2. `CreateBlightedGoldmine` 产品侧当前仅记录单 `'ngol'` 而非引擎 `'ngol'`(隐)+`'ugol'` 双体（归 E-0253 域消费窗）。
3. `FUN_6f52ce40`（`'Aegm'` 缠绕金矿）条件 `vt[0x8c](4,0,1)` 与 `CAbilityExhume` 腐朽 `vt[0x8c](2,0x200,1)` 归对应技能域消费窗。

## 验证结果

- `python -I evidence/parsers/probe_e0336e_uanim_ev6_static.py --write`（双跑）＋`--check`：**18/18 PASS**，49,562 B，双跑同 sha256 `50ff93f7808886a9923c940d5ce3d93d4b5b9bd9dd901843247148d59199ce6e`，`CHECK MATCH`。
- `python -I evidence/parsers/probe_e0336e_uanim_ev6_emu.py --write`（双跑）＋`--check`：**10/10 PASS**，4,552 B，双跑同 sha256 `90a3f6a1e9c492fdfeec76d113d035fbb2dacd8b1ce6af43be4d7e5c7432caa7`，`CHECK MATCH`。
- `cargo test --workspace --test evidence_index_format`（直接在本窗新 `docs/EVIDENCE.md` 增量上实跑，日志 `.local/uanim-ev6-20261208/evidence_index_format.log`）：`EXIT=0`，**5 passed; 0 failed; 0 ignored**（增补新段 44 字 ≤ 50，行尾 CR 守恒 1=1）。
- **全量未跑（纯取证窗零 `crates/` 触碰；多窗口令 2026-12-05）**。
