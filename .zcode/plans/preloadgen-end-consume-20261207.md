# 任务记录：E-0221 `PreloadGenEnd` 落盘契约消费写码窗（2026-12-07）

多窗口并行期本窗独立作业；全量未跑（多窗口令 2026-12-05）。

## 目标

让现有 JASS `PreloadGenEnd` 入口消费 E-0221 2026-12-07 增补登记的落盘字节契约
（未决3 闭合面），接入项目已有的预加载状态（`world_runtime::misc_ui_flow::flow_save::PreloadState`）
与文件输出边界，并用定向测试逐字节验证。原版零启动、零 attach、零运行期探针。

## 基准身份核对（开工实测）

| 文件 | SHA-256（实测=在档一致） |
|---|---|
| War3.exe | 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2 |
| Game.dll | e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a |
| Storm.dll | f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb |

## 证据 ID 与原始依赖（查库先行，全部引用既有证据，零新 REA job）

- **E-0221（主消费面）**：`docs/evidence/e0221.md` 2026-12-07 增补（未决3 闭合＋勘正一则）。
  - 摘要：`evidence/summaries/e0221-preloadgen-end.txt`（sha256 `fb0ed3ea…064f3db`，118/118
    双跑同哈希）——S1–S17；本刀逐字节消费 S5（格式串/CRLF 组成/全文件样例）、S14（数值链锚）、
    S16（写支结构站）、S17（AddRequest FIFO/查重/clear）。
  - 探针：`evidence/parsers/probe_e0221_preloadgen_end.py`（sha256 `dd1f5650…bfa750`）。
  - REA raw：`evidence/raw/out-20261207023045-e0221d-preloadgen-writer2-atui.json`
    （sha256 `603ed7ee…9b13e`；六体 6/6＋procedure_callers×2——本窗复读写支/FUN_6f216050
    伪码与零桥汇编交叉一致）。
- **E-0328（互链）**：`docs/evidence/e0328.md` §5.3（Preload* 8 名既有契约——本刀收窄
  PreloadGenEnd 半成品）、增补三（U-M3 静态半边闭＋尾行钉值；**「产品侧 generated_script
  契约以 e0221 增补为准」授权句**）、增补一（`[0x6f95668c]=1000.0f`、u32 修正表同址复核）。
- **E-0221 事实③**（native 注册面/AddRequest 入队机制）、**E-0098**（Storm!268 出口回调
  语义——机制背景）、**E-0322**（战役域无关，未触及）。

### 本窗零桥复读（capstone 本地直读，与探针断言交叉，哈希核对后进行）

End 体 `0x6f1f2110`（38B 全反汇编）、写支头 `0x6f2124e0..0x21258b`（strcpy/惰性开档门）、
取时站 `0x6f212632..0x6f212644`（`call GetTickCount→mov edx,[edi+0xc]→mov ecx,eax→call
FUN_6f216050→mov [ebp-0x438],eax`）、conv 体 `0x6f1550b0`（`add ecx,0xB6109100`＋`adc eax,2`）、
`FUN_6f216050`（0x60B 全身）、`_allmul 0x6f771a80`（快路 `mul ecx`+慢路 hi 项）、
`_aulldiv 0x6f772180`（快路两段 div；**栈槽方向核实**：dividend=[esp+0xc]=lo/[esp+0x10]=hi、
divisor=[esp+0x14]=10^7）、PreloadEnd 浮点管线 `0x6f212858..0x6f21288e`。

## 证据契约（落码面，字节级）

1. **End 体**：`[ebp+8]` JASS 串→FUN_6f0516f0 取 char*→**空名两道门**（取串结果零 ∨
   首字节零）→早退（不建文件不写）；否则 mgr 单例→写支（文件名 strcpy 入 0x104 栈缓冲
   ——无界拷贝形状=沿留，产品不复制该缺陷）。
2. **写序**（Storm!548 每写自动追加通道 CRLF，常量 0x150433ac=`0d 0a 00`）：
   - 头行 `0x6f970ccc`＝`"function PreloadFiles takes nothing returns nothing\n"`
     （串内 LF＋通道 CRLF）；
   - 逐条 `0x6f970d04`＝`"\tcall Preload( \"%s\" )"`——**条目序=AddRequest FIFO**；
     **唯一转义 `\`→`\\`**；源界 `min(strlen,0x104)`、目的位 `>0x102` 停
     （可完成终止于 0x103 的转义对）；空表仍写骨架（`[mgr+8]≤0` 跳循环）；
   - 尾行 `0x6f970d1c`＝`"\tcall PreloadEnd( %.01f )"`（precision=1）；
   - 收尾行 `0x6f970d38`＝`"\nendfunction\n\n"`（＋通道 CRLF）；
   - 收尾：Storm!545 flush→Storm!541 关档（h≠0 门）；CREATE_ALWAYS 截断。
3. **AddRequest**（`Preload` native 入队路径）：FIFO 尾插；查重=intern 等值→Storm!508
   **大小写敏感**内容等值；命中整条跳过、序不变。
4. **计时链（本窗字节定谳，详见下方勘误候选）**：conv `0x6f1550b0`＝
   `(t + 0xB6109100, 进位→hi=2+CF) × 10^7` ＝ `(t + 0x2_B610_9100) × 10^7`
   （0x2B6109100=11644473600＝1601→1970 FILETIME 纪元秒差——**秒→100ns 换算器被喂
   GetTickCount 毫秒**，原版怪癖在档）；`FUN_6f216050`＝64 位差（偏置精确相消）→
   `_aulldiv` 无符号 ÷10^7 → **EAX=商低 dword**；writer 管线 `cvtdq2pd →
   addsd [修正表 {0.0,2^32}@0x6f9517c0] → cvtpd2ps → divss [0x6f95668c]=1000.0f →
   cvtps2pd → vsprintf "%.01f"`。

### 勘误候选①（S14 数值模型，归取证窗复核）

`×10^7`（conv）与 `÷10^7`（_aulldiv）在 64 位差中**精确相消**（偏置亦相消；乘积
≤1.6e17 < 2^64 无溢出；除法无余数截断）——商=now−start 恰好还原。故机械真值：
**写入值 = u32(GetTickCount 差) → f64 → f32 ÷ 1000.0f ＝经过秒数**。
详情档/e0328 增补三/摘要 S14 的「N = u32(d×10^7)/1000.0」与五向量（100ms→`1000000.0`、
500ms→`705032.7`…）是对 ÷10^7 步骤的**误建模**——探针 S14 的 PASS 行是「模型 vs 手算
期望」的自洽核（probe_e0221 第 194–196 行 `value_str`），非真机对拍。换行/反斜杠/
格式串字节全部与 S5 对上，唯计时模型相斥。本刀按原始字节链落码，勘误候选登记归
取证窗复核（本窗零 REA job 不代裁）。

### 验收向量（Python 位精确管线独立计算，非复用产品代码）

| now−start (ms) | 期望盘上串 |
|---|---|
| 0 | `0.0` |
| 100 | `0.1` |
| 500 | `0.5` |
| 1500 | `1.5` |
| 5000 | `5.0` |
| now=100,start=200（回绕形状） | `2133437.2` |
| now=0xFFFFFFFF,start=0 | `4294967.5`（f32 升 2^32 的形状） |
| 300000 | `300.0` |

S5 全文件样例（entries=`[Trigger1.w3m, a\b.blp]`、delta=500ms）按上述模型换值后：

```
function PreloadFiles takes nothing returns nothing\n\r\n\tcall Preload( "Trigger1.w3m" )\r\n\tcall Preload( "a\\b.blp" )\r\n\tcall PreloadEnd( 0.5 )\r\n\nendfunction\n\n\r\n
```

## 实现范围

1. `world_runtime/misc_ui_flow/flow_save.rs`：
   - 常量：`PRELOAD_GEN_ITEM_FMT`/`PRELOAD_GEN_END_FMT`/`PRELOAD_GEN_FOOTER`/
     `PRELOAD_GEN_CHANNEL_EOL`/`PRELOAD_ENTRY_SRC_CAP(0x104)`/`PRELOAD_ENTRY_DEST_GUARD(0x102)`/
     `PRELOAD_END_EPOCH_BIAS(0x2_B610_9100)`/`PRELOAD_END_TICK_SCALE(10^7)`/
     `PRELOAD_END_U32_FIX(2^32)`（既有 `PRELOAD_GEN_HEADER`/`PRELOAD_END_SCALE` 复用，
     后者 doc 注明两用途同址 0x6f95668c）；
   - 纯核：`escape_preload_entry`（有界转义环）、`preload_end_value`（conv/差/÷/修正/f32
     管线）、`build_preload_gen_script`（完整文件字节）、`preload_gen_path_ok`＋
     `write_preload_gen_file`＋`PreloadGenWriteError`（宿主落盘边界）；
   - `PreloadState` 新字段：`gen_start_tick: u32`（`[mgr+0xC]`，0 初值）、
     `gen_dedup_skips: u32`、`gen_empty_name_rejects: u32`；
     `preload()` 加查重跳过；`preload_gen_start(now)`／`preload_gen_end(filename, now)`。
2. `script_runtime/misc_ui_flow_natives/flow_save.rs`：`PreloadGenStart`/`PreloadGenEnd`
   两臂接显式注入钟；空名门先于取钟（机械序——取时站在写支体内）。
3. `script_runtime/tick_exec.rs`＋`tick_exec/state.rs`：`preload_clock_ms: Option<u32>`
   注入面（缺省 None＝结构化拒 `PRELOAD_CLOCK_UNWIRED`，禁静默 0）＋`set_preload_clock_ms`。
4. `world_runtime/misc_ui_flow/mod.rs`：导出新符号。

## 产品安全边界（显式登记，非原版行为）

- 落盘目标根由宿主显式给定（生产接线点=预载输出目录；**不接原版 exe 目录/CWD**——
  U-M3 动态半边运行期沿留）；`filename` 经 `preload_gen_path_ok`（复用 0x6f1e2580
  检查器拒 `..`/`:`＋起分隔符拒）过检才落盘——原版透传面（0x150297b0 盘符/反斜杠→
  CWD 相对）为重放登记项，产品不越界。
- 截断语义＝`std::fs::write` 清零重写（CREATE_ALWAYS 同面）；测试用受控临时目录，
  不触原版安装目录。

## 未决项（交接取证窗/他机）

1. **S14 数值模型勘误候选**（上方①）——归取证窗复核 e0221.md/e0328 增补三/摘要 S14；
   本窗按字节链落码，不代裁。
2. `%.01f` 精确 tie 舍入方向（MSVCR120 vsprintf 对二进制精确 x.x5：half-even vs
   half-away 未对拍）——非 tie 向量已全覆盖；归真机对拍。
3. Storm!587 写通道初始化全局 `[0x15055214]` 写方（587==0→整写弃、不建文件）——
   E-0221 沿留 2；产品按「通道可用」承载并在此登记。
4. 写支文件名缓冲无界拷贝（>260B 越界写形状）运行期后果——E-0221 增补沿留 1
   （产品用有界结构，不复制越界）。
5. clear 后 mgr+4 尾指针悬挂、clear 额外两站（0x6f20ff7b/0x6f2265f5）——E-0221 增补
   沿留 5（Vec 模型不复现悬挂）。
6. `PreloadEnd` 数值 JASS 语义读法（E-0221 原未决 4）——运行期对拍归他机/harness。
7. **原版落盘对拍（真机文件字节）归 harness/他机**——本刀验收向量=字节链机械模型。
8. AddRequest 返回值语义未取证——产品 `preload()` 返回值保持「后缀门结果」旧口径。
9. **Storm!268 回调入队面产品未接**：原版队列条目还有「开档成功回调」通道（AddRequest
   无后缀门——S5 样例 `.w3m` 即此通道）；产品 `requests` 为单一模型面承载两通道，
   回调侧接线归 Storm 写通道/装载域后续窗。

## 验证结果（实际输出）

写码中发现并修正两则（如实记录）：

1. **转义容量修正**：首版测试按手推断「260 普通字符全保留」——被机器转录打脸：
   守护先于写逐字符成立 ⇒ 第 260 个普通字符被截（写前 dest=259>0x102），普通字符
   容量实为 **259**；转义对可完成终止于 0x103（130 对恰满 260 字节）。测试按伪码
   逐字符走查改正（`escape_preload_entry` 实现本身首版即正确）。
2. **队列两条入队通道建模**：S5 样例条目 `Trigger1.w3m` 过不了 E-0328 的 JASS
   `Preload` 后缀门——原版该条目来自 Storm!268 开档回调（AddRequest 无门）。产品
   `requests`＝管理器队列（pub 字段）：native 路径过门入队、268 回调路径（产品未接
   ＝登记未决）直入模型面；测试按通道语义入队。

分类改判（随刀）：`PreloadGenStart` 空参 `ArmedOk`→`ArmedReject`（未注入钟结构化拒
——禁静默 0，与 VersionSupported 表未注入同政策）；审计锁两处（`native_coverage_audit_e0211::
misc_ui_flow_e0328_six_families_classification` 与 `battle_misc_ui_flow_e0328_bridge::
empty_args_classification`）146→145 ArmedOk、reject 集合 +`PreloadGenStart`，注释随改。
全表锁 `whole_table_zero_unsupported...` 不锁 ArmedOk/Reject 分配（档内明示）零改动。

定向实跑（`cargo test -p war3 --test X`，工作树态；多窗口令——**全量未跑**）：

| 套件 | 结果 |
|---|---|
| `battle_preloadgen_end_e0221`（新） | **10 passed / 0 failed**（三连跑稳定；中途一次 flake＝两落盘测试共用临时目录并行竞争，拆 `-write`/`-boundary` 子目录后消除——如实记录） |
| `battle_misc_ui_flow_e0328` | 30 passed / 0 failed |
| `battle_misc_ui_flow_e0328_bridge` | 13 passed / 0 failed |
| `native_coverage_audit_e0211` | 15 passed / 0 failed |
| `world_entry_script_e0231` | 8 passed / 0 failed（语料零 PreloadGen 面零改动过） |
| `battle_event_payload_e0328` | 2 passed / 0 failed |
| `evidence_index_format` | 5 passed / 0 failed（工作树态） |

合计 83/83 绿、退出码 0。`cargo check -p war3`：Finished（22 条既有警告，非本刀引入，
与本刀文件无关）。LNK1104 风暴一次（共享 target 并行窗同抢）——按在档配方
`--no-run` 预热 1 轮收敛。

blob 纯度核对：`blob-EVIDENCE.md` 相对 HEAD 恰 2 行差异（E-0221/E-0328 行）、
`blob-TRACKS.md` 恰 1 行（TR-STORM）、`blob-e0221.md` 纯追加（HEAD 前缀字节比对）。
索引格式对 blob 复刻五测同逻辑校验 **4356/0 全绿**（段长 24/14·35·33；P0 窗先例同法
——工作树为陈旧基，测试跑不到 blob）。
