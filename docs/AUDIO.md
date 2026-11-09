# 轨道⑨：声音（w3audio）

日期：2026-11-05 立项。声音是「像原版 war3」的最后一块大空白：画面（轨道⑧
R0–R5.6）、网络（M5/M6）、操作链（真人链 167–171）都已成形，但客户端**零音频**——
`StartSound` 族 JASS native 只是记账桩，window 客户端静音跑了一百多刀。

## 1. 边界与纪律（与轨道⑧同构）

1. **`w3audio` 纯字节解析，不依赖 `w3mpq`**：只吃 `&[u8]`，抽取仍在 `w3cli`
   （`art.rs` 的 MPQ 级联 `open_cascade` / `read_from_cascade` 复用）。
2. **声音不进模拟核心**（§5.5）：解码、混音、播放全部住在客户端侧
   （w3audio → w3render/w3game 消费）。「何时播」的判定可以读服务器下行，
   但声音本身零回流——本地出声不影响任何 tick 哈希。
3. **第三方解码器按需引入、先例是 `zune-jpeg`**（BLP JPEG 同款问题域）：
   WAV/PCM 自解析；MP3 解码 A2 再定自写帧解码还是引库，A0 只做帧走读。
4. **格式结论以真语料为准**（实证纪律）：MPQ 里 wav 是 PCM 还是 ADPCM、
   mp3 的版本/层分布——一律以 `audio scan` 直方图定案，不照社区文档预设。

## 2. 架构落位

```
w3audio（新，纯字节解析，仅客户端）
  ├─ wav.rs          RIFF/WAVE 走读：fmt tag/声道/采样率/位深/chunk 目录
  ├─ mp3.rs          帧走读：ID3v2 跳过 + 帧头直方图（版本/层/比特率/声道式）
  ├─ pcm.rs          A2：WAV 直取 / MP3 经 symphonia → 交织 i16
  ├─ sound_table.rs  A3a：UnitAckSounds.slk → 声音名 → 文件 + 播放参数（含 3D 距离）
  └─ unit_sound.rs   A3b：unitUI.slk + UnitCombatSounds.slk → 单位 → 声音集/武器音/受击材质
        ▲
        │ 解好的格式档案（A0）；解码样本（A1 WAV / A2 MP3）
w3cli/src/audio.rs（新命令域）—— audio info / audio scan
（MPQ 抽取沿用 art.rs 级联，与 blp/mdx 同一套）
        ▲
w3game window（A3 起）—— 事件差分推导「何时播」：
  死亡（hp→0）/攻击（windup 位）/施法（cast 位）从 Delta 差分推，
  零协议改动起步；ServerMsg 表现事件通道等差分不够用时再立项
```

## 3. 里程碑（一刀一提交，验收可自动化）

| 编号 | 内容 | 文件面 | 状态 |
|---|---|---|---|
| **A0** | `w3audio` crate 骨架：WAV（RIFF/fmt/data/chunk 目录）+ MP3（ID3v2/帧头/逐帧恰好耗尽）解析 + `w3cli audio scan` 全量语料清点直方图 + 失败 100% 定因 | `crates/w3audio/**`、根 `Cargo.toml`(+1)、`w3cli/src/{audio.rs(新),cli.rs,main.rs}`、`w3mpq/src/archive/reader.rs`(错误透出一处)、本档 + PARALLEL 双板 | ✅ 已落（2026-11-05，第一百七十四刀——提交前核号，聊天刀候选 173 让号定序）：见 §4 实测 |
| **A1** | **w3mpq 压缩缺口**：0x41/0x81 = Huffman + IMA ADPCM（mono/stereo，WAVE 专用）扇区解压——A0 实证 1 070 条声音被它挡在门外 | `w3mpq/src/{decompress.rs,huffman.rs(新),adpcm.rs(新),lib.rs}` | ✅ 已落（2026-11-05，第一百七十七刀——提交前核号）：**6 194/6 194 全量零失败**（A0 失败 1 072 → 0，WAV 2 698 → 3 770）；实现口径与踩坑见 §4.1 |
| **A2** | WAV/PCM 样本解码 + window 客户端出声冒烟（引输出库：rodio/cpal 二选一）；MP3 解码（自写帧解码或引库，按 A1 后剩余缺口定） | `w3audio/src/pcm.rs`、`w3game/src/window.rs` | ✅ 已落（2026-11-06，第一百八十一刀——提交前核号，179/182/183/184 已落、180 在途，181 号位有效）：**引库定案 symphonia（纯 Rust）+ rodio（default-features=false）**；验收与**语料被换事故记档**见 §4.2 |
| **A3a** | **声音表数据面**：`UI\SoundInfo\UnitAckSounds.slk` → `w3audio::sound_table`（条目 15 列全量 + 事件分组 + 真语料可读性锁） | `w3audio/src/sound_table.rs(新)`、`w3audio/src/sound_table/tests.rs(新)`、`w3audio/src/lib.rs`、`w3audio/Cargo.toml`(+w3formats)、`w3audio/tests/sound_table_corpus.rs(新)` | ✅ 已落（2026-11-06，**不占大号**（记 A3a）——187/188 号位已被占，A2b 先例）：1 155 行 / 303 基名 / 3 150 文件引用，**3 114 可读**、33 缺席全点名；口径见 §4.4 |
| **A3b** | **单位声音绑定数据面**：`Units\unitUI.slk`（`unitSound`/`weap1`/`weap2`/`armor`）+ `UnitCombatSounds.slk`（命中音 = 武器音 × 受击材质）→ `w3audio::unit_sound` | `w3audio/src/unit_sound.rs(新)`、`w3audio/src/unit_sound/tests.rs(新)`、`w3audio/src/lib.rs`、`w3audio/src/sound_table.rs`（同 schema 复用 + 大小写不敏感查）、`w3audio/tests/unit_sound_corpus.rs(新)` | ✅ 已落（2026-11-06，**不占大号**（记 A3b），继 A3a）：836 单位 / 349 声音集 / 命中音 60 行；口径与两个自摆的坑见 §4.5 |
| **A3c** | **事件接线消费面 v1**：客户端本地推导五应答（选中 What / 连点 Pissed / 发令 Yes·YesAttack / 新己方 Ready）→ `SoundProbe` 宿主解析（A3b 绑定 × A3a 表 × 级联 × PCM 解码 + 记忆化）→ `SoundSink` 专线程 Speaker。纯类型上提未门控根模块（CastShape 先例）；w3cli `audio` 特性转发 | `w3render/src/{sound.rs(新),app/audio.rs(新),app.rs,app/input.rs,app/sync.rs}`、`w3game/src/{audio.rs,window.rs}`、`w3cli/src/{art.rs,render.rs}`、`w3cli/Cargo.toml`(+audio 特性) | ✅ 已落（2026-11-06，第一百九十三刀）：hfoo 五事件真语料全链锁；死亡/施法/命中声归 `AnimSounds` 链（§4.6 考古已备）|
| **A3d** | **战斗音效刀**：死亡声（`AnimSounds` `<声音集>Death`，GameEvent::Died）+ 命中声（攻方武器音 × 受方材质 → `UnitCombatSounds`，GameEvent::Damage）；`AnimLookups` 4CC 映射与 Launch/Impact 取件已备、施法声消费记余量（动作码不带技能 4CC） | `w3audio/src/anim_sound.rs(新)`、`w3render/src/{sound.rs,app/sync.rs,app/audio.rs}`、`w3cli/src/art.rs` | ✅ 已落（2026-11-06，第一百九十六刀）：真语料锚 FootmanDeath/StormBoltLaunch/两出手形 + hfoo 死亡/命中全链 |

| **A5** | 混音 / 距离衰减 / 声道占比（**距离参数已在 A3a 的表里**：每行 Min/Max/DistanceCutoff，A5 直接消费，不必猜口径） | `w3game/src/`（音频子系统） | ✅ 已落（2026-11-07，第二百四十五刀候选，提交前核号）：衰减/pan 在 w3render `sound.rs` 纯函数层（分层与 IconProbe 同款）、出声在 w3game `Speaker::play_spatial`（mono 展开双声道）；**混音不新做机制**（rodio 系统混音器天然多声并行 + `gain` 闭包 clamp 防爆音，记档）；实测三列全表同值 Min=3000/Max=10000/Cutoff=100000（1155 行无一例外，语料锁钉死）。口径与边界见 §4.8 |

A0–A3a 与主线（真人链/性能）零文件面冲突；A3 的**接线**部分起与 w3render app 面协调。

## 4. A0 实测结论（2026-11-05）

`w3cli audio scan --game testdata/WarcraftIIIFrozenThrone`（四档 MPQ 级联）：

- **命中 6 194 条**（.wav+.mp3），**解析成功 5 122**（WAV 2 698 / MP3 2 424），
  **失败 1 072 条 100% 定因**（见下）。
- **WAV 格式定案**：fmt tag 只有 **1（PCM）**——文件级 ADPCM（tag 2/0x11）
  在安装语料中零出现；形分布：**22 050 Hz/单声道/16 bit ×2 646（单位语音
  绝对主流）**、22 050/2ch ×35、44 100/1ch ×16、22 020 Hz ×1（孤例）。
  成功样本 FootmanYesAttack1.wav = PCM 22050/1ch/16bit + LIST chunk。
- **MP3 定案**：全部 **MPEG1 Layer III**（652 281 帧）；44 100 Hz 单声道
  2 379 条（对话/语音）+ 联合立体声 45 条（音乐）；比特率 80 k 为主
  （562 417 帧）+ 112 k/128 k 少量。逐帧「恰好耗尽」校验全过；58 条带
  ID3v1 尾（trailing 128 B，记档不算失败）。
- **失败 1 072 条定因**（验收口径：100% 归因、零未解释）：
  - **1 070 条 = 0x41/0x81 未支持压缩**（Huffman+IMA ADPCM mono/stereo，
    WAVE 专用扇区压缩；0x41 为主，0x81 立体声少量如 AllianceGlueScreen.wav）→ A1 刀；
  - 2 条结构越界（Lever.wav / BattleShipDeath1.wav：RIFF 深处 chunk id
    乱码 `EB 46 3C 53`，读出来了但非标布局——A1 后再看，可能是嵌套流）。
- **顺带实证 w3mpq 两条**（对 A1 是地基）：
  1. **war3x.mpq 加密声音块的密钥用「裸文件名」推导**——`(hash(去路径名)
     + pos) ^ file_size`，扇区偏移表自校验（首项=表长、末项=csize）通过；
     `read()` 既有的 DotA 裸名重试路径**恰好覆盖**此形，无需改 key 推导。
     成功的 5 122 条中凡加密块全走这条重试存活。
  2. `read()` 重试失败时改透出**裸名路径的错误**（原 primary 是错 key 的
     「偏移越界」表象，alt 的 Err 才是解密之后的真墙）——本刀同落的
     一处 w3mpq 改进，错误信息质量对全部消费者提升。
- **加密面分布**：成功 5 122 条全为未加密块（flags=0x80000000）；
  加密块（EXISTS|ENCRYPTED|FIX_KEY|COMPRESS = 0x80030200）全部撞 0x41/0x81。

## 4.1 A1 实测结论（2026-11-05）——两件解压器、四个非标口径

- **0x41/0x81 = 先 Huffman（内层）后 ADPCM（外层）**（StormLib SCompDecompress2
  同序）；huffman 层输出上界直接给 `expected`（ADPCM 流恒短于其 PCM 展开，
  靠流终止符 0x100 停）。
- **MPQ huffman 是自适应 FGK**（非固定表）：流首 8 位 DataType 选九类预置
  权重表（war3 声音主要落 ADPCM_4/6 与 Stereo_3/4/5 五类）→ 建满二叉 →
  每符号解码后权重 +1 并按兄弟性质重平衡；NYT（0x101）逃逸跟 8 位新字节
  动态插叶。蓝本 StormLib `huff.cpp`（Zezula/ShadowFlare，MIT），索引化
  移植（u16 项池 + 哨兵项 0），QuickLinks 加速器不移植（纯优化）。
  **移植抓出一个真 bug**：链尾插入多追了一层 prev，权重序断言抓获
  （`insert_before_last`，C 蓝本 `LinkTwoItems(LIST_HEAD->pPrev, item)`
  是「接在链尾之后=成为新链尾」）。
- **MPQ ADPCM 不是标准 IMA**：每编码样本占**一整字节**（6 位幅值 + 符号位
  0x40）；标记字节 `0x80`（步进 −1 且重复上一预测样本）/`0x81`（步进 +8、
  同声道续行——stereo 下「先翻后翻」净效果）；步进调整表 **32 项**（按
  `样本 & 0x1F` 索引，标准 IMA 是 16 项）；初始步进索引 **0x2C**（非标）；
  流头 `[0x00][BitShift]` + 每声道 i16 初始样本。
- **验收**：`audio scan` 全量 **6 194/6 194 零失败**；Earthquake.wav 解出
  完整 RIFF（data 264 600 与块尺寸自洽）；A0 存疑的 Lever/BattleShipDeath1
  两条「RIFF 深处乱码」随 0x41 解通**一并消失**（A0 时读到的是首扇区 +
  后续压缩扇区报错前的部分数据）——失败类目「结构越界」清零。
  WAV 直方图更新：**22 050/1ch/16bit ×3 702**（+1 004）、22 050/2ch ×46、
  44 100/1ch ×21、22 020 ×1；fmt tag 仍全 PCM。
- w3mpq 单测 +5（huffman 建树拓扑/权重序锁 + adpcm 手算样本锁：
  `STEP_SIZE[0x2C]=494`、0x80 重复、0x00 样本 `0x1234+61=4721`）；
  no-panic 契约两域各一（任意字节流不 panic、输出有界）。

## 4.2 A2 实测结论（2026-11-06）——三件落地 + 语料被换事故定案

- **MP3 引库**：symphonia 0.5（`default-features = false, features = ["mp3"]`）——
  自写 MPEG1 L3 含 Huffman 大表/IMDCT/合成滤波器组 2000+ 行不值当（zune-jpeg
  先例的正解）。进解码器前先自家 [`mp3::probe`](../crates/w3audio/src/mp3.rs)
  预走读：尾部不成帧残余（ID3v1「TAG」/零垫）在此剪掉；坏帧（DecodeError）
  跳过不炸整条。
- **rodio 关键口径**：`Sink` **不代做重采样**（其 `SampleRateConverter` 只挂
  在 decoder 路径）——直喂 22 050 Hz 样本在 48 000 Hz 设备会被加速 2.17×。
  解法：`Pcm::resample_linear`（逐帧线性插值，时长守恒）先对齐
  `cpal` 默认输出设备采样率再进 `SamplesBuffer`。
- **w3game 出声面**（新特性 `audio`，默认关）：`Speaker`（rodio 流 + Sink
  队列，drop 即断声）+ `startup_chime`（三角波两音，**纯算术**——clippy 禁
  超越函数，f32::sin 不可用）。无输出设备回 `None` 静默降级，headless 默认
  构建零波及。`run_watch` 签名零改动（cfg 门控挂载，render.rs 调用方不碰）。
  本机真设备冒烟实证：单元测试实开默认输出设备出声 150 ms。
- **验收命令**：`w3cli audio scan --game <dir> --decode`——逐条解全样本，
  报成功/失败/静音/时长合计/峰值分布。
- **⚠ 语料被换事故（全窗周知，2026-11-06 定案）**：当前
  `testdata/WarcraftIIIFrozenThrone` **不是 A0/A1 验收过的那份语料**。证据
  四条：① 命中 6 359 ≠ A0/A1 的 6 194；② A0 锚点 `FootmanYesAttack1.wav`
  （A0 §4 明文记录走读干净、带 LIST chunk）现在 45 482 偏移处 chunk 乱码；
  ③ A1 锚点 `Earthquake.wav` 名字在当前语料**不存在**；④ WAV 走读成功
  884 ≠ A1 的 3 770，2 994 条失败全带 A0 时代 0x41 特征签名（RIFF 前缀
  有效、深部 chunk 乱码）。当前四个 MPQ 与 `testdata/war3-1.27纯净版.zip`
  条目**逐字节同尺寸**，且时间戳（含创建时间）被拷贝方式完整保留为
  2022-12-20——即当前语料 = 该社区重打包 zip 的展开，落地时刻不可考
  （A1 于 2026-11-05 夜验收的语料来源已不在盘上）。**爆炸半径**：其余语料门
  在当前语料全绿（objdata map_overlay/unit_data 锁 23 项、w3map
  map_load_corpus 129 图）——问题集中在 war3x 声音块；MP3 2 480 条与
  未压缩 WAV 884 条走读+解码全清。**A1 的 6 194/6 194 在当前语料不可
  复现**；2 994 条 0x41 乱码是 w3mpq 解压面对新重打包布局的缺口（或
  纯净版本身非标）——**另立刀**（w3mpq 面），不属 A2。A2 验收口径因此
  收窄为「走读干净子集 100% 解码干净」：**3 364/3 364 零失败、零静音**，
  时长合计 401.4 分，峰值分布 ≥1万 ×3 342 / 1千–1万 ×22。
  （**§4.3 勘误**：其中「2 994 条走读失败」实为容器走读对尾部填充过严，
  不是解压缺口——修后全集 3 881 条走读+解码零失败。）

## 4.3 声音语料缺口定因（2026-11-06，A2b 收口刀——不占大号：187 号位有三窗在途）——缺口不在解压，在容器走读

- **复现口径**：四档 MPQ 3 882 条 `.wav` 逐条 `Archive::read` + RIFF chunk 走读。
  **MPQ 层只有 1 条失败**（`war3.mpq` 的 `GhoulWarcry1.wav`）——A2 记的
  「2 994 条 0x41 乱码」根本不在解压层。
- **定因**：那 2 994 条全都能正常解压，坏在 `wav::parse` 的 chunk 走读。这些
  文件的 `data` 头按**原始样本数**声明长度，其后还跟着 ADPCM 整块对齐多出的
  字节（合计 386 032 字节，单条最长 1 824）——走读把它们当成下一个 chunk 头，
  读到音频样本当 id/size，于是报「chunk 乱码」。原版播放器只认 `data_len`，
  尾巴直接忽略。
- **修法**：`data` 之后无法成 chunk 的尾巴按「无归属尾部」记 `trailing` 收口，
  不再硬拒；但 `data` 自身越界（截断档）和 `data` 之前的坏目录仍硬拒（三条
  单测分别钉住「容忍」「截断拒收」「早期坏目录拒收」）。
- **复验**：**3 882 条 → 3 881 条走读成功（解析失败 0）+ 1 条素材自带坏尾**；
  PCM 全量解码 **3 881/3 881、183 832 550 样本、零失败**，且样本数严格等于
  `data_len/2`（尾巴没有混进样本）。A2 的「走读干净子集 3 364 条」由此扩到全集。
- **对 §4.2 的勘误**：「2 994 条 = w3mpq 解压面对新重打包布局的缺口」**不成立**
  ——A1 的 Huffman/ADPCM 解压器在当前语料上是干净的。语料被换这件事本身仍成立
  （证据 ①②③ 与本条无关），但「爆炸半径」里不该再算上这 2 994 条。
- **唯一真坏档**：`GhoulWarcry1.wav` 末扇区只有 2 字节 ADPCM 流头
  （`[0x40][0x00][0x04]`，缺每声道初始样本），这一扇区解不出样本——素材自带
  缺陷（同一文件的 WAV 头声明 `data=65 420`、`RIFF=65 532`，其余 16 扇区全好）。
  在测试里**白名单点名**，不静默略过；出现第 2 条即测试失败。
- **新增常驻锁** `crates/w3audio/tests/wav_corpus.rs`（2 条）：容器走读零失败 +
  PCM 全量解码零失败/样本数守恒 + 尾填充条数下限（防止「容忍」被改回硬拒）。

## 4.4 A3a 实测结论（2026-11-06）——声音表在 `UnitAckSounds.slk`，三个非标口径

- **表在哪**：`UI\SoundInfo\UnitAckSounds.slk`（不是 `Units\UnitData.slk`；
  「单位 → 声音集名」的另一半在 `Units\unitUI.slk` 的 `unitSound` 列，**A3b 已落地**
  见 §4.5；`Units\UnitData.slk` 里没有这层绑定，别去那儿找）。
  四档都有：war3.mpq **739** 行 / War3x.mpq **1 125** / War3Patch **1 155**（有效版，
  级联最后一份），War3xLocal 无。
- **15 列**：`SoundName`（行键）/`FileNames`/`DirectoryBase`/`Volume`/`Pitch`/
  `PitchVariance`/`Priority`/`Channel`/`Flags`/`MinDistance`/`MaxDistance`/
  `DistanceCutoff`/`EAXFlags`/`InBeta`/`version`。**A5 的距离衰减参数就在表里**
  （每行 3 500/10 000/100 000 量级），不必按记忆猜。
- **行名 = `<基名><后缀>`，后缀只有 6 种**：`What` 302 / `Yes` 204 /
  `YesAttack` 192 / `Ready` 166 / `Pissed` 155 / `Warcry` 135；基名 **303** 唯一，
  唯一不归属的是 `SheepRandomSounds`（绵羊环境音，本就是独立声音）。
  **没有 `Death`**——死亡声不在本表。**勘误（A3b 定案）**：`UnitCombatSounds.slk`
  原来是「攻击命中音」（60 行 = 武器音 × 受击材质），不是死亡表；死亡声的时刻来自
  MDX 事件对象（`EVTS` 的 `SND*`，`w3assets::mdx::EventObject`），声音名再经
  `AnimSounds.slk`（594 行）解析——**这条链路尚未接线、也未验证**，别当成已定案。
- **`Flags` 词汇只有 4 个**，且 `WANT3D` 与 `NODUPEUSERNAMES` **1 155/1 155 满覆盖**
  （全部 3D 声源）；`CHANNELFULLPREEMPT`/`RANDOMPITCH` 是子集。
- **`DirectoryBase` 三种形态**（拼接必须自己补/剪分隔符，直连拼会拼出
  `Units\Creeps\HeroTinkerHeroTinkerWhat1.wav` 这种鬼路径）：带尾 `\`（多数）、
  **29 行缺尾 `\`**（Tinker/Firelord/Alchemist/LavaSpawn/Clockwerk + 三个彩蛋小动物）、
  **1 行多前导 `\`**（`PocketFactoryWhat`）。修正前统计「缺席 108 条」，
  修正后 **34**——差的那 74 条全是拼接问题，不是素材问题。
- **判断「文件在不在」不能用 listfile**：`HeroTinker`/`LavaSpawn` 等按哈希能读出、
  listfile 里却没有（listfile 不全）。存在性一律走 `Archive::read`。
- **最终对账**：3 150 条引用 = 3 148 有效 + **2 条笔误 token**
  （`FrostWyrmPissed` 行写成 `FrostwyrmPissed5,wav`，逗号当点）；有效里
  **3 114 可读**、**33 真缺席**（9 个目录：`HeroRanger` 战役游侠 22 条整组缺、
  `DreadLordMorphed*` 变身形态 4 条、建筑环境音 4 条、`IceTrollPissed5` 等零散 3 条）、
  **1 条读出错**（`GhoulWarcry1` 末扇区坏，与 A2b 同一批）。
- **常驻锁** `crates/w3audio/tests/sound_table_corpus.rs`（3 条）：表形态
  （行数/基名/后缀直方图/不归属行/WANT3D 满覆盖）+ 全量可读性
  （笔误、缺席目录、读取错误三类白名单逐项比对）+ `Footman` 六事件端到端。
  语料被换或表被裁，测试立刻点名而不是静默降级。

## 4.5 A3b 实测结论（2026-11-06）——单位 → 声音集的绑定，两个自摆的坑

A3a 只解决「声音名 → 文件」；「哪个单位用哪组声音」在 **`Units\unitUI.slk`**。
本刀把三列（`unitSound`/`weap1`/`weap2`/`armor`）与命中音表吃进来：

- **表在三档**：war3 **463** 行 / War3x **812** / War3Patch **836**（有效版，
  级联最后一份），War3xLocal 无。⚠ **别用 `mpq list | head` 判断有无**：输出按名
  排序，`UI\SoundInfo\*` 一长串会把 `Units\unitUI.slk` 挤出截断视野——本刀第一版
  就这么误判成「只有 War3Patch 有」，被语料锁当场抓住（四个档位本来都该列出来）。
- **836 个单位**（rawcode 全 4 字符且唯一）：`unitSound` 去重 **349** 个，
  **49 个单位为空**（`osp1`/`uloc` 等占位/装饰）。
- **★ 大小写是真坑**：349 个声音集里 **19 个与 `UnitAckSounds` 行键只差大小写**
  （`WolfRider` vs `Wolfrider`、`Pitlord` vs `PitLord`、`murloc` vs `Murloc`、
  `AltarofKings` vs `AltarOfKings`、`BoneYard` vs `Boneyard`…）。按精确查会把这
  19 组当成「没有语音」——丢的是狼骑、憎恶、树妖、`DruidOfTheClaw*` 这类**真会
  说话的单位**，且完全不报错。故 `SoundTable` 加大小写不敏感索引
  （`get_ci`/`get_event_ci`/`events_ci`，精确优先再退不敏感），绑定一律走它。
- **接不上的如实记账**：**52 个**声音集在 ack 表连大小写不敏感都查不到（建筑、
  `CityBuilding0..f`、`*Hut`、守卫图腾、彩蛋 `Zergling`/`TerranMarine`/`SammyCube`/
  `Frostmourne`）——「单位 → 语音」不是全覆盖映射，查不到就是没有，不设兜底。
  反向：ack 表 303 基名里 **9 个没有任何单位引用**（`BearDen`/`GargoyleSpire`/
  `OrcLumberMill`/`TrollBurrowReinforced` 四个建筑 + `HeroAvatarMountainKing`/
  `HeroDreadLordMorphed`/`HeroRanger`/`MaievLater` 四个战役专属 + 绵羊环境音）。
  `HeroRanger` 的缺席与 A3a 那 22 条「素材缺席」互证——它压根不在单位表里。
- **命中音 = 攻击者武器音 + 目标受击材质**：`MetalMediumSlice` + `Metal` =
  `MetalMediumSliceMetal`，表在 `UI\SoundInfo\UnitCombatSounds.slk`（war3 3 133 B /
  War3x 2 176 B，**60 行**，与 ack 表同 schema 13 列，直接走
  `SoundTable::from_slk_at`）。13 个武器音 × 5 材质 = 65 组合，表里 60 行，
  **缺 5 个**：`AxeMediumChop{Ethereal,Flesh,Metal,Stone}` + `MetalLightSliceStone`。
  按单位表的上界口径（本单位武器 × 全 5 材质）只缺前 4 个——`AxeMediumChop` 只在
  砍树时响，目标材质本来就只有 Wood，所以**玩法上不会真要求**；仍如实返回 `None`，
  不偷偷兜底成别的材质。
- **武器/材质面**：武器音 12 种（`weap1` 挂 284 个单位，其余 552 个是 `_`——
  建筑与无攻击动画单位；`weap2` 只出现 `AxeMediumChop`，8 个单位砍木用，共 292 槽）；
  `armor` 5 种材质**无一空缺**，合计正好 836（Flesh 447 / Wood 219 / Stone 98 /
  Metal 43 / Ethereal 29）。
- **常驻锁** `crates/w3audio/tests/unit_sound_corpus.rs`（6 条）：三档行数 + listfile
  一致性 / 单位表形态（行数·声音集·空集·材质分布·武器槽）/ **大小写 19 个逐条点名**
  （含狼骑选中音解析）/ 52 个无 ack 声音集与 9 个无引用基名双向对账 /
  命中音 60 行 + 5 缺口 + 60 行 wav 全可读 / 步兵 `hfoo` 端到端（六事件 + 命中音）。

## 4.6 战斗音效数据面·前置考古（2026-11-06，只读探针；实现刀归属开放）

接 §4.4 末尾「死亡声不在 UnitAckSounds」的悬线。**SoundInfo 目录全景**（四档
级联，War3Patch 只带 7 张、war3/war3x 各带 11 张，War3xLocal 无）：除已落的
`UnitAckSounds`/`UnitCombatSounds` 外，尚有 **AnimSounds / AnimLookups /
AbilitySounds / UISounds / AmbienceSounds / DialogSounds / PortraitAnims /
EAXDefs / EnvironmentSounds / MIDISounds** 十张——战斗音效的四张核心全查过：

| 表 | 规模 | 语义与关键定案 |
|---|---|---|
| `AnimSounds.slk` | 594 行 × 15 列 | **战斗声主表**，schema 与 UnitAckSounds 同族（A3a 解析器可复用）。后缀分布：Death ×192 / Attack 系（`<基名>Attack1/2`、`MeleeAttack`、`MissileAttack`）≈300 / Launch ×52 / Hit ×41 / Impact ×6。**死亡声 = `<unitSound 基名>Death`**（FootmanDeath/KnightDeath/**HeroPaladinDeath** 全在——英雄形是 `Hero<名>Death`）；ack 类不在此表（FootmanYesAttack1 查无 ✓ 与 §4.4 互证） |
| `AnimLookups.slk` | 614 行 × 3 列 | **映射层**：`AnimSoundEvent`（4CC 技能/事件码）→ `SoundLabel`（AnimSounds 行基名）。如 `ABLO`→`Bloodlust`、`AAST`→`AncestralSpirit`。施法弹道声链：技能 4CC → 此表 → AnimSounds `<Label>Launch/Impact` |
| `AbilitySounds.slk` | 58 行 × 15 列 | 特例表：技能循环/施法者声（AcolyteMining、AerialShacklesLoop、BanishCaster…），直接按 SoundName 键 |
| `UISounds.slk` | 135 行 × 16 列 | **界面/警报声**——`AllyHeroDies<种族>`、`AllyTownUnderAttack<种族>` 等（M6 警报 UX 的现成素材，记档备查） |

**负发现（记档）**：UnitData.slk 与 unitUI.slk（51 列全景）均无「武器音效类」
列（`weap1/weap2` 是武器**模型**列）——攻击命中材质键已由 A3b 的 `armor` 列 +
`combat_sound_name(武器音, 材质)` 覆盖；~~攻击出手声（Attack1/2 系）的武器
类归因（近战/弹道变体选择）实现刀以动作码 + weapTp 推导，记假设档~~
（**翻案（2026-11-08，出手声分档刀）**：真表全量实证——类行全表仅
`AncientProtector` 一家（`MeleeAttack1/MeleeAttack2/` + 无数字
`MissileAttack`，双攻击槽建筑的**槽位选音**），裸 `<set>Attack1/2`
（31+12 行）是绝对主流、`MissileAttack1` 带数字形零存在——「近战/远程
武器类归因」假设不成立，真实语义 = 双攻击单位按槽位选音；数据面落
`attack_swing_class(sound_set, ranged)`（类行→裸行回退，主流路径与
`attack_swing` 同答）+ 分布钉死 (2,1,31,12)；消费半边 ✅（2026-11-09 出手声刀：ActionCode 迁入 Attack 沿——首见不算/持续攻不重响，`fire_swing`+`entered_attack`（sound.rs 纯层）+sync.rs gen 拍差分+art.rs 探针臂走 `attack_swing` 简式；类行〔AncientProtector 独家〕与远程档选音、施法声仍归余量〔动作码不带技能 4CC〕）。

**客户端触发可见性**（w3proto 现状，2026-11-06）：`GameEvent` 仅
`Damage{source,target,amount}` 与 `Died{unit,killer}` 两变体——死亡声、命中声
协议可见；**攻击出手/施法声走 EntityState 动作码差分**（Delta upsert 的
`action` 变迁，A3c 同源）；警报声（UISounds）待服务器侧「英雄阵亡/基地遇袭」
事件或客户端差分推导，归后续刀。

证据 dump `.w3cli-out/acceptance/a3d/`（不入库）；探针已删，零运行时改动。

## 4.7 语料二换重锚（2026-11-06，A3 系语料锁收口刀）——首锚数字整体漂移

A2b/A3a/A3d 时代（§4.3–§4.6）对「纯净版」首换语料钉的四道锁当日稍后
**全部翻红**：盘上四档 MPQ 再次被换（mtime 全体回拨至 11-05 21:42，时间戳
不可分辨；w3mpq 自第一百八十四刀零提交、四锁数字两跑稳定——漂移只能来自
语料替换本身）。对照：

| 锁面 | 首锚（纯净版一代） | 二换后（重锚值） |
|---|---|---|
| 四档 `.wav` 总数（listfile 枚举） | 3 882 | **3 771**（-111） |
| 带尾部填充条数 | 2 994 | **0**（「尾部填充是常态」叙事整体翻转） |
| MPQ 读失败白名单 | `GhoulWarcry1.wav` ×1 | **空**（坏尾已愈，可读且可走读） |
| `UnitAckSounds` 引用可读数 | 3 114 | **3 115**（缺席 33 条逐目录不变） |
| War3Patch listfile 列 `Units\unitUI.slk` | 列 | **不列**（按哈希仍可读，行数 836 不变） |

处置：三锁文件（`wav_corpus` / `sound_table_corpus` / `unit_sound_corpus`）
重锚至右列 + 叙事记档；`wav::parse` 尾巴容忍逻辑**保留**作稳健面（锁改钉
0——语料再换回带尾形态时翻转报警）；白名单机制留空保留。语料若三换，
按本节先例重锚——锁的价值就在抓住这件事。

## 4.8 A5 空间音效实测（2026-11-07，第二百四十五刀候选）——三列同值与两个边界

**空间参数真值（首跑实测）**：`UnitAckSounds.slk` 的 Min/Max/DistanceCutoff
三列**全表同值**——Min=3000 / Max=10000 / Cutoff=100000（1155 行无一例外，
分布锁钉死在 `sound_table_corpus.rs::spatial_columns_distribution_lock`）。
语义解读：3000 世界单位内全音量（约一屏——DotA 跨度 16384）、3000..10000
线性滚降、100000 截断形同虚设（地图永达不到）——原版事件声的模板值口径。

**分层落位**（IconProbe 同款纪律，w3render 不依赖 w3audio）：

- `w3render/src/sound.rs`：`attenuation()`（线性 rolloff 社区口径假设档——
  min 内全量 / 线性到 max / cutoff>0 且 d>=cutoff 硬截断 / `max<=min` 表缺席
  恒 1 不衰减）+ `pan_gains()`（线性 `(1∓pan)/2`，和恒一，无超越函数——
  恒功率 pan 要 cos/sin，§5.5 禁单下取线性）+ `spatialize()` 纯函数
  （volume×衰减、pan 写回）；`SoundGate` 增 `Listener`（每帧
  `pump_frames` 用 `scene.camera.center` + 视口半宽世界单位刷新），
  触发签名带源位置（`ClientView.entities` 直读 x/y）。
- `w3game/src/audio.rs`：`PlayJob.pan` + `Speaker::play_spatial` →
  `mix_samples`（mono 展开双声道各乘增益；**stereo/多声道只走音量不偏置**，
  见下）；mono 展开在重采样之前（声道形一次定形）。
- 宿主 `w3cli/src/art.rs`：`fetch` 把三列 f64→f32 直译进 `SoundData`
  （距离语义在渲染侧按听者算——相机在客户端手里，宿主只带参数）。

**两个边界（假设档记档）**：

1. **stereo 素材不 pan**：mono 款恒和增益用在 stereo 上会把居中播放整体
   减半（表观音量漂移），恒一增益又会在极侧放大 2 倍——无超越函数下没有
   两全的恒功率插值，v1 宁可不做。事件声语料全 mono（单位语音/战斗音效），
   立体声素材（音乐/环境）本就不做事件声。
2. **声源查不到 = 不空间化**：死亡当帧实体可能已从 `ClientView` 删除、
   残影单位位置陈旧——查不到位置就全量居中播（听不到位置就不假装知道
   远近）。听者（场景）缺席同款处理。

**混音记档**：多声并行由 rodio 系统混音器天然承担（`Sink::append` 排队
并行混音），`mix_samples` 的 `gain` 闭包 round+clamp 防爆音——不新做
pre-mix 机制。真机听感校验（衰减曲线斜率/pan 摆幅的主观口径）归真机
探针，与 fade 真值（143 刀）同账。

## 5. 已知边界（记档）

- **A0 只走读不解码**：PCM 样本解码归 A2；Huffman/ADPCM 解压归 A1。
- **mp3 in wav（fmt tag 0x55）**：安装语料未出现，解析器见过该 tag 只记
  目录不展开——真遇到再补。
- **WAV 尾部填充**（§4.3 首锚 → §4.7 二换重锚）：首代重打包 2 994 条带尾
  （76–1 824 字节 ADPCM 块对齐）；纯净版二换后 **0 条**。「文件比 `data` 长」
  的容忍保留：解码只用 `data_len`，`Wav.trailing` 记账不拒收（不再要求
  RIFF 声明与文件等长）。
- **声音表引用的 33 条素材本机语料里没有**（§4.4）：`HeroRanger` 战役游侠整组
  22 条 + `DreadLordMorphed*` 变身形态 4 条 + 建筑环境音 4 条 + 零散 3 条。
  接线时按「文件读不出 → 该事件静音」降级，不要当解析失败。
- **1 条表内笔误** `FrostwyrmPissed5,wav`（逗号当点）：解析器**不修**，只报
  `malformed_files()`；消费方若要兜底，按「逗号→点」重试一次即可。
- **No-Go 面**：A3 接线一旦开始，`w3render/src/app/` 就与客户端壳线共享，
  按 PARALLEL 铁律 4 错峰。
- **fuzz 靶**：A0 未挂（刀面控制）；A1 已挂（第一百八十四刀 `mpq_compress`
  直靶，首跑抓到 adpcm BitShift 移位溢出真 bug）。~~A2 的 pcm 解码面未挂~~
  （✅ **已挂**（2026-11-08，第三百一十刀）：`w3fuzz tests/audio.rs` 四靶——
  wav 走读 / mp3 probe / pcm 双解码 no-panic + 真语料等距抽样覆盖闸（WAV
  走读 100% 锁、双解码缺席 >5% 翻红——§4.7 语料再换先例的报警面）；**真
  MP3 帧种子评估定案：引库**（symphonia 自家 fuzz 已成体系，自家真值在
  probe 帧走读层，种子打 probe + 解码双面））；A3a 是纯数据表解析（无字节
  切片手算），未挂靶；接线后若引入播放缓冲再评估。
- ~~**Lever/BattleShip 两条越界**~~：✅ A1 已解（同 0x41 压缩，见 §4.1）。
