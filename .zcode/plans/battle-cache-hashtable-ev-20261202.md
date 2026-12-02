# G1-EV 窗任务记录：游戏缓存／同步存储／哈希表 + 存档句柄序列化 native 面取证（E-0319）

- **日期**：2026-12-02
- **窗口角色**：G1-EV 窗（纯零桥取证，零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）
- **轨道**：TR-BATTLE；清除 `docs/matrix.md` §3.3 最大两块 0% 空白行：「游戏缓存／同步存储／哈希表」（45｜0｜45）与「存档句柄序列化 Save/Load*Handle」（77｜0｜77），共 122 native。
- **开工基线**：`git fetch` 后 `HEAD == 67b59a4bd4ac060b8b9975fc830082e87bcfe0ef`（main）。开工 `git status` 两未跟踪文件属并开地图列表窗：`evidence/parsers/probe_e0317_maplist_ui_emu.py`、`evidence/summaries/e0317-maplist-ui-emu.txt`（E-0317，零交集不触碰）。
- **目标二进制哈希核对**：
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致）
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（一致）
- **新登证据 ID**：**E-0319**。开工全库 grep：E-0316=EVIDENCE.md 末号；E-0317 被并开地图列表窗占用；**E-0318 于 16:16:40 被并开 U1-EV 窗在正式证据档 `docs/evidence/e0318.md` 认领**（先认领者保号，本窗让号）；E-0319/0320/0321 全库零占用。本窗认领 **E-0319**。
- **台账轮号**：`battle-parity-ledger.md` 开工末节 R52（E-0313）；并开 U1-EV 亦取 R53，本窗让轮号后提交时按 HEAD 顺延落 **R54**（提交前 `git fetch` 对账）。
- **REA 桥**：本窗零 job，全程零桥 capstone ＋ `uc_emu32.py`（真字节执行台），不查桥、不投 job、不触队列。

## 目标与四问

1. **Q1**：122 native 全量入口归档与机械分类（45+77 与 `Scripts/common.j` 对账），逐名反汇编入口 thunk/参数解析门（null 句柄/空串/类型校验）与内层核心目标地址；区分 GameCache 族、Hashtable 标量族（Int/Real/Bool/Str）、Hashtable 句柄族（Save/Load*Handle）、Flush*/Have*/Remove*、SyncStored*（仅记前端封装与发包边界，不展开 P3 网络层）。
2. **Q2**：`CGameCache` 内部结构与语义（InitGameCache 文件名规范化/去重/单例、SaveGameCache 与 E-0080/E-0092 交界、Store*/GetStored*/HaveStored*/RestoreUnit/Flush* 双层 key 大小写/覆盖/缺省/跨类型/RestoreUnit 还原边界）。
3. **Q3**：`CHashtable`（InitHashtable）内存布局与标量读写（哈希桶/父键+子键映射、Save/Load 标量、HaveSaved*/RemoveSaved*/Flush* 缺省/覆写/删/清桶语义、跨标量类型是否共享槽——真字节对拍定谳）。
4. **Q4**：77 名 Save/Load*Handle 通用机制与类型安全门（统一底层槽＋类型 tag / IsDerivedFrom 校验 vs 对象指针直存＋Load 时动态校验），`SaveAgentHandle`、引用计数、句柄销毁后 Load 行为、跨类型读取返回值——全部用 `uc_emu32.py` 真字节跑硬向量。

## 查库复用（先查库后取证，不重复取证；只引用不改他档原文）

- **E-0211**：122 native 入口地址与 JASS 签名（`native_table.rs`）；权威分类口径＝`native_coverage_audit_e0211.rs::family()`（本窗机械复现得 45/77 精确对上 matrix）。
- **E-0210**：SyncStore/SyncClear 五类型族发包链（子码 0xa006b..0xa0074/0xa006f/0xa0074；`FUN_6f22d320/3b0/440/4d0/560` 五型 Store+Clear 对；`FUN_6f22d4d0`→`FUN_6f252d50`→`FUN_6f24edb0`；SyncStoreString 收侧零消费站码级+泵级双证）——本窗只引用发包边界，不展开 P3。
- **E-0292**：句柄解析门形状（`FUN_6f1d0dd0`→句柄表 `[ctx+0x19c]+(h−0x100000)×0xc`→代理桶 `FUN_6f037350`/'lga+' 门）；vt+0x5c=延迟 PrRelation 请求登记槽（非即毁）。
- **E-0080/E-0092/E-0119**：存档会话格式（8B 块头 4×u16 {kind,seq,c1,c2}、zlib windowBits=15、AsyncFile 落盘链、读侧会话形态）——`SaveGameCache` 与本面交界只登记边界不重取。
- **E-0311/E-0313/E-0314**：高标准零桥静态＋`uc_emu32` 双探针双跑同哈希范例（结构、契约/未决/勘正/认领块）。

## 资源依赖（四档 MPQ 覆盖序 War3Patch(8) > War3xLocal(3) > War3x(1) > war3(0)）

- `Scripts\common.j`（War3Patch.mpq，166690 B，sha256 `9cb04da1c75dd300…`，E-0130 基线）：122 名 native 声明机械对账。

## 零桥读数草稿（待探针机械钉定；探针为唯一入档口径）

- **统一底层**：Hashtable 句柄解析 `FUN_6f1cf9d0`（null→0 门）、GameCache 解析 `FUN_6f1cf890`、存储上下文 `FUN_6f1c31a0`（会话 `[0x6fbe4238]+0x404` 懒建），槽 id `[obj+0x24]`。
- **标量写读**：`FUN_6f22c6b0`(int)/`6f22c6e0?`(real)/…写，`FUN_6f22c…` 读；GameCache 双层 key 经 `FUN_6f050d00`(mission 串 intern)+`FUN_6f0516f0`(key 串 intern)。
- **Save/Load*Handle 77**：67 名各有独立核心（`0x6f1d1910` 起步长 0x50，至 `0x6f1d2db0`），10 名（FogState/Image/Lightning/TextTag/Ubersplat × Save/Load）共享 `0x6f1f09c0`(Load)/`0x6f1f3a90`(Save) 无类型门核心；带类型门核心在 `FUN_6f1d1550`（复用句柄解析门后再验活）后才写 `FUN_6f22c470`。
- **命名勘正候选**：审计族内实际名为 `LoadStr`/`SaveStr`（非 LoadString/SaveString）、`HaveSaved*` 归 45 族、`Store*` 归 45 族；矩阵行以 native_table 机械名为准。

## 实现范围（本窗只交付证据，零行为码）

- 静态探针 `evidence/parsers/probe_e0319_cache_hashtable_static.py` → 摘要 `evidence/summaries/e0319-cache-hashtable-static.txt`（身份/122 名三方对齐/入口指纹/核心 call 聚类/底层与常量/RTTI/Sync 边界）。
- 真字节探针 `evidence/parsers/probe_e0319_cache_hashtable_emu.py`（依赖 `uc_emu32.py`，必要时 `e0319_rig.py` 替身桩）→ 摘要 `evidence/summaries/e0319-cache-hashtable-emu.txt`（Q1–Q4 硬向量，双跑同哈希）。
- 证据档 `docs/evidence/e0319.md`（契约 H1–H6/未决项非阻塞/勘正候选/认领块）。
- 台账与索引增量：`docs/EVIDENCE.md`、`docs/TRACKS.md`、`docs/matrix.md` §3.3 两行、`.zcode/plans/battle-parity-ledger.md` R54。

## 未决项（预期非阻塞，探针后定稿）

- U-1：Hashtable 桶内部布局/桶数组增长的运行期态（静态可定谳字段面，运行期容量填充待他机）。
- U-2：`FUN_6f22c470`/`6f22c6b0` 存储槽真实容器（会话内存，执行台用替身桩验证门序，不落实际分配器）。
- U-3：SyncStored* 收侧派发（E-0210 已定案零消费，本窗只记发包边界）。
- U-4：`SaveGameCache` 落盘往返（E-0080/E-0092 已定案，本窗只登记交界）。

## 验证结果（收尾回填）

- 待填：静态探针 PASS 数、emu 探针 PASS 数、双跑同哈希、`evidence_index_format` 5/5、提交 HEAD 与台账轮号。
