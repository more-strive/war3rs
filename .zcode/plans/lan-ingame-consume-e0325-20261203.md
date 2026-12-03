# LAN-INGAME-W：E-0325 增补二 C9–C12 消费写码窗（2026-12-03）

- **窗口性质**：纯消费写码窗（零 REA job、零新 E-ID、零 War3.exe 启动/attach；本机运行禁令沿守）。
- **开工基线**：`HEAD = c21d28a2ebd64d8c4ae4c65a41ece0d2c06d1b98`（`git fetch` 后核对，与开工要求 `>= c21d28a2` 吻合）。`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- **目标**：消费 `docs/evidence/e0325.md` 增补二契约 C9–C12，补齐局域网开局后链路：
  - C9 地图分片传输族（`0x3D/0x41/0x42/0x43/0x44/0x45/0x3E/0x3F/0x08/0x1C/0x23`），IEEE CRC-32 单源（`0xEDB88320`，`b"123456789"→0xCBF43926`），MAPSIZE 进度算式，下载记录 6 态机，`Maps\Download\` 落盘；
  - C10 锁步帧同步（`0x26` 上行批量泵 + 批量等待算式；Router 收 `0x26`/回合下发 `0x48|0x0C` 含 gap 算式；Client 收帧去重/EMA/journal/`0x27` ACK）；
  - C11 掉线面（`0x21`→`0x1B` 剔除 + `0x06` relay；被踢收 `0x1B`；`0x1C` reason；保活间隔表；lag 硬超时/累计 cap；`0x29/0x14` ping 对）；`0x10/0x11` 投票载荷按未决④不结构化；
  - C12 屏 11 Start 交接：Host Router 角色（`0x0A/0x0B`→state3→`0x23/0x08`→state6→回合下发）、Client 状态机 `5→6→7`；`0x0C/0x48` 载荷按泵批次 `[sender u8][len u16][cmd_stream]` 解包产出命令泵接口。
- **证据与摘要锚**：
  - `docs/evidence/e0325.md` 增补二 事实⑦–⑩ 与契约 C9–C12、未决①–⑦；
  - `evidence/summaries/e0325-w3gs-ingame-static.txt`（sha256 `b9c1b224146523f389c95ef7c61a938ad37e6f6f2c44a2b5eeb4231d64197819`，52/52）；
  - `evidence/summaries/e0325-w3gs-ingame-emu.txt`（sha256 `fad696a28147cc1fc0e3a4b2ee15ebfbc494706624795cca5a51db306f32c6f1`，6/6：E1 CRC32 / E2 gap / E3 MAPSIZE / E4 批量等待 / E5 0x26 总长）。
- **资源/REA 依赖**：无新 REA；真字节布局以已登记 `Game.dll`（上述哈希）Capstone 静态对拍为准（本窗现场反汇编仅重读同档真字节，未入证）。
- **勘正（本窗以真字节为准，登记不占新 E-ID）**：
  1. 回合下发帧实际 `[F7][op][u16 len][u16 gap][u16 crc16][data]`，`len` 字段 = 总长 = `8 + data_len`（空回合 `0x0C` = 6B 帧且无 crc/data）。增补二事实⑨「len 补丁 +0xc（总长=12+data）」与真字节不符，按真字节落码。
  2. `0x26` 载荷 CRC 为**首部** `u32`（`[u32 crc32(body)][ChatHdr][u32 tick][payload]`，`len = 8+body_len`），非尾部；E5 归为长度函数窗口 `send26_len(count,plen)=(6+count+plen)&0xFFFF`（实呼 `plen=8+payload`），空体编码退化为 4B 帧（`[F7][26][04 00]`），不作线锚。
  3. 客户机 `0x3D` 后记录置 **1（可调度就绪）**：`0x3E`/`0x3F` 收包门均为 `[rec+0x240]==1`，事实⑧「有→0 / 无→2」与两门矛盾；`0x42` 以 `state=1` 报，`offset==总长` 表供者、`<总长` 表请求方（路由器调度器以 offset 分池）。
- **未决项（严守，不猜）**：① ACK 归并体/合并帧 op；② `0x40` 16B 块与 `0x41` Router 收体中段；③ 对局内 `0x07` 通道；④ lag 投票载荷（`0x10/0x11` 不结构化，仅透传丢弃）；⑤ `0x50/0x51`/`0x47` 语义；⑥ 观察者预算/旗位业务名；⑦ 出站 `0x26` tick 装填站（本窗以客户机本地回合计数作 tick，接口参数化）。
- **实现范围（独占文件面）**：
  - `crates/war3/src/glue/w3gs.rs`：op 常量、CRC-32 单源/表、`crc16_of`、`batch_wait_ms`、`map_progress_byte`、`turn_gap_ms`、保活间隔表、新 TCP 包编解码（`0x08/0x1B/0x1C/0x23/0x0C/0x48/0x26/0x27/0x29/0x14/0x3E/0x3F/0x41/0x43/0x44/0x45`）、`TurnActionRecord` 与泵批次解包；
  - `crates/war3/src/menuflow/lan_net.rs`：Host Router 角色（就绪链、地图调度/直供分片、锁步收/发/ACK、lag/保活/剔除）、Client 状态机 5/6/7 与下载/上传/锁步（`LanIngameEvent` 独立事件通道，不改 `LanNetEvent`）；
  - `crates/war3/tests/menu_lan_ingame_e0325.rs`：双摘要 SHA-256 锚 + E1–E5 真字节向量 + 双实例真 TCP 回环 e2e。
- **禁止修改**：`world_runtime/`、`script_runtime/`、`render/`、`window/`、`audio.rs`、`soundinfo.rs`、`glue/mod.rs`、`glue/ctrlrt*`、`menuflow/runtime.rs`、`bin/game_client/`。
- **验证**（2026-12-03 实测输出）：
  - `cargo test -p war3 --lib -- glue::w3gs menuflow::lan` → `23 passed; 0 failed`。
  - `cargo test -p war3 --test menu_lan_ingame_e0325` → 5/5（双摘要 SHA-256 锚＋E1–E5 窗口向量＋双实例真 TCP 回环：缺图分片下载→全员 `0x23/0x08` 就绪→`0x26/0x0C/0x48/0x27` 锁步→`0x1B` 踢出）。
  - `--test menu_lan_e0325` → 5/5；`--test netcmd_e0210` → 10/10；`--test netcmd_pump_e0210_e0178` → 5/5；`--test netcmd_pump_slots_e0210` → 6/6；`--test evidence_index_format` → 5/5。
  - 单文件 `rustfmt --edition 2021 --check`（w3gs.rs / lan_net.rs / menu_lan_ingame_e0325.rs）→ FMT_OK。
  - `cargo check -p war3 --lib` → 绿（本窗触及的两模块含在内）。
  - 未完成项（非本窗缺陷）：`cargo check --workspace --all-targets` 与 `./war3rs.ps1 test` 被并行窗在途文件阻断——`render/frame3d.rs` E0596、`audio.rs` 语法半成品、`world_runtime/item/slk.rs` E0600、`tests/tail_win_audio_render_20261203.rs` 语法半成品；待并行窗落定后由总装窗复跑全量。
