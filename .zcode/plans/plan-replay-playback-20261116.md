# P2 录像回放刀面任务记录（2026-11-16）

## 目标

- 完善 .w3g 命令块解析（回放读侧流走查：跨块明文+装载组文法）；
- 将录像命令映射到 GameInput/NetCmd（ChainRecord 装载映射+暂停族投影）；
- 建立固定帧回放、暂停、退出和结算（ReplayPlayback 驱动器）；
- 对未知命令保留结构化错误（PlaybackStop/Failed{PumpError}，不猜跳过量）。

## 证据 ID（纯消费零新取证）

- E-0214（容器格式面/记录链/增补段真档形态）+ E-0219（定谳① bac0 装载文法、
  事实① 记录对象/顶层帧泵、事实③ 0x1f 路驱动、刀16 登记校验向量）；
- E-0210（刀G 泵 param_2 槽位透传、刀E C 段录像态 env+0xbe4==1 再串行化、
  E 段 0x1f→缓存为 0x22）+ E-0213 面②（0x01/0x02 构造对）；
- E-0230 增补段（跨块连续/尾部 11B 周期链/块宽 8192）。
- 目标哈希开刀前复核：Game.dll = e04d1716…0c3a 吻合登记值。

## 资源/REA 依赖

- 无新 REA job（纯消费刀）。语料=evidence/experiments/e0230-rt/ 三档
  （runA/A2/A3，sha256 与登记值逐档复核吻合）。
- 消费期字节扫描（python 一次性，D:\temp_replay_scan）：真档主流=
  11B 周期全域分布（周期形 690/1322/1250 处；"22 04" 722/1419/1386 处），
  全域零「连走两帧」起点——结论与实现已登记 e0214.md 消费注记三。

## 实现范围（文件白名单内：replay/netcmd/game_input/frame_driver+测试）

1. `crates/war3/src/replay.rs`：`Replay::plaintext()`、`PlaybackStop`、
   `StreamFrame`、`LoadGroup`、`next_load_group`（bac0 装载组语义）。
2. `crates/war3/src/netcmd/chain.rs`：`ChainRecord::from_replay_frame`
   （b940 装载锚 slot=子码归一/+0x15=0）；`netcmd/pump.rs`：SuppressReason
   补 PartialOrd/Ord（抑制计数表键）。
3. `crates/war3/src/frame_driver/replay_driver.rs`（新子模块）：
   `ReplayPlayback`/`PlaybackState`/`PlaybackFrameReport`/`PlaybackSummary`
   ——固定帧回放（装载组→入链→链步进→暂停投影→journal）、终态
   Stopped/Failed/Exited/Settled、request_exit、summary 结算面。
4. `crates/war3/src/game_input.rs`：`replay_command_toggle`
   （0x01→Pause/0x02→Unpause，其余 None 不造）。
5. `crates/war3/tests/replay_playback_e0214.rs`：新套件 8 测。

## 验证结果（冻结 worktree 单变量，基 6366b525）

- 新套件 replay_playback_e0214 **8/8**（装载组文法/跨块连续/真档三档结构化
  止步+向量 B 锚/from_replay_frame 映射/全周期〔计量钉值 round=3 fold=8
  credit=33〕/双跑确定性〔journal+summary 等值，合成+真档〕/退出+Failed/
  game_input 映射）。
- 同域回归 14 套件 148 测全绿（replay_e0214 10〔2 skip=语料缺席门〕/
  replay_corpus_e0230 6/replay_record 6/netcmd_e0210 23/netcmd_pump 18/
  netcmd_pump_slots 11/input_cmdqueue 10/game_input 5/frame_driver_e0231 6/
  chain_live 10/input_route 11/input_stamped 8/camera_state 15）
  +lib 285 全绿+evidence_index_format 5/5。
- `cargo check --all-targets` 零新告警；rustfmt --edition 2021 --check
  七文件 FMT-CLEAN。
- 主树验证被两窗在途改动挡 lib（save/tick_exec/world_events/e0231.md）——
  冻结树单变量配方（工具链 #46/#327 同款）。

## 未决项

1. 0x10/0x22 等非 0x1e/0x1f 记录体 schema（E-0219 未决③/u2）——真档回放
   全流走查解锁前置=补证循环；本刀以结构化止步承载，不猜。
2. FUN_6f30ff00 驱动源（e0219 u7）+回放期泵槽运行期实证（+0x15 装载路径
   写方）=他机/动态窗。
3. 发送者解析机制（e0219 u3）——驱动 sender_of 逐帧显式供给。
4. 世界侧回放结算接线（SS/gameover 录像路六步）=下游会话域。
5. deflate 压缩泵与 Recorder 既有沿留面不动。
