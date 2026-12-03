# LAN 对局内 W3GS 协议纯取证窗（E-0325 增补二）任务记录

- **日期**：2026-12-03
- **窗口性质**：纯取证窗（零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach；零桥 PE32 + Capstone 5.0.7 + `uc_emu32`/Unicorn 2.1.4 真字节对拍）
- **开工基点**：`HEAD = 7271d848b85bf9a797cbaf523d0b693df61ef14c`（领先 `origin/main = 5635c6cb` 1 提交；工作区他窗在途 `M docs/evidence/e0213.md` 不触碰）
- **目标二进制核验**：`testdata\WarcraftIIIFrozenThrone\Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（匹配）
- **证据 ID**：增补 **E-0325**（`docs/evidence/e0325.md` 增补二节，不占新 E-ID）

## 查库复引（命中即引用，不重证）

- **E-0325 增补一**：`NetProviderLTCP` 工厂/40 槽 vtable、W3GS 帧头 `[0xF7, op, u16 len]`、UDP 6112 五包（`0x2F..0x33`）、TCP 握手与大厅 15 包（`0x01/0x04/0x05/0x06/0x07/0x09/0x0A/0x0B/0x0F/0x1E/0x21/0x28/0x3D/0x42/0x46`）及四公共子块。
- **E-0109 / E-0200**：`CNetMessage` 9 / `CNetCommand` 77 / `CNetEvent` 51 全谱、`SLOT@GAMESETUP_WAR3_0003` 9B 布局（`+1` 下载进度 0..100/0xff）。
- **E-0210**：`CNetCommand` 70 具体命令码、命令泵 `FUN_6f3086a0` 68 分支、发送原语 `FUN_6f30f1b0`（0x400 上限）及六发送带。
- **E-0219**：记录外层 `0x1E/0x1F` 帧与泵批次 `[sender u8][len u16 LE][cmd_stream]`、rotate3 + `0x7a2d` 校验。
- **E-0231**：`CNetSession::SetGameState`（0..6 状态机）、世界时钟泵 `FUN_6f30ff00`（25ms/turn、5ms 子步）、分块出站冲刷 `FUN_6f312a40`（≤0x3fdB → `FUN_6f8444e0`）、提供者泵 `FUN_6f312490`（→ `FUN_6f840b60` + `[env+0x1c78]->vt+0x1c`）。
- **E-0271**：`Maps\Download\` 回调对 `0x6f30eae0`/`0x6f30eb00`。

## 目标与三大取证面

1. **游戏开始握手尾与地图分片传输全链**：`0x0B` 之后装载完成就绪握手（如 `0x08`/`0x23` 等）与 `0x3D MAPCHECK → 0x42 MAPSIZE` 之后的 `0x3F/0x43/0x44/0x45` 文件分片请求/传输/确认四包全链（触发条件与状态、分片大小与偏移/CRC/序号字段、ACK/窗口/重传语义）。
2. **对局内锁步帧同步族**：全量扫描 W3GS TCP 协议（`0x0C/0x1C/0x26/0x27/0x30/0x48/0x52` 及 `0x6f85xxxx..0x6f87xxxx` 全部 `push 0xf7` 与 TCP 收包分发跳表）、锁步定时器节拍源（延迟/回合长度动态调节）、命令帧逐字段序（time_increment / CRC / 玩家动作子块）、客机命令上行路径（`FUN_6f30f1b0 → FUN_6f312a40 → FUN_6f8444e0 → 0x26`）与房主汇集下发路径（`0x0C` / `0x48`）、ACK（`0x27`）与延迟调整。
3. **断线/掉线判定与重同步面**：超时门值（卡顿检测 `START_LAG`/`STOP_LAG`、`DROP_REQ`、心跳/断线超时）、`PLAYERLEFT (0x07)` / `LEAVEGAME (0x21)` reason 枚举域、校验不一致（desync / `0x27` 校验和比对）与主机/客机处置。

## 资源 / REA 依赖

- 仅本地只读盘面 `testdata\WarcraftIIIFrozenThrone\Game.dll`（PE32 + Capstone 5.0.7 + `uc_emu32`/Unicorn 2.1.4）；零 REA job；零 War3.exe 启动/attach。

## 实现范围

- 仅取证脚本、摘要与文档登记（零 `crates/` 修改）：
  - `evidence/parsers/probe_e0325_w3gs_ingame_static.py`
  - `evidence/parsers/probe_e0325_w3gs_ingame_emu.py`
  - `evidence/summaries/e0325-w3gs-ingame-static.txt`
  - `evidence/summaries/e0325-w3gs-ingame-emu.txt`
  - `docs/evidence/e0325.md`（增补二节 + 首批可落码契约 C9..）
  - `docs/EVIDENCE.md`（E-0325 索引行增补列）
  - `docs/TRACKS.md`
  - `.zcode/plans/menu-parity-ledger.md` 与 `.zcode/plans/battle-parity-ledger.md` 新节

## 未决项（收口状态）

取证面闭合情况（详 `docs/evidence/e0325.md` 增补二节）：

1. **面1（开局握手尾+地图分片）**：闭合——`0x23→0x08→0x0A/0x0B→state6/7` 就绪链全链＋`0x3D/0x41/0x42/0x43/0x44/0x45/0x3E/0x3F/0x40` 九包全链（6 态机、0x5A2 片上限、严格顺序、逐片+全档 CRC32、首波 8 片滑窗、ACK 驱动）。余未决②（`0x40` 载荷 16B 块与 `0x41` Router 收体中段）。
2. **面2（锁步帧同步）**：闭合——三跳表全解＋`0x26/0x27/0x0C/0x48` 全链＋批量泵/回合下发/EMA/journal/节拍链。余未决①（`0x6f870250` 归并体逐句与合并帧 op）、⑥（旗位业务名）、⑦（`0x26` tick 装填站）。
3. **面3（掉线/卡顿）**：主体闭合——`0x21→0x1B/0x06` 剔除链、保活门 `{30s,10s,30s}`、lag 60s 硬超时/45s 累计 cap、ping 对、投票序列化体。余未决③（对局内 `0x07` 发送通道零直调负结论）、④（投票载荷构造体）、⑤（`0x50/51`）。

## 交接

- 契约 **C9–C12** 就绪（e0325.md 增补二节），交 LAN 对局内消费写码窗；对局台账附节已登记对局侧接口锚点。

## 验证结果

- **静态探针**：`python -I evidence/parsers/probe_e0325_w3gs_ingame_static.py` 双跑全绿——`52/52 PASS`，摘要 `evidence/summaries/e0325-w3gs-ingame-static.txt` sha256 `b9c1b224146523f389c95ef7c61a938ad37e6f6f2c44a2b5eeb4231d64197819`（双跑同哈希）。
- **真字节对拍探针**：`python -I evidence/parsers/probe_e0325_w3gs_ingame_emu.py`（Unicorn 2.1.4，`.local/pylib`）双跑全绿——`6/6 PASS`，摘要 `evidence/summaries/e0325-w3gs-ingame-emu.txt` sha256 `fad696a28147cc1fc0e3a4b2ee15ebfbc494706624795cca5a51db306f32c6f1`（双跑同哈希）；E1=CRC32 整函数 4 向量对独立 IEEE 参考模型（含 `123456789→0xCBF43926`）；E2=回合 gap/op 窗口 6 例（暴露 `last==0→gap=latency` 怪癖与「gap 只在 0x0C 支」语义）；E3=MAPSIZE 进度窗 7 例（ECX=上报偏移、除数=总长，`total==0` 走 je 跳过支）；E4=批量泵等待式 7 例（`imul` 先截 32 位）；E5=0x26 总长式 5 例。
- **取证过程勘误（探针迭代暴露的手读错误，均已按真字节改判）**：①初读「0x1f 帧间隔 u16」类外推不涉及本窗；②回合 gap 公式初读为「op==0x48 走 cap」——真字节为「仅 0x0C 支计算 gap，0x48 立即下发 gap=0」；③MAPSIZE 进度初读「state*100/total」——真字节为「offset*100/total（offset=0x42 包上报的已收偏移）」；④批量等待初读无 32 位截断——`imul ecx,[node+0xc],1000` 结果 mod 2^32 后再 `mul`。
- **文档验收**：`evidence_index_format` 套件待跑（提交前随聚焦验证执行，见下）。
- **纯取证窗验证口径**：零 `crates/` 改动 → 无 cargo 套件触及；`evidence_index_format`（纯文档守卫）为唯一需跑套件。
