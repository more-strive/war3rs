# P2 存档恢复刀面（2026-11-16）

## 目标

地图会话/实体状态/玩家状态/Timer/触发器状态五面的存档**写入与恢复**：内容层
（写读原语+wire 面模型）+ 容器层复用（既有 `save` 块流/zlib 产品件）+
`world_state` 捕获/恢复 + 写入→读取→状态比较→继续推进测试。暂不实现网络同步
（存档命令族 0xa0006/0xa0007 泵面既有=E-0231 刀10，不在本刀扩面）。

## 证据 ID（全部在库，纯消费零新 REA job）

| E-ID | 消费事实 |
|---|---|
| E-0067/E-0076/E-0080/E-0081/E-0082/E-0092/E-0119 | 容器层整链（8B ChunkHeader {kind=载荷长低16, seq 单调, 双校验折叠}/zlib deflate wbits15 写·inflate 读·版本门 "1.1.4"/64 位字节偏移游标/WriteSession/read_save_archive）——既有产品件复用，不重写 |
| E-0210 | 写读原语对（写 byte=FUN_6f04dfa0/word=6f04e050/dword=6f04e1d0〔变体 6f04e0b0〕/float=6f0527d0/C 串含 NUL=6f04ea50；读 byte=6f04d3b0/word=6f04d420/dword=6f04d4f0〔stream_ensure(4)→copy→pos+4〕/float=6f0527b0）；Save/SaveDone 专用发送体（0x6f24e3a0 存档名@+0x18/0x6f24e510） |
| E-0211 增补C/M⑤ | **触发器存档六字段**（CTriggerWar3 槽 18=FUN_6f27bc30：FUN_6f04e1d0 写 dword×6 {+0x20/+0x58/+0x5c/+0x60/+0x74/+0x78}——唯一体级字段序证据）；+0x48/+0x64 kind 不在六字段内=不存档；Instance 存档=FUN_6f7f0690 逐名表面（形状级） |
| E-0231 | Timer 节点/族布局（[node+4] due float/[+0x10] 旗标 bit0 周期·bit16 在队/[+0x12] 使能/[+0x14] 序号/[+0x18] 回调目标；族 [+0x40] 当前时刻/[+0x44] tick 计数/+0x3c 自由链计数）；存档暂停站/SaveComplete 编排（预算 8000/恢复旗/CNetEventSaveComplete 0x40090096——泵面既有，本刀只消费状态域语义） |
| E-0213 面③ | 会话记录域（玩家表 stride 0x304；状态对象 +0x2288 tag/+0x610/暂停旗标 0x22bc） |
| E-0160 事实④ | 存档路径族（FUN_6f20db00：`"%sSave\Profile%d"` 空位搜索 <100000、档名 `"Profile%d"`、`"%s\\Campaigns.w3p"`@0x6f9701a8 唯一引用） |
| E-0165 | 存档飞屏 CGameSaveSplashDialog（"SAVING_GAME" 无交互等待屏——UI 面不属本刀） |

## 资源/REA 依赖

零新取证；语料=Booty Bay（war3.mpq 档内提取，既有测试同法）；目标二进制不
触碰（无活档锚新增；既有 save 测试的哈希门锚不在本刀改动面）。

## 证据契约（已证 vs 模型层）

**体级已证**：块头/游标/序号域/zlib 参数族（容器层全部）；写读原语对十枚 VA；
触发器六字段序；Timer 节点/族字段偏移；存档路径三件。
**模型层（显式标注，不冒充原版）**：内容分段帧（section 顺序+计数 dword）——
原版内容域帧未开档（E-0119 未决⑤：档级头/魔数未证）；五面 wire 布局中除
触发器六字段/Timer 节点字段外的字段集合与次序=模型（字段本身=引擎偏移
evidenced，集合编排=model）。
**Pending 沿留**：.w3z 档名/目录命名未证（语料缺，E-0119 未决④/E-0206）；
期望输出长=调用方供给（槽 12 param_2 语义，档内自描述未证）；块头校验被哈希
域未证（E-0092 未决②，写侧承载 crc32(载荷)）；压缩泵本体未实现（E-0081 公开
源码域转写归后续刀——写侧=RFC1950 stored 块，zlib 合法 level 0 输出，读侧
走真解码器=oracle）；载荷 >0xFFFF 读侧不可恢复（E-0119 未决③——写侧 ≤0xFFFF
分块）；实体引擎序列化面未证（E-0229 G-1 .wgc 288B 记录≠存档面——实体面=审计
摘要承载）；玩家 gold/lumber 等资源域未证（玩家状态面=会话记录九域 raw）；
JASS Instance 逐名恢复面=形状级（FUN_6f7f0690 只锚不展开——脚本全局/串堆不
入档，恢复后脚本域状态=重新装载产物）。

## 实现范围

- `crates/war3/src/save/content.rs`（新）：写读原语 WireWriter/WireReader（LE/
  IEEE/cstring-NUL/stream_ensure 截断面）+ `SavegameContent` 五面 wire 模型+
  encode/decode（严格 EOF）+ `zlib_store_stream`（压缩泵替身）+
  `write_savegame`/`read_savegame`（WriteSession/read_save_archive 复用）+
  E-0160 路径族 + Pending 清单常量。
- `crates/war3/src/save.rs`：`pub mod content` 注册。
- `crates/war3/src/world_state.rs`：`capture_savegate`/`restore_savegame`
  （引擎态⇄wire 面映射；恢复门=同图匹配/槽位数/描述符宽；报告=触发器应用/
  缺失计数+0x78 承载未应用注记）。
- `crates/war3/tests/save_restore_p2.rs`（新）：原语回环/触发器六字段序锚/
  容器合成回环（含 >0xFFFF 分块）/失败面（Inflate·SeqGap·Truncated·Trailing·
  SessionClosed·expected_len 等式）/路径族/Booty Bay 写→读→状态比较→继续
  推进（A/B 双链锁步）。
- `game_session.rs`：预计零改动（会话面经 `WorldEntryChain` 访问器读写）。

## 验证（收刀回填，实际输出）

- **触及套件** `cargo test -p war3 --test save_restore_p2`：**8/8 绿**
  （wire 原语回环+截断/触发器六字段序锚/多块合成回环 400 槽/失败面八则
  〔adler·SeqGap·Truncated·Trailing·长度等式·SessionClosed·TimerCallbackKind·
  FamilyCount〕/zlib stored 形状+真解码器 oracle/E-0160 路径族/Booty Bay
  写→读→状态比较→继续推进 A/B 双链锁步〔game_ms/hud/world_state/Timer 域
  逐项相等+恢复后毫秒前进〕/恢复门四门+零变更锚）。
- **同域回归**（主树，battle 窗在途修复合入后）：save 族 e0067/e0082/e0112/
  write_orch_e0092/write_session_e0092/complete_loop=3+5+8+7+10+7 全绿；
  game_session_e0212/world_entry_e0231/tick_runtime/entry_cmdqueue/
  netsession/worldclock/trigger_events=5+8+25+10+10+11+13+8 全绿；lib 288/288。
- **冻结树单变量**（HEAD 5cfac36f + 本刀四文件，`war3rs.ps1` 冻结 worktree
  配方）：save_restore_p2 8/8+lib 285/285+world_entry_script_e0231 **8/8**——
  主树该套件 2 挂（booty_bay_corpus_lane_smoke/bin_script_lane_double_run）
  单变量归因=battle 窗在途（冻结树零该挂），非本刀红。
- `cargo check -p war3 --tests`：本刀文件零错误零警告（唯一 warning=HEAD 既有
  mapload_e0212）；`cargo clippy --lib --test save_restore_p2`：本刀文件零命中
  （余警=HEAD 基线族 slot3/font/assetreg）。`rustfmt --edition 2021`：本刀
  四文件 --check clean（HEAD 自带漂移文件不触）。
- 多窗记录：battle 窗同场在途（world_state.rs battle 段/entity_store/
  tick_consumers 等）；本刀 world_state.rs 段与其分属不同文件区域，提交=
  冻结树同构 blob 直造（HEAD+本刀段）外科暂存，battle 段零卷入；期间共享
  target 两次 LNK1104 锁峰（已知模式，重试过）。
