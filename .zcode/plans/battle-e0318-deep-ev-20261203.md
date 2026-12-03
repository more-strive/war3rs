# battle R74（2026-12-03 U3-EV 纯取证窗）：E-0318 增补一——深层体真字节闭合

## 窗口定位

- 轨道：**TR-BATTLE**，台账 `docs/TRACKS.md` battle 行＋`.zcode/plans/battle-parity-ledger.md`（注：任务书所指 `INDEX-battle.md` 不在本库，开工以这两处为轨道索引并核对末轮 R72）。
- 性质：**纯取证窗**——零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach；只用零桥 PE32＋Capstone＋`evidence/parsers/uc_emu32.py`（unicorn）真字节对拍通道。
- 轮号：开工基 `646291ca`，台账末轮 R73（HIT-EV）。开工查证 R70/R71/R72/R73 均已被占用，本窗取 **R74**。
- 证据归属：仅增补 `docs/evidence/e0318.md`（增补一），**不占新 E-ID**。
- 不触碰：`docs/evidence/e0213.md`、`e0325.md`（他窗在途改动，工作树 `M`）；`crates/` 全域；菜单线／`worldrender` 台账。

## 目标

闭合 E-0318 未决①④⑥⑦⑨与「消费注记一」登记的四项口径张力（Q1），并取 Q2/Q3 深层体：

- **Q1**（消费期四项终裁）：`GetUnitLevel` vs E-0308 英雄等级读源；`IsUnitAlly` 默认/边界联盟类型语义；`GetFilterUnit` 槽号与嵌套枚举栈恢复；`*Counted` 截断序与遍历早退规则（对齐 E-0327）。
- **Q2**（核心深层体与事件偏移）：`ShowUnit`/`GetUnitRallyUnit` SEH 真路径与异常边界；`UnitDamageTarget`/`UnitDamagePoint` 真参数传递与包字段；19 名事件取值器白名单口径复核。
- **Q3**（恢复/池/雾域/型别与商店）：`0x6f227cb0` 重建体、`0x6f222910` 池抽取体、雾域三谓词与 E-0323 格网对接、`IsUnitIdType` 分发、`IsUnitInTransport`、商店四核入口。

## 证据 ID 与依赖

- 消费/增补证据：**E-0318**（本档增补一）。
- 复用不重证：E-0308（`GetHeroLevel`→`0x6f667a20`）、E-0240/E-0257（伤害域入口与 `CGameState 0x6fbe4238`）、E-0263（FilterUnitEvent 槽 7）、E-0327（`ForceEnumPlayersCounted` 12 槽/独立计数/`-1` 不限）、E-0323（迷雾格网 `0x6f1c3010` 4×3 矩阵＋中立 `0xf000`）、E-0309（商店四核，与增补二重叠处只复引）。
- 目标二进制：`testdata/WarcraftIIIFrozenThrone/Game.dll`，sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针内钉，双跑复算）。

## 交付件

| 件 | 路径 | 结果 |
| --- | --- | --- |
| 静态探针 | `evidence/parsers/probe_e0318_deep_static.py` | **74/74 PASS**；stdout sha256 `60ef4744…6cb9c0` |
| 真字节探针 | `evidence/parsers/probe_e0318_deep_emu.py` | **130/130 PASS**；stdout sha256 `610440b8…392a2` |
| 静态摘要 | `evidence/summaries/e0318-deep-static.txt` | 79 行，内嵌 sha256 `60ef4744…6cb9c0` |
| 真字节摘要 | `evidence/summaries/e0318-deep-emu.txt` | 162 行，内嵌 sha256 `610440b8…392a2` |
| 证据增补 | `docs/evidence/e0318.md` 增补一 | 事实⑦–⑨＋勘正 K-5..K-8＋契约 V1–V6＋`unit_attrs/` 影响清单 |
| 索引同步 | `docs/EVIDENCE.md` / `docs/TRACKS.md` / `.zcode/plans/battle-parity-ledger.md` | 只加引用 token |

双跑纪律：两件各跑两遍，stdout 字节完全相同（静态 `60ef4744…`、真字节 `610440b8…`）。

## 关键技术结论（详见证据增补一）

- **SEH 体可原字节执行**：`uc_emu32` 的 `fs_base` 恒 0，`Machine` 建好后 `mem_map(0, 0x1000)` 可成功映射零页，故 `push -1 / push handler / mov eax,fs:[0] / push eax / lea eax,[ebp-0xc] / mov fs:[0],eax` 与收尾 `mov fs:[0],ecx` 全部按原字节跑通，**无需站点钩子替换**（R00 三条断言锁该前提）。此前「零页不可映射」的印象来自错误时机调用，已勘。
- **软浮点 ABI 定谳**：`0x6f0529d0(ecx=dst, edx=&a, [esp+4]=&b) → dst=a+b, 返 dst`；`0x6f0528b0` 同形但 `xor b,0x80000000`＝减法；`0x6f8806a0(low,high,ctx)` 内部经 `0x6f199400` 取熵 → 写回 low 槽并返 low 指针。故池抽取体只需桩随机源，权重累计与阈值运算可**真字节真算**。
- **伤害包字段**：`+0x0=目标 unit`、`+0x4=[+0x24]`、`+0xc=flags`、`+0x10=*amount`、`+0x14=1<<(pid&31)`、`+0x18=全局 0x6fbb81d4`、`+0x1c=0`、`+0x20` **与调用方栈局部 `[ebp-8]` 同址**并被回填伤害类型。

## 未决项（本窗新登记／结转）

- ⑪（新）19 名事件取值器**真入口 VA** 未逐条钉（族内多数函数无 `55 8b ec` 帧指针开场，回溯搜索失效）；事件码白名单与字段偏移仍以静态跳表/比较链解码为准（Q2-25/Q2-26），真字节件覆盖事件泵与槽机制。
- ⑫（新）`UnitDamageTarget` 的 `1<<(pid&31)` 语义（玩家掩码 vs 其它位集）未与事件面字段对照；本窗只证其位算式与 `>=0x80000000` 无符号界。
- ⑬（新）`0x6f1fab70` 末实参 `<=0x18` 的语义边界（武器/护甲型别表宽）未展开。
- 结转：②⑤⑧⑩（池对象布局、型别掩码助手内部、`0x6f0527e0` 精确语义、`GetUnitRallyPoint` 包点体）。

## 实现范围

**零实现**。本窗只出证据与契约；`crates/war3/src/world_runtime/unit_attrs/` 一行未改，影响清单写在证据增补一「V 段」，由下一写码窗消费。

## 验证结果

- `python -I evidence/parsers/probe_e0318_deep_static.py` → 退出码 0，`-- 静态断言 74/74 PASS`。
- `python -I evidence/parsers/probe_e0318_deep_emu.py` → 退出码 0，`-- 真字节断言 130/130 PASS`。
- 两件各双跑，stdout sha256 相同（见上表）。
- `./war3rs.ps1 test` 聚焦：`cargo test --workspace --test evidence_index_format`（索引列字数/行序/链接）——绿后提交。
