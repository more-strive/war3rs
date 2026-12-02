# B10-EV 纯取证窗任务记录：清剿 `ArmedReject` 核心 23 条拒因 ＋ 终裁 E-0314 K-1（2026-12-02）

> 窗口性质：**对局线纯取证窗**——零 `crates/` 行为码、零新 E-ID、零 REA job（全程零桥 Capstone ＋ `evidence/parsers/uc_emu32.py` 真字节执行台）、零 War3.exe 启动/attach。全部写回既有 E-ID 增补节。

## 1. 目标

1. **Q1｜E-0310 增补（U-S3）**：`GetOrderFlags@0x6f399290` 全尸与旗标来源；20 名 `IssueBuild*`/`IssueInstant*`/`IssueNeutral*`/`Group*Order*` 变体入口→下发体；`uc_emu32` ≥20 组真字节向量。
2. **Q2｜E-0309 增补（U-I3/U-I8/U-I9）**：`0x6f639b20` 过滤核（`ChooseRandomItem/Ex`）、`0x6f8806a0` 阈值生成体（`PlaceRandomItem`）、商店购买/出售链（扣金/扣木、距离门、库存槽与补货计时、满包落地/拒买）。
3. **Q3｜E-0308 增补（U-H1）**：`GetHeroProperName` 称谓分配器（`0x6f26c800`）、`Propernames` 读取体（`0x6f325590`）、入口→串返回体（`0x6f50b550`）。
4. **Q4｜E-0247 勘误终裁（E-0314 K-1）**：直读 `0x6fb593e0`/`0x6fb593bc` 原始 4 字节；真字节跑 `FUN_6f67ad90`/`FUN_6f65c480`/`FUN_6f4e4420`，终裁 `CUnit` 致死/早警阈值 `0.4f` vs `0.1f` 与 `0.001f` 容差带；给出勘误契约与受影响产品文件清单（留后续消费窗改码）。

## 2. 基线与身份

- 开工 `git fetch` 后 HEAD = origin/main = `38037ae0`（任务书基线 `38037ae0`，一致）。
- 目标 `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（实测一致）；`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（实测一致）。
- 工作区仅一个他窗未跟踪任务记录 `.zcode/plans/campaign-scroll-ev-20261202.md`（菜单 S6 窗，不碰）。
- 共享文件行尾：四证据档 / `EVIDENCE.md` / `TRACKS.md` / `battle-parity-ledger.md` 索引与工作区均纯 LF、HEAD blob CR=0。
- 收班对账（2026-12-03，中断恢复后）：`git fetch` 后 `HEAD=origin/main=64be3ff7`——期间他窗入库 P1-EV `fdb8b9a4`（R62）、M1-EV `2505d7cf`（R63）、U2-W `f50158f5`/`eb58b5f6`（R64）、W18-EV `64be3ff7`；本窗零新 E-ID 故零撞号，对局台账轮号顺延 **R64→R65**；他窗在途 `docs/evidence/e0213.md`（M，不碰）。
- 执行台：capstone 5.0.7；`uc_emu32.py --selftest` 10/10 PASS（unicorn 经 `.local/pylib` 回退加载）。

## 3. 证据 ID 与资源/REA 依赖

- 写回档：`docs/evidence/e0310.md`（增补二）、`docs/evidence/e0309.md`（增补二）、`docs/evidence/e0308.md`（增补一）、`docs/evidence/e0247.md`（增补三＝勘误）。
- 查库命中（只引用不重裁）：
  - **E-0250 能力段＋事实I**（`evidence/summaries/e0250-mov-contract.txt` L107-128）：`FUN_6f399290(orderid)` Ghidra 伪码在库——**非静态表**，是按（单位，发令玩家 `FUN_6f17a710`，订单 id）的哈希查找（`[unit+0x1a4]` 桶基 / `[unit+0x1ac]` 掩码，节点 stride `0xc`：`+0`=player、`+5`=id、`+6`=旗标；未命中返 0）；Group 广播带 `FUN_6f21d0a0`（CMoveReq 装配体）→`FUN_6f2110e0`→回调→`FUN_6f216530/600/6f2163f0`；native 门壳 `0x6f1e6d40/d80/dd0/e60/e10`。
  - **E-0256 L138**：`IssueBuildOrderById@0x6f1e8fd0`/`IssueBuildOrder@0x6f1e8fb0`→`FUN_6f1fae10(id)`。
  - **E-0211 `evidence/summaries/e0211-natives.txt`**：20 变体与物品/英雄 native 的入口地址与签名。
  - **E-0278**（`e0278-melee25.txt` L1129、`e0278.md` L129）：`FUN_6f399290` 在 UI 下单带的调用形。
  - **E-0314 K-1**：`DAT_6fb593e0` 盘面 `0x3ecccccd`（21 处 .text 引用全读形）。
  - **E-0247 事实面＋crossnotify 摘要**：`DAT_6fb593bc=0.1f`（0xd01e6 增益监听者）、`DAT_6fb593e0` 被记作 0.1f（单位自挂早警臂）。
- 任务书前提勘正（以证据为准）：Q1 所称「`GetOrderFlags` 静态/构造初始化表」按在库伪码不存在，按本窗真字节也不存在——旗标来自 `CGameUI[+0x3c8]` 命令栏（`CCommandBar`）内的运行期哈希表（非单位实例；E-0250 摘要 L107–108 把宿主与节点字段注解错，勘误建议入 `e0310.md` 增补二），真空洞＝**写方与各位语义**（本窗按此取证，结论见 §5）。

## 4. 实现范围

- 零 `crates/` 改动（`git status` 全程无 `crates/` 路径；按纯取证窗聚焦口径不跑全量）。
- 新增探针两件＋摘要：`evidence/parsers/probe_e0310_e0309_e0308_e0247_closure.py`（静态件：契约函数指纹 178／绝对数据格 113／注册站实参机械解码；sha256 `9666d7a1…870df2`）、`evidence/parsers/probe_e0310_e0309_e0308_e0247_closure_emu.py`（真字节件；sha256 `656011de…dfc860`）→ `evidence/summaries/e0310-e0309-e0308-e0247-closure.txt`（sha256 `e4e6ebd4a6824976fda6790e8dbf2e256effd2221088fcc59f2acfe1e3b68d1d`）。
- 回写四证据档增补节（纯增量，零删除行）：`docs/evidence/e0310.md` 增补二（U-S3）／`e0309.md` 增补二（U-I3·8·9）／`e0308.md` 增补一（U-H1）／`e0247.md` 增补三（K-1 勘误）。
- 共享文档（以 `git show HEAD:` 字节体＋本窗增量构造，`路径=blob` 通道入库）：`docs/EVIDENCE.md` 四行增补列各加引用 token（E-0247／0308／0309／0310；开发列、状态列不动；索引头 327 不变）；`docs/TRACKS.md` 台账索引对局行改末节 R65＋`TR-BATTLE` 节新增一条；`.zcode/plans/battle-parity-ledger.md` 末尾追加 R65 节（+11 行）。

## 5. 结论与未决项

- **Q4｜K-1 终裁（E-0314 勘正候选成立）**：单位自挂 `0xd019f` 臂阈值＝`0.4f`（盘面 `[0x6fb593e0]=0x3ecccccd`），判据含容差带但半宽为 **`0.005f`**（`[0x6fbc5fd8]`，静态初始化器 `0x6f003450` 赋值）而非 `0.001f`；`0.1f`（`[0x6fb593bc]`）属增益监听者键 `0xd01e6`。判据 `fire = (near(old) ? armed≠0 : old > 0.4f) && (near(new) || new < 0.4f)`，`near(x)=|x−0.4f|<0.005f`；旧值带外且 `>0.4f` 时等价新值 `≤0x3ECF_5C29`。E-0247 本档「`DAT_6fb593e0=0.1f`」三处（L82／L126–127／L142）为笔误，原文保留、勘误入增补三。与 E-0314 的 `CDestructable`／`CItem` 内联门（`0.4f`＋`0.001f`）对象与判据体不同，两档各自成立。
- **Q1｜U-S3 闭合**：`GetOrderFlags` 非静态表，是 `CCommandBar` 运行期哈希表；旗标唯一来源＝`RegisterOrder`（首次注册者胜）；两外壳 50 注册站机械解码表、真实旗标表、两核逐位路由、20 变体入口族 157 项入档（契约 S7–S9）。
- **Q2｜U-I8／U-I9 闭合，U-I3 四面闭合**：阈值体公式、过滤核五谓词、商店 `'Asid'` 链全判据入档（契约 I7–I9）；**购买距离门不在 `'Asid'` 能力体内**，拆为 U-I14。
- **Q3｜U-H1 闭合**：`GetHeroProperName` 四段全链入档（契约 H7）；勘正本档 Q1 事实 5 的后缀表述（罗马数字、`"Default string"`）。
- **沿留／新增未决（详见各档增补节）**：E-0310 `U-S7..U-S13`；E-0309 `U-I14..U-I19`；E-0308 `U-H7`；E-0247 ⑦`armed` 位写方／⑧被截体内部／⑨两容差常数分工。
- **勘误候选（不改原档，留归属窗复核）**：E-0250 本档 L212／L215（`patrol=0xd0016`、`holdposition=0xd0019`、`AImove=0xd0014`）与摘要 `e0250-mov-contract.txt` L107–108 注解（宿主／节点字段／`0x6f17a710` 身份）；E-0269 L64–L66（`0x6f0527e0`＝软乘、`0x6f0529d0`＝软加，标签对调；`[0x6fb59398]` 运行期值 `0.001f`）；E-0247 主摘要 `ev-p2-crossnotify_master.txt` 同句（归属他窗）。
- **产品待改码（本窗零码，留后续消费窗）**：K-1 勘误契约——`crates/war3/src/entity_store.rs` L706–711／L718–732／L737／L1075／L1145、`script_runtime/trigger_events.rs` L205–208／L839–851、`world_runtime/receive_damage.rs` L55／L58／L98／L148–149／L879／L1294–1295（行号为 2026-12-03 提交前复核）；`terrain_widget/widget.rs` 不动。
- **未做**：运行期（真机）零验证；真字节件的替身边界见各档「替身边界」行（被截体只证实参序列与返回码，内部未跑）；全量 `war3rs.ps1 test` 未跑（纯取证窗零 `crates/` 改动）。
- **观察（未代录）**：`docs/TRACKS.md` 台账索引对局行的「末节／一行现状」此前停在 R63，未含 R64＝U2-W（该窗未回填此行）；本窗只加 R65，R64 留 U2-W 自决。

## 6. 验证结果

- **探针自检**：`python -I evidence/parsers/probe_e0310_e0309_e0308_e0247_closure.py --write` → `## 自检结果: 1077/1077 PASS（静态指纹 552 项＋真字节 525 项；失败 0）`；分节 ok＝Q4 28／Q2a 28／Q2b 88／Q3 78／N 39／Q1 264。`--write` 连跑两遍摘要 sha256 相同＝`e4e6ebd4a6824976fda6790e8dbf2e256effd2221088fcc59f2acfe1e3b68d1d`（`cmp` SAME）。
- **索引纪律**：`cargo test --workspace --test evidence_index_format` → `test result: ok. 5 passed; 0 failed; 0 ignored`，exit=0（工具链 cargo 1.100.0／rustc 1.100.0；`war3` lib 的 16 条 warning 为他窗既有代码，本窗零 `crates/` 改动）。
- **零行为码**：`git status --porcelain` 无任何 `crates/` 路径。
- **提交**：基 `64be3ff7`（提交前 `window_stage.py sentinel --fix` 报 `clean (index == HEAD tree)`、`git fetch` 后 HEAD=origin/main）；清单与哈希见 git log（标题含「B10-EV」）。
