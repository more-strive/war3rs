# MODEL-SNDX-ANIMLOOKUPS-W（2026-12-10）：已触发 MDX EVTS 音效事件 → AnimLookups 标签查找

## 目标

把「已触发的模型 EVTS 音效事件（`SNDX`+4 字符码）」接到 `UI\SoundInfo\AnimLookups.slk`
（X1 码 → X2 声音标签），交付真档可调用的解析入口；资源查表与事件解析接口两侧同窗补齐。
34bd6035（HEAD 前序）已接音频偏好门控，当前 `model::EventObject` 能解析 EVTS/KEVT 数据；
本窗不重做这两面，只补「查表 + 解析」。

范围外（归各自窗口）：AudioDirector 播放编排、menu 偏好、播放后端、地形渲染。

## 开窗核对

- HEAD `e92411614b11c49a9db373290e1adcab930e8274`（开窗时他窗在途：menuflow×3＋两个菜单测试＋
  一个计划档，本窗零触碰）。
- `testdata/WarcraftIIIFrozenThrone/War3.exe` SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`。
- `testdata/WarcraftIIIFrozenThrone/Game.dll` SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  （与 E-0279 登记值同）。

## 证据（先查库，零新 REA job）

- **E-0279 增补⑥**（e0279.md:142–147）：EVTS 名 `SNDX`+4 码；装载分派 `FUN_6f765130` 的 'SND' 臂
  `and eax,0xffffff`＋`cmp 0x444e53`＋`add ecx,4`＋`call FUN_6f33b210`；解析器首字符类别门；
  `FUN_6f04f160` 键；查 `FUN_6f3329f0`（宿主 `0x6fbe6094`）；命中 `节点+0x1c`=SoundLabel→`FUN_6f33b890`→
  `FUN_6f32da10`；装载体 `FUN_6f32f2c0`（路径 `0x6f98915c`）。
- **E-0279 增补⑦**（:149–154）：真档 AnimLookups 613 行/612 码/1 重复码（ALSD）；SND 码 863 命中 849；
  死亡钉 DPES→PeasantDeath／DFOO→FootmanDeath／DACO／DCEN／MDCL；Peasant.mdx EVTS 8 事件对象名。
- **E-0279 增补⑩⑪**（:170–183）：第二站 `0x6f76c6f0`（只认 'SND'，第四字符任意；SPN 臂安装）；
  解析器 E8 站恰 3；SPL/FPT 臂音频门。
- **E-0279 增补⑭**（:199–203）：表宿主布局 {+4 键偏移, +8 MRU 头, +0x1c 桶基, +0x24 掩码}；节点
  {+4 哈希, +0xc 链, +0x1c 标签}；GetOrAdd 头插、装载无条件插入不查重；查询沿链找 `[柄+4]==哈希` 取链头；
  真档全量扩容 11 次→8192 桶、链深分布、ALSD→末行、类别门六档拒码数。
- **E-0279 增补⑮⑯③**（:205–232）：位字 `DAT_6fb694a4` 初值 `0xffffffff`；解析器门 F/bit4、A/bit7、
  M·K/bit6；b890 通道门矩阵（cat 0x7f/0x08 等）＋master bit3。
- 摘要与探针：`evidence/summaries/e0279b-sndx-deathchain.txt`（自检 62/62）、
  `e0279c-audio-ev3.txt`（174/174）、`e0279d-audio-ev4.txt`（135/135）；探针
  `evidence/parsers/probe_e0279b_sndx_deathchain.py`（s1b 静态钉＋s2 语料＋s4 真装载体/消费端）、
  `e0279c_bench_common.py`（`key4` 独立参考实现/真表走查）、`e0279c_bench_table.py`（A1–A5/B 全量）、
  `e0279c_static_a.py` `c:resolver-gate`。
- 原始 REA 输出（`content[].text` JSON 的 `normalized_result`）：`evidence/raw/out-20261111094729-e129a-audio-chain-thde.json`
  （`FUN_6f33b210` 伪码）、`out-20261111094928-e129b-audio-inner-hbcq.json`（`FUN_6f3329f0`/`FUN_6f33b890`）、
  `out-20261119131729-e283h-audio-residuals2-e5v1.json`（`FUN_6f33b210` 复读）。
- 资源真档（本窗重读，逐文件哈希）：AnimLookups.slk 胜出档 **War3Patch.mpq**，32908B
  `f8038a13e4da86f13c6abdd658e08f92f3cd43925d16686d391a4d5a507cfa8e`；AnimSounds.slk（War3Patch，
  161653B `0ed5fd475ff046e22a7455c77cda3fa39580bfeb0a63e5ce47c64ae9e549905a`，与既有常量同值）；
  Peasant.mdx（war3.mpq，140367B `072ef5f90f96bd737e569d6e6ae4bcdcb8e11f4144d47d2377ce806575f6b58a`）。

## 消费期字节复核（静态重读，非新 job）

- `FUN_6f04f160`：`h=0; for i in 0..4 { c=[esi+i]; if c==0 break; h=(h<<8)|(c&0xff) }`（大端前 ≤4 字节，
  NUL 即止）——与 `key4` 参考实现一致。
- `FUN_6f32f2c0`：`FUN_6f17c020` 开库→`FUN_6f17bfa0` 行数→行 1..n-1、**固定列 0=码 / 列 1=标签**
  （`FUN_6f323ba0(row,0/1)`）→码为空跳过、**标签为空亦跳过**→键→GetOrAdd(hash,0,0)。
- `FUN_6f33b210`：类别门 `F/0x10`、`A/bit7`（`test al,al; jns 拒`）、`M·K/0x40`；ECX=码串。
- `FUN_6f33b890` 字节级：master `cl&8`／`esi≠0` 门→`[0x6fb696b0]&tag` 为零跳过类别表→
  `0x20→cl&0x10`／`0x40→cl&0x20`／**tag bit7→cl&0x40**／`0x100→cl bit7 置`（`test cl,cl; jns 拒`，极性反）／
  `0x200→cl&0x100`／`0x400→cl&0x400`→`FUN_6f32da10`。**勘误候选**：`e0283.md` 事实②把 `0x100` 记为
  「bit31」、`0x80` 记为「&0x40」（后者同）——字节面 `0x100` 是 `word` 低字节 bit7 且极性反；SND 路径
  传 tag=`[ebp+0xc]`（两站均 `push 0`）⇒ 类别表不活，只剩 master bit3。
- 桶增长：增补⑭ 记「链深>13 或桶数≤0x1fff」。**执行锚反推**：按「任一桶链深 > 4 即翻倍（上限 0x2000）」，
  真档 613 行→扩容 **11** 次、8192 桶、链深分布 `{0:7896,1:147,2:76,3:33,4:19,5:6,6:7,7:2,8:4,10:1,11:1}`；
  合成 200 行→**9** 次、2048 桶、最深链 **4**；合成 2–3 行同桶→**0** 次、4 桶——三者分别与 e0279c 执行台
  ①B／①A5／①A1 逐值相符；阈 13→①A5 得 512 桶/7 次不符，阈 6/7/8/9→1024/8、阈 2/3→4096/10、阈 10–13→512/7
  均不符。阈 4 与 5 在两条执行锚上不可区分（均 9/2048/4 与 11/8192），取紧下界 4。⇒ 记 **勘误候选**：
  「链深>13」读法不能复现同档执行数字（桶数上限 0x2000 与两次扩容次数成立；真实比较量本窗未能定谳，
  只落能同时复现三条执行锚的阈 4 伞形）。本窗按此落码并如实标注。

## 契约（输入/预期，写码前定）

### A 表装载与查询（`AnimLookups`）

输入：AnimLookups.slk 胜出档字节（X1 码、X2 标签，行 0 表头）。
预期：
1. 数据行 **613**、独立码 **612**、重复码集 **{ALSD}**；标签为空的行不入表。
2. 桶数终态 **8192**（掩码 0x1fff）、扩容 **11** 次、链深分布＝上列；节点数=613。
3. `key4("DPES")=0x44504553`、`key4("ALSD")=0x414C5344`；`key4` 大端、NUL 止、≤4 字节。
4. 查询＝桶 `hash & (桶数-1)`→链头起逐节点比 `节点哈希==查询哈希`，命中即返；同桶异哈希跳过；
   同哈希多节点取链头（末行胜）。
   - `DPES`→`PeasantDeath`；`DFOO`→`FootmanDeath`；`DACO`→`AcolyteDeath`；`MDCL`→`DeathCoilMissile`。
   - `ALSD`→`LavaSpawnSplit`；链上同哈希节点序 `[LavaSpawnSplit, LightningShield]`（首行留链第二节点）。
   - 同桶异哈希：取真档桶 327（链 2 节点、无 `AAAG`）→`lookup("AAAG")==None` 且 `bucket_len==2`。
   - 未知码 `ZZZZ`→None。

### B 事件解析（`resolve_event`）

输入：已触发事件名（EVTS 节点名，`SNDX`+码）、显式类别位字、表。
预期：
1. 首三字节 `SND`（第四字符任意）→码=名 `[4..8]`；非 `SND`（SPL/FPT/SPN/UBR/MRF/MRD）、
   名不足 5 字节、码为空、非 ASCII 名（不猜）→`NotSoundEvent`。
2. 码首字符门：`F`→位字 bit4 置；`A`→bit7 置；`M|K`→bit6 置；其余首字母无门；门关→`ParserGate`。
3. 表命中→回标签；未中→`UnknownCode`。
4. 六档位字拒码数（612 码全体）：0x7f→218、0x08→382、0x18→374、0x48→226、0x9f→156、0xff→0。
5. 解析不依赖 master bit3（b890 门在下游）；`SNDXDPES` 在 0x90（bit4+bit7，无 bit3）仍得
   `PeasantDeath`，但播放门关（零装载零播放）。

### C 三门的区分（不合并）

| 门 | 体 | 输入 | 产品面 |
|---|---|---|---|
| 解析器首字门 | `FUN_6f33b210` 首段 | 码首字符＋位字 | `parser_gate_open` |
| b890 独立通道门 | `FUN_6f33b890` | 类别 tag＋通道总门字＋位字 | `channel_gate`（SND 路径 tag=0，只剩 master bit3） |
| 下层播放总门 | `FUN_6f32da10` | 位字 bit3＋3D 裁剪 | `AudioDirector::play_unit_sound_*`（既有） |

预期矩阵（`channel_gate`，通道字 0xffffffff）：位字 0x7f 时 tag {2,0x20,0x40} 过、{0x100,0x200,0x400} 拒；
位字 0x08 时 tag 0x20 拒；位字 0x80 时 tag 0x100 过（极性反）；位字 bit3 清→`MasterDisabled`。

### D 真档端到端

- Peasant.mdx EVTS 名序 `[SNDXDPES, FPTxFBL1, FPTxFBR1, SPLxHBL1, SPLxHBS2, SPLxHBS0, SNDXAREP, SPNxHBP0]`；
  `SNDXDPES`→`PeasantDeath`、`SNDXAREP`→`Repair`；4 个非 SND 事件→`NotSoundEvent`；
  解析与模型解析均零后端调用（禁止装载时遍播 KEVT）。
- 标签命中：`PeasantDeath`/`FootmanDeath`/`Repair` 在 AnimSounds 在档且变体路径可解（`PeasantDeath.wav`
  走 E-0237 多法链）。
- 声音条目缺席：`AAMS`→`AntiMagicshell`、`AMRF`? 等 6 码标签不在任何 SoundInfo 表（E-0279 增补⑮：
  AntiMagicshell/BlackStagFemaleDeath/IceTrollDeath/KoboldShovelerDeath/SpiritOfVengeanceDeath/VengeanceDeath）
  ⇒ `play_unit_sound_label_pooled` 返回 `Missing`（零装载零播放）。

## 未决 / 欠缺的实际回调站

产品**没有**运行期模型事件触发链（`EVTS` 只进 `Skeleton` 节点带，不点火）。欠缺站（本窗只交付可调用入口）：

1. 安装侧：`FUN_6f186d30(对象, 回调=0x6f765130, 参)` 的单位族装载尾 4 站 `0x6f33df56 / 0x6f63cdcc /
   0x6f673c9f / 0x6f6a5b3a`（`mov edx,0x6f765130`）＋16 个 `push` 站；回调写 `[内容体+0xcc]/[+0xd0]`。
2. 触发侧：`FUN_6f12ec90`→`FUN_6f77c280`（记录步 0xdc）→`FUN_6f77cdd0` 站 `0x6f77cf2b`：
   ECX=记录+0x58+4（内联事件名）、EDX=&3 浮点位置、压参 `[ctx+0xd0]`；门＝回调非空∧`[ctx+0x54]` bit3 清∧
   目标节点在∧`FUN_6f789eb0`/`FUN_6f789c60` 过。
3. 第二站 `0x6f76c6f0`：`FUN_6f12f960` 在 SPN 臂 `FUN_6f76c710`（站 `0x6f76c8fb`）安装到 spawn 模型同一槽。
4. 解析器下游：`FUN_6f13faa0` 请求 ctor＋kind=2＋位置→`FUN_6f33b890`→`FUN_6f32da10`（本窗只到标签，
   播放编排归 AudioDirector 既有入口）。

其余未决：`DAT_6fb696b0` 通道总门字装载方（E-0129 未决）；事件名非 ASCII 域未证不猜；
`Splats\SpawnData` 第二站语料面归贴花线。

## 实现范围

- 新 `crates/war3/src/soundinfo/animlookups.rs`（子模块；`soundinfo.rs` 只加 `pub mod animlookups;`
  与模块头证据面补一句）。
- 新 `crates/war3/tests/soundinfo_animlookups_e0279.rs`。
- `docs/evidence/e0279.md` 只追加「事件查表消费注记」；任务记录本档。

## 验证计划

- 新套件 `soundinfo_animlookups_e0279`；同域回归 `soundinfo_e0279_e0280`、`model_mdlx_e0235`、
  `audio_category_e0279`；触及面 `cargo check -p war3 --lib`。
- **全量未跑（多窗口令）**。

## 实跑结果

- 新套件 `soundinfo_animlookups_e0279` **7 passed / 0 failed**（EXIT=0）：
  `animlookups_corpus_shape_and_bucket_anchors`（613/612、8192 桶、11 次、链深分布逐值、首字母分布、
  ALSD×2）、`death_pins_duplicate_override_and_same_bucket_hash_miss`、`parser_category_gate_rejects_by_bit_word`
  （六档拒码 218/382/374/226/156/0）、`event_name_dispatch_non_snd_unknown_and_magic`、
  `peasant_mdx_events_resolve_to_sound_labels`、`label_hit_and_sound_entry_absence`、`three_gates_are_separate`。
- 同域回归：`soundinfo_e0279_e0280` 6/6、`model_mdlx_e0235` 19/19、`audio_category_e0279` 5/5（全 EXIT=0）。
- `cargo check -p war3 --lib` **EXIT=0**（零 error；29 条既有 warning 属他模块）。
- 模块内 `#[cfg(test)]` 6/6：主目录 `--lib` 被他窗**已入库**的测试代码一处 `E0433` 破坏
  （`glue/textarea/scrollbar.rs` 嵌套 tests 里的 `super::anchors` 应为 `super::super::anchors`，
  非本窗面、不改他窗文件）；改在**一次性隔离树**（`git archive HEAD`＝`b1610eaa`＋本窗三件叠加＋
  testdata Junction＋独立 `CARGO_TARGET_DIR`，仅在该树临时改正该行）实跑 **6 passed/0 failed**
  （EXIT=0）；隔离树随收尾删除，入库零改动。
- `evidence_index_format` 6/6：隔离树（HEAD 字节＋本窗「开发列」token 的 blob）6 passed/0 failed EXIT=0；
  主目录工作树（含他窗在途索引改动）同样 6/6。
- rustfmt：三件 `--check` 幂等（EXIT=0），已实跑格式化后再复检。
- 与预期差异（如实记）：
  ① 桶增长口径按「链深>4」落码（计划初稿写「节点数×8」——后者被 ①A1（2 行同桶零扩容）证伪）；
  ② `AAMS→AntiMagicshell` **不属**「声音条目缺席」：AnimSounds 档内 `AntiMagicShell` 与标签折叠相等
     （E-0283 增补事实⑤），真缺席只有 5 码（DBSF/DICT/DKBS/DSPV/DVNG）——测试改为分别断言折叠命中与
     真缺席；证据档增补⑮「6 码」是大小写敏感联查，记勘误候选。
- **全量未跑（多窗口令）**。零 REA job、零 Unicorn bench 重跑、零 War3.exe 启动/attach、零视觉模型/OCR。
- 提交基点：开窗 `e9241161`，提交时 HEAD `6ee57dbe`（他窗先落 4 笔；本窗文件与他窗零重叠）。
