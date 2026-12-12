# ERRATA-BATTLE-W 承伤域勘误注释消化窗（2026-12-12，对局线注释级零行为小窗）

## 目标

消化 dcd1beba（WSIM-W7，对局台账 R243）`docs/evidence/e0247.md` 勘误注记一登记的受影响产品注释：①受影响清单两处「36B 差报」旧记法按勘正更新（36B→三臂报体满写窗 0x2C；「+0xc=1/0」位位读法→1/0 位实在报+0x10、报+0xc=this 指针）；②承伤/日志域「36B 差报」「+0xc=1/0」与 e0231 WS28 三键旧记法（'rel^'/'beg^'/'sig^'）全量残留普查一次清；③`e0247.md` 勘误注记一追加「产品注释已消化」注记。纯注释级零行为改动，零新 REA job、零新 E-ID。

## 开工对账

- 基准哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`、Game.dll `e04d1716…0c3a`。
- 台账末节实读＝**R243（2026-12-12 WSIM-W7 dcd1beba）**，与任务书快照一致，无让号/转窗需求；INDEX-battle.md 首行 R243 已落库同证。
- `e0247.md` 勘误注记一现读为准（动前 L265–271）：受影响清单两处＋生效范围（仅「36B」记法与「+0xc=1/0」位位读法；vt+0x20=差报接收槽／TARGET=[watcher+0x40/+0x30]／旗 0x2000/0x1000 主结论零涉及）。
- 触及件行尾动前核：三 `.rs` 纯 LF（i/lf w/lf）；`e0247.md` 盘面纯 CRLF 271 行（blob LF）。

## 勘误依据

`docs/evidence/e0247.md` 勘误注记一（WSIM-W7 R243 落档；依据＝E-0231 增补 WS29 B2/B5 机械解码＋raw ws16t/ws16w asm 全列表）：

- (a)「36B 差报」→满写窗 **0x2C**：三臂报体满写窗＝0x2C（+0..+0x28 共 11 dword；报基址＝`LEA EDX,[EBP-0x30]` 传参站）；整数差报发射体 FUN_6f10d5d0 报体同 0x2C。
- (b)「+0xc=1/0」→**1/0 位实在报 +0x10**（af00/ace0=0、ade0=1）；**报 +0xc=this 指针**（ace0/ade0 写 ECX；af00 写 0）。

## 消化清单（五处，仅注释行）

| # | 文件:行（动前） | 来源 | 旧记法 | 消化形 |
|---|---|---|---|---|
| 1 | `world_runtime/receive_damage.rs` L48 | 勘误清单① | `vt+0x20(36B 差报)` | `vt+0x20(差报，报体满写窗 0x2C)` |
| 2 | `world_runtime/receive_damage.rs` L61–63 | 普查命中 | 「差报 36B 布局与 tag」（E-0248 锚） | 记法勘正注（0x2C＝+0..+0x28 共 11 dword＋勘误档指针＋9 dword 像引 `FloatDiffReport`） |
| 3 | `world_runtime/receive_damage/journal.rs` L24 | 勘误清单② | 「含 36B 差报 wire 像」 | 满写窗 0x2C 勘正形＋wire 像＝E-0240 §⑤ 登记 9 dword 面 |
| 4 | `world_runtime/receive_damage/life.rs` L87–88 | 普查命中 | 「36B float 差报」 | 9 dword＝E-0240 §⑤ 登记面＋满写窗 0x2C 勘正注＋逐 dword 对齐未核沿留 |
| 5 | `world_runtime/receive_damage/life.rs` L99 | 普查命中 | 「36B wire 像」 | 9 dword 全量 wire 像（登记面）＋满写窗勘正 0x2C 指针 |

行号随消化漂移（595/147/117 行），以符号检索为准。

## 普查报告（任务②）

- 承伤/日志域「36B」残留：消化后 `crates/war3/src/` 域内仅剩勘正注记形态三处（`receive_damage.rs` L63、`journal.rs` L24、`life.rs` L89 的「『36B』记法勘正…」引述形），旧记法零残留。
- 「+0xc=1/0」：`crates/war3/src/` 唯一命中＝`world_sim_sub/request_queue.rs` L492 勘正锚引述（WSIM-W7 已落正确形态），零未消化残留。
- 三键旧记法 'rel^'/'beg^'/'sig^'：`crates/war3/src/` 唯一命中＝`world_sim_sub/request_queue.rs` L326/L343/L489 勘正锚引述（'ler^'/'geb^'/'gis^' 正形在档，hex 不变），零未消化残留。
- 域外同字面量「36B」（零触碰，非差报域）：`camstate/cinematic.rs`（朝向矩阵 36B 透传）、`game_hud/frame_slot14` 系（事件 36B 存档）、`render` 系（顶点流/交织步长/累加体 36B）、`glue/cases/replay_saved_score.rs`、`loader/installroot.rs`、`fx_env/lightning/resolver.rs`——各系自身 wire 结构真 36B，与差报记法无关。
- `motion_chain/journal.rs`、`script_runtime/tick_exec/journal.rs`：零命中（无差报域残留面）。
- 报 +0x10 位位读法（1/0 位实在报+0x10、报+0xc=this）：承伤域产品注释无旧位位句落点＝普查零命中，无需改动。

## 未决项/沿留（登记不取证）

1. `tests/receive_damage_e0240.rs` L9/L854 注释残留「差报 36B …」——`tests/` 域属本窗可写面外（任务书允许面＝`crates/war3/src/` 注释），登记沿留归其域窗顺手消化。
2. `FloatDiffReport` 9 dword 登记像与 0x2C 满写窗的逐 dword 对齐未核（勘误注记一生效范围仅记法勘正，位映射语义不属本窗裁决面）——`life.rs` 注内沿留在档，消费归后续取证/消费窗。

## 实现范围

零行为改动：`FloatDiffReport` 结构、`dwords()` 返回、全部函数体与常量零触碰；仅 `//!`/`///` 注释文本。允许触碰面核符（src 注释三件＋`e0247.md` 消化注记＋本任务记录），避雷清单全数零触碰（WSIM-EV10 域＝ws17 系/e0231.md/e0250.md/battle 台账/tr-battle.md；MENU-EV20 域；AUDIO-W6 域；`world_sim_sub/**`）。

## 验证结果（聚焦口径；全量未跑〔多窗口令 2026-12-05〕）

- 残留复查：域内「36B」仅剩勘正注记形态；「+0xc=1/0」／三键旧记法零未消化残留（grep 实跑）。
- 行尾守恒：三 `.rs` 纯 LF 动前动后一致（595/147/117 行，0 CRLF/0 bare CR）；`e0247.md` 纯 CRLF 271→272 行（bareLF=0/bareCR=0，原子追加脚本核符）。
- rustfmt：三触及件二跑收敛幂等（两轮 sha256 全等）。
- `cargo check -p war3 --lib` EXIT=0 零告警（6.59s）。
- `cargo test -p war3 --test receive_damage_e0240` **19/19 EXIT=0**。
- `cargo test -p war3 --lib receive_damage` EXIT=0（0 命中/1112 过滤——域内无 lib 内嵌单测，测试目标编译绿）。

## 账目

- `crates/war3/src/world_runtime/receive_damage.rs`（注释×2，593→595 行）
- `crates/war3/src/world_runtime/receive_damage/journal.rs`（注释×1，145→147 行）
- `crates/war3/src/world_runtime/receive_damage/life.rs`（注释×2，113→117 行）
- `docs/evidence/e0247.md` 勘误注记一追加「产品注释已消化」一行（CRLF 271→272；blob 以 commit 落位前一刻 HEAD 重造复核）
- 本任务记录 `.zcode/plans/errata-battle-w-20261212.md`（新件）
- `EVIDENCE.md`/`TRACKS.md` 零触碰（索引 token 归收班窗，R186/R189/R224/R242 先例）；本窗无索引行变更。

## 零卷入

他窗在途件（WSIM-EV10 域 ws17 系 jobs/raw／e0231.md/e0250.md/battle 台账/tr-battle.md、MENU-EV20 域、AUDIO-W6 域、plan-sess_30216a08、render 域）零触碰零卷入；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn、零 REA job、零新 E-ID。
