# 任务记录：menu-CAMPFADE-W 可写刀「Campaign 淡入淡出精灵装配」消费落码（2026-12-20·menu 台账 R514）

## 目标

消费 R513 取证闭合面（提交 4f420c39e＝MENU-CAMPLOAD-EV）：`docs/evidence/e0270.md`
「增补·MENU-CAMPLOAD-EV」事实⑥＋消费指引——menuflow 屏 7 装配 `SlidingDoors` 帧
（`[+0x3d4]`＝`Campaign-Fade.mdl` 淡入淡出过场精灵）为独立精灵模型，
`timers.rs::sync_timer_media_for_screen` 屏 7 臂按站级序列请求换接真实媒体时长，
并同步勘正 `[+0x3d4]`「3D 场景精灵」旧注记。纯消费，零新 REA job，零 War3.exe 启动/attach，
零运行期探针，零视觉判读，零 unicorn/执行台。序列发射面（精灵旗/序列播放的渲染侧）不在本刀
（R513 沿留③，渲染域窗）。

## 开工对账

- `git fetch`：首两路瞬态失败（代理 TLS eof／直连 Connection reset），后台换路循环第 2 次
  （代理路）成功 → `HEAD == origin/main == 4f420c39e`，零领先零落后。
- 台账末节现读 R513 → 取 **R514**（「第514轮」全库零命中）。件名谱 `campfade`：`git ls-files`
  与 `.zcode/plans/` 均零占用。
- 任务面消费核：`git log --all` 无 campfade 提交；`docs/tracks/tr-glue.md` 可写刀行仍为
  「待写码窗认领」；ListSessions（`CAMPFADE`／`Campaign`）同面并行窗零命中（命中的两窗为
  12-09／12-11 已收班 idle 的旧窗）→ 未被消费。
- 基准哈希：`testdata\WarcraftIIIFrozenThrone\Game.dll` sha256
  `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` ✔（certutil 形式核）。
- 盘面他窗在途件（零触碰零卷入）：`M evidence/parsers/probe_render_sdbhost20_ev.py`、
  `M evidence/summaries/render-sdbhost20-ev.txt`、`?? evidence/parsers/probe_e0328_cinegate_ev41.py`、
  `?? evidence/summaries/e0328-cinegate-ev41.txt`。

## 证据 ID 与依赖（查库先行，全部在库引用，零重复取证）

- **E-0270 增补·MENU-CAMPLOAD-EV 事实⑥**（`docs/evidence/e0270.md`；探针
  `evidence/parsers/probe_menu_campload_ev.py` 117/117，摘要 `evidence/summaries/menu-campload-ev.txt`
  sha256 `927571ab4182aa381cdadf672a67d94690527f02c97386286f711a02ac8584dc`）：
  - 槽身份：生效 `UI\FrameDef\Glue\CampaignMenu.fdf`（War3xLocal.mpq 3040B·sha256 `64466afb…9334`；
    基档 war3.mpq 16778B 两帧声明逐行恒等）＝`Frame "SPRITE" "SlidingDoors" { BackgroundArt
    "UI\Glues\SinglePlayer\Campaign-Fade\Campaign-Fade.mdl", SetAllPoints }`；资产 `Campaign-Fade.mdx`
    生效 War3Patch.mpq 1752B（sha256 `1d4df41b3d2ae0791501f73d3e27caf63c394c723da146f15e8c0c7fdf276c4f`；
    `.mdl` 四档全缺）；SEQS 恰 3 条＝`[0,'Birth',0,1000]`／`[1,'Stand',1333,1667]`／`[2,'Death',2000,3000]`。
  - 写方唯一：slot55 `FUN_6f2bc760` 站 0x6f2bc7e0 `mov [edi+0x3d4],esi`（查名→AddRef→旧值 Release）。
  - 站级序列请求（探针 SEQ 机器读数，`lea edx,[ebp-X]`＋`push 0`〔旗〕＋`push 1`〔个数〕→
    `call 0x6f186590`）：
    | 站 | `mov [ebp-X], N` | call 站 | 后续 |
    |---|---|---|---|
    | 入场跟进体 `FUN_6f2e2690` | 0x6f2e26b6 `[ebp-4],2` | 0x6f2e26cb | 0x6f2e26df `fstp st(0)` 时长弃→0x6f2e26f8 `0x3a83126f`(0.001f)→arm 0x13 |
    | Back 拆卸支 `FUN_6f2ce650` | 0x6f2ce6ea `[ebp-0xd48],1` | 0x6f2ce705 | 0x6f2ce710 `fstp [ebp-0xd48]`→arm 0x15 delay=返回时长 |
    | 进任务尾 `FUN_6f2ce650` | 0x6f2ced22 `[ebp-0xd50],1` | 0x6f2ced3d | 0x6f2ced48 `fstp [ebp-0xd50]`→arm 0x14 delay=返回时长 |
    | 延迟路 `FUN_6f2ee7a0` | 0x6f2ee968 `[ebp-0x76c],0` | 0x6f2ee983 | 0x6f2ee988 `fadd [0x6f95179c]`(0.2f)→arm 0x13 delay=返回时长+0.2 |
  - 与 3D 背景链分立：3D 背景＝`CampaignBackdrop(+0x400)` 精灵（请求 `[ebp-0xd4c]`={0}、{2}），
    本刀零触碰。
- **E-0306**（`docs/evidence/e0306.md`；产品 `crates/war3/src/seqreq.rs`＝`FUN_6f186590` 转录体）：
  - 事实⑦：形＝`FUN_6f186590(精灵=ECX, EDX=&ids, 栈=(个数, 旗))`。
  - 事实③：胶合词表 26 词（`GLUE_WORD_TABLE`：birth=0／death=1／stand=2）。
  - 事实⑧：「站 ids {2}…按事实③：2＝**stand**…（非单位路表的 Death）」。
  - 事实⑲：匹配核（`FUN_6f1828e0` 打分＋`FUN_6f182ce0` 最大化＋主词必中门）。
  - 事实⑭：「关键序列 id 集合 Death={1}、Birth={0}、Stand={2}…**返回值＝选中序列的时长**…
    ——**序列号≠胶合 id**」。
  - 事实㉑：请求返回值取首候选时长。
- **E-0270 事实②⑤**（`FUN_6f7c0480` 布防原语：`0.0<delay` 建柄、先拆旧柄、`delay<=0.0` 停摆臂；
  `0x13` 族显式 `+0.2s`）——既有产品面 `glue/evtrt/timers.rs`，本刀零改动。
- **E-0149 事实④**：`FUN_6f2e2690` arm tag 0x13 @`0x3a83126f`=0.001s——既有
  `CAMPAIGN_ENTRY_ARM_DELAY_SECS`，本刀零改动（不随媒体）。
- **E-0243 §②**（`fdf/slot55/tables_ext.rs::EXT_EXTRAS` 屏 7：`register_temps`
  `("SlidingDoors","SPRITE")`、`late_refcount_fields` `("SlidingDoors",0x3d4)`）——帧名/偏移单源。
- **E-0183**（`.mdl` 名→`.mdx` 资产扩展名切换；`assemble_logo_sprite` 先例）。
- **既有产品面**：`menuflow/runtime/timers.rs`（`query_corner_media_duration`／
  `sync_timer_media_for_screen`）、`glue/evtrt/dispatch.rs::dispatch_campaign_back`／
  `dispatch_campaign_scenario_load`、`menuflow/assemble/art.rs`、`seqreq.rs`。

## 证据内部对读（本窗核实·勘正候选登记）

R513 事实⑥与消费指引把各站 `{N}` 读作 **媒体序列序号**（「序号与代码所用 {0}{1}{2} 对合」，
故 `(7,0x15)`/`(7,0x14)`＝「序列 {1}=Stand」0.334s）。逐条核机器读数：各站是
`mov [ebp-X], N` 后 `lea edx,[ebp-X]`——`{N}` 是 `FUN_6f186590` 的**请求 id 数组内容**
（E-0306 事实⑦），不是媒体序列号。按 E-0306 事实③⑭（词表 birth=0／death=1／stand=2；
「序列号≠胶合 id」）经匹配核：

| 站 | 请求 ids | 词 | 命中序列（媒体序号） | 区间 ms | 时长 |
|---|---|---|---|---|---|
| 入场跟进体 | {2} | stand | Stand（{1}） | [1333,1667] | 334ms（时长弃，不入表） |
| Back 拆卸支 | {1} | death | Death（{2}） | [2000,3000] | **1000ms** |
| 进任务尾 | {1} | death | Death（{2}） | [2000,3000] | **1000ms** |
| 延迟路 | {0} | birth | Birth（{0}） | [0,1000] | **1000ms** |

与 R513 消费指引的差异：`(7,0x15)`/`(7,0x14)`＝**1.000s**（R513 字面读法 0.334s）；
`(7,0x13)`＝1.000s＋0.2（两读法同值）。两份在档证据机械闭合（R513 站级 SEQ × E-0306 定谳
匹配核 × SEQS 直读），本刀落码＝把站级请求 id 原样喂产品 `SequenceQueue::submit`（即消费指引
指定的机械路径），不手推「取哪条序列的时长」；差异在 e0270.md 登记勘正候选（原文不代改，
归归属窗复核）。

## 证据契约 C-CAMPFADE-1

**装配**（`menuflow`，屏 7）：FDF `SlidingDoors` SPRITE 帧 `BackgroundArt` 直告 `.mdl`→链读
miss→扩展名切换 `.mdx`（E-0183）→MDLX 解析→`MediaSeqMeta::from_model`。帧缺席／开档 miss／
解析失败＝结构化行＋`None`（不猜）。

**时长源**（`SequenceQueue::submit` 首候选时长，与角层 `query_corner_media_duration` 同型）：
`(7,0x13)`←延迟路请求 {0}；`(7,0x15)`←Back 拆卸支请求 {1}；`(7,0x14)`←进任务尾请求 {1}。
模型缺席→各 0.0（如实落 `FUN_6f7c0480` 停摆臂）。入场跟进站 arm 0x13 用字面 0.001f（不随媒体，
既有码零改）。

**布防行为**（evtrt 既有机制，值随源换接）：Back→`0x13` delay＝时长({0})＋0.2；`0x13` 拆卸支→
`0x15` delay＝时长({1})；`0x13` 背景装配支→`0x14` delay＝时长({1})（U5「(7,0x14) 媒体时长
登记缺席→停摆臂」就此闭合）。

## 实现范围

写入面：`glue/evtrt.rs`（站级请求 id 常量）、`glue/evtrt/dispatch.rs`（注记）、
`menuflow/campfade.rs`（新·纯核）、`menuflow/campfade/tests.rs`（新·lib 单测）、
`menuflow/runtime/timers.rs`（时长查询＋屏 7 臂换接）、`menuflow/assemble/art.rs`（装配）、
`menuflow/assemble.rs`（字段初值＋装配步）、`menuflow/runtime.rs`（字段）、`menuflow.rs`
（挂 mod）、新套件 `tests/menu_campfade_e0270b.rs`、既有期望换接
`menuflow/tests.rs`（`campaign_back_button_two_hop_return` 两跳时序＋两处注释）、
`menuflow/campaign/tests.rs`（V5 注记一行）。不触 `seqreq.rs`、`cornerseq.rs`、
`campaign.rs` 行为码、`render/*`、`window.rs`、3D 背景链（`CampaignBackdrop(+0x400)`）。

公共项复用留痕：`chain_read`／`assemble_logo_sprite` 同型装配路／`MediaSeqMeta::from_model`／
`SequenceQueue::submit`＋`FLAG_REPLACE`／`EXT_EXTRAS`（帧名单源）／`TIMER_TAG_013_EXTRA_SECS`／
`CAMPAIGN_ENTRY_ARM_DELAY_SECS`。范围外候选（不抽取，登记备查）：`render/frameui/border.rs`
私有 `prop_str` 与本刀属性取串同形 3 行——跨模块私有，未抽取。

## 验收向量

- **V1 语料钉**：War3Patch.mpq 内 `Campaign-Fade.mdx` 1752B＋sha256 全等；`.mdl` 链四档全缺；
  SEQS 三条名/区间逐字段等于探针 PIN `ASSET.mdx_seqs`。
- **V2 请求 id 语义**：`GLUE_WORD_TABLE` 0=birth／1=death／2=stand；`sequence_id_set`
  `Birth→[0]`／`Stand→[2]`／`Death→[1]`；站级请求 id 常量＝探针 SEQ 机器读数 {0}/{1}/{1}/{2}。
- **V3 时长核**：`submit` 请求 {0}→1.000s、{1}→1.000s、{2}→0.334s；`timer_durations` 三站值；
  模型缺席→全 0.0。
- **V4 evtrt 布防链**（登记三值后）：Back→`0x13` armed=1.2s；拆卸支→`0x15` armed=1.0s 建柄；
  背景装配支→`0x14` armed=1.0s 建柄（非停摆）；入场跟进站 armed=0.001s 不读媒体表。
- **V5 装配＋sync 接线**（lib 单测·真实 `assemble`）：`campaign_fade` 在场、art/open_path/序列名
  钉值；`sync_timer_media_for_screen(7)` 后三键＝1.0／1.0／1.0；真实切屏两跳时序
  （0x13 deadline＝t+1.2 → 0x15 deadline＝+1.0 → 切回屏 4）。
- **V6 摘要钉复读**：`menu-campload-ev.txt` sha256＋`checks=117 pass=117`＋SEQS 行逐字。
- 同域回归：`menu_timer_wallclock_e0270`／`menu_nav_e0270_e0271`／`menu_all_screens_seq_e0306`／
  `menu_corner_seq_e0306`／`menu_campaign_scroll_e0322`／`menu_campaign_load_e0191`＋
  lib `menuflow`／`glue::evtrt`＋`evidence_index_format`。

## 未决项（登记移交）

- **勘正候选（归 R513 归属取证窗复核）**：e0270.md 增补节事实⑥「序号与代码所用 {0}{1}{2}
  对合」、勘正候选 2「(7,0x15)/(7,0x14)＝序列 {1} Stand 0.334s」、消费指引「时长(`{1}`)」——
  `{N}`＝请求 id（胶合词表），{1}=death→Death 1.000s；摘要件行 21/22 与探针检查句
  （`F2.mdx_seqs`「序号 0/1/2＝代码所用 {0}{1}{2}」）同源。
- 沿 R513 沿留原编号不自取：①`FUN_6f6e90d0` 内环／`FUN_6f6fe6d0` 内核（贴图域窗）；
  ②记录缓存三原语 own-body（0x6f76 域窗）；③`Campaign-Fade` 精灵实际播放/旗位渲染语义
  （渲染域窗）——本刀只装模型元数据与时长源，不建网格/纹理绘制面；④`FUN_6f2ebca0`／
  `FUN_6f2ebb80` own-body；⑤`vt+0xe8` 设模型槽／`FUN_6f0a1500`（帧域窗）。
- U1（`DAT_6fb69018` 首入屏 7 值域）/U2（`FUN_6f2ee7a0(-3)` 布防站）承 CAMPLOAD13-W 原样。

## 验证结果（定向口径；全量未跑〔多窗口令 2026-12-05〕）

- **新套件** `cargo test --workspace --test menu_campfade_e0270b`：**6 passed / 0 failed**
  （EXIT=0；语料在位未 skip）——V1 生效 `Campaign-Fade.mdx` 1752B＋sha256 全等＋`.mdl`
  四档全缺＋SEQS 三条逐字段｜V2 词表 id 0/1/2＝birth/death/stand＋`sequence_id_set`＋站级请求
  id 常量＋Game.dll 站级字节锚 21 枚（四站 `mov [ebp-X],N`／`lea edx`／`push`／`call
  0x6f186590`／`fstp`／`fadd [0x6f95179c]`）＋`[0x6f95179c]`＝0.2f 位型｜V3 站级请求时长
  1.000／1.000／0.334s＋零匹配 0.0＋**请求 1（death）命中媒体序列号 2（Death）**＋三站时长表
  ＋缺席全 0.0｜V4 evtrt 布防链（Back→`0x13` armed 1.2s→`0x15` armed 1.0s；背景装配支
  `0x14` 建柄非停摆；入场跟进站字面 0.001f 不读媒体表）｜V5 摘要身份钉＋行级 token｜V6 FDF
  生效档 3040B／基档 16778B sha256＋`SlidingDoors` 四行声明逐行恒等。
  - 首跑编译红一笔（自身面）：站锚数组长度标注 22、实列 21（入场跟进体 7／Back 拆卸支 5／
    进任务尾 6／延迟路 3）——手数错，改标注并写明分组计数。
  - 鉴别力说明：新套件与实现同批落笔，未做实现前红跑；V3「命中媒体序列号 2」与 V4「`0x15`
    armed 1.0s」对两种读法互斥——按 R513 字面读法（{1}＝Stand 0.334s）两断言必红。
- **lib 单测** `cargo test --workspace --lib -- campfade menuflow glue::evtrt`：
  **202 passed / 0 failed**（EXIT=0）——新 `menuflow::campfade::tests` 2/2（真实 `assemble`
  装配钉值＋`sync_timer_media_for_screen(7)` 三键＋与纯核 `timer_durations` 交叉核＋他屏同步
  不动＋模型缺席全 0.0）；`menuflow::tests` 43/0（含换接后的 `campaign_back_button_two_hop_return`：
  入屏 7 三键＝1.0→Back arm 1.2s→t=2.25 拆卸支 arm 1.0s→t=3.3 切回屏 4）；`menuflow::campaign`
  6/0；`menuflow::runtime` 5/0；`glue::evtrt` 41/0。
- **同域集成回归八套 64/0**：`glue_cases_e0144` 23/0、`menu_all_screens_seq_e0306` 5/0、
  `menu_campaign_scroll_e0322` 5/0、`menu_corner_seq_e0306` 7/0、`menu_nav_e0270_e0271` 9/0、
  `menu_sp_closure_e0329` 6/0、`menu_sp_pages_e0320` 4/0、`menu_timer_wallclock_e0270` 5/0。
  - 首跑 `menu_sp_closure_e0329::t1_c1_campaigns_w3p_ini_roundtrip_and_disk_gate` 红＝**环境
    既有红**（`write w3p: PermissionDenied code 5`——该测试直写 `std::env::temp_dir()` 根，本机
    TEMP 根直写被拦，与 w3p INI 落盘面相关、与本刀无关）；按在案配方把 `TMP`/`TEMP` 指项目
    子目录复跑即绿。后三套因首跑在此中断，同批复跑读数如上。
- `cargo check -p war3 --lib`：EXIT=0 **零警告**（首跑一笔 `query_campaign_fade_media_duration`
  dead_code——屏 7 臂改走该同型入口后消除）。
- rustfmt：叶子触及件 8 件 `--edition 2021 --check` 全 EXIT 0（`runtime/timers.rs`／
  `assemble/art.rs`／`menuflow/tests.rs`／`campfade.rs`＋`campfade/tests.rs`／新套件／`evtrt.rs`／
  `dispatch.rs`／`campaign/tests.rs`）；mod 根四件（`menuflow.rs`／`runtime.rs`／`assemble.rs`／
  `campfade.rs`）自身段零 diff（基线漂移在祖先链，本窗未跑写盘 rustfmt——避免递归重排他窗
  文件；`tests/common/*` 三件格式化前后 sha256 全等）。`runtime.rs`（`i/crlf`）未跑 rustfmt，
  盘面保持纯 CRLF（596→600 行尾成对）。
- 构建读数：三次测试构建 `Compiling` 均 ≤1 行（未整库重编）。
- **全量未跑〔多窗口令〕**。
