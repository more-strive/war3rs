# BATTLE-GTLNOTE-W 任务记录（2026-12-18）

## 身份与开工对账

- 窗口：war3rs battle 线写码窗（ZCode 派工体系，GLM-5.3-Flash）。任务书基点 HEAD=cec36a15。
- 开工 fetch：origin/main=cec36a15 与本地 HEAD 一致。台账末节现读=R534（BATTLE-CARRY4-EV，落库 589bb3da），初取 **R535**（当时零占号）。
- **班中基点前移与撞号让号**：班中 fetch 前移两笔至 5faa5441——dd3361ff（BATTLE-CARRY5-EV＝battle 台账 R535 先落库保号）＋5faa5441（RENDER-SDBTAIL-EV＝worldrender R197）。按「先落库保号、后到让号」本刀改取 **R536**（现读 R536 零占）。两笔与本窗交集=共享档三档（台账/e0278/tr-battle）→三 blob 全部自 5faa5441 HEAD 真身重建；EVIDENCE.md 与 crates/ 零触碰（本窗行修补与注记仍有效·面零被消费）。
- 基准哈希：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（testdata/WarcraftIIIFrozenThrone/）动前实跑一致（python hashlib 直读，路径不入命令位）。
- 工作树他窗在途：仅 `evidence/parsers/D…menu-keyname-evcensus_full.txt` 一个未跟踪件（MENU-KEYNAME-EV 域）＝零触碰零卷入。
- 查库先行：`git grep GroupTimedLife/6f70a0c0 -- crates/`＝native_table.rs:1202 登记行 + flags.rs[7] + nullctx/table/player 域既档引用 + jass_e0211.rs 断言（AI 块 fn 全=0x6f70a0c0 空桩）；本任务面（注记精化）全库零在档＝未消费确认。

## 目标

消费 battle 台账 R534（e0278.md 增补注记四定谳⑥）产品消费注记：`crates/war3/src/jass/native_table.rs` GroupTimedLife 登记项（`n("GroupTimedLife", "(B)V", 0x6f70_a0c0, true)`）地址注记精化——把「0x6f70a0c0＝语法检查器统一空桩（域形）·非 AI VM 真实现」的定谳落为登记注记。**注记级零行为改动**：不改分发逻辑、不改绑定结构、不改 NATIVE_TABLE 数据行（名/签名/fn_va/ai_only 四元组零改动）。

## 证据 ID 与依赖

- E-0278 增补注记四（BATTLE-CARRY4-EV，台账 R534，落库 589bb3da）定谳⑥：0x6f70a0c0 空桩身份精化。
- E-0330 Q1（1291/1291 binds to stub）／A063（reg=0x6f8932a7 fn=0x6f890a90）／C07（toggles +0x2d0 bit 0x100）／N33 既档 join。
- E-0211:2400（AI 块注册表站 0x6f6fbd11 绑 0x6f70a0c0＝语法检查器域形）。
- 零新 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零语料解析。

## 证据契约（写码前落；钉值逐条取自 e0278 增补注记四定谳⑥）

1. **钉值①（空桩身份）**：0x6f70_a0c0＝语法检查器 0x6f6f5d00 块统一空桩；体字节 `33 c0 c3`＋int3 垫×4；e0330 Q1「1291/1291 binds to stub」既档。
2. **钉值②（本表登记域形）**：native_table.rs 数据源＝e0211:2400 AI 块注册表（站 0x6f6fbd11 绑 0x6f70a0c0）＝语法检查器域形登记；ai_only 行 fn_va 均为该空桩。
3. **钉值③（真实现）**：GroupTimedLife 的 AI VM 真实现＝0x6f890a90（own-body 61B/19 条；AI VM 注册站 0x6f8932a7＝imm 场 0x6f8932a3−4；or 0x100 @0x6f890ab5／and 0xfffffeff @0x6f890ac1；e0330 A063+C07+N33 join）。
4. **验收输入/预期**：
   - 注记落码后 `cargo check -p war3` EXIT=0（触及面编译自查）。
   - NATIVE_TABLE 数据零改动：1291 行四元组全等（注记不触数据）——由既有套件 `jass_e0211` 全表机械对合兜底（AI 块 fn 全=0x6f70a0c0 断言不破）。
   - `cargo test --workspace --test jass_e0211` 全绿（native_table 同域定向套件）。
   - rustfmt --check 单文件幂等。

## 实现范围

1. `crates/war3/src/jass/native_table.rs`：GroupTimedLife 登记行上方加 3 行 `//` 注记（定谳⑥域形精化）——纯注释，数据行零触碰。
2. `docs/evidence/e0278.md`：尾追加本窗消费回执注记节（BLOBFILE 自 HEAD blob 纯 LF 构造·显式 --base；沿近期 `## 注记（…）` 头形）。
3. `docs/EVIDENCE.md`：E-0278 行开发列追加消费 token（「GTLNOTE-W 消费＝GTL 空桩域形注记（R534⑥）」·单段 30 字≤45·整格 84≤100）；行级编辑保原行尾（mixed 397 CR 逐行守恒）；同笔跑 evidence_index_format。
4. `.zcode/plans/battle-parity-ledger.md`：R536 节追加（撞号让号注记内置；BLOBFILE 自 5faa5441 HEAD blob 构造·显式 --base）。
5. `docs/tracks/tr-battle.md`：前沿行 R536 置顶（CARRY5 R535 行降次位；动态锚=第一条前沿行 1:1 前插；blob LF）。

范围外（零触碰）：flags.rs/nullctx/table/player 域（R534 已落既档引用，非本刀面）；TRACKS.md 总览指针行（陈旧快照 R359，归索引/文档窗，本刀不动只记观察）；TRACKS/tr-battle 可写刀标签行（本刀非可写刀⑤系列）。

## 验证结果（实际输出）

1. rustfmt：`rustfmt --edition 2021 --check crates/war3/src/jass/native_table.rs` → RUSTFMT-CHECK-OK（幂等）。
2. cargo check：`cargo check -p war3` → Finished dev profile in 7.48s，EXIT=0（增量，零整库重编）。
3. jass_e0211 定向套件：`cargo test --workspace --test jass_e0211` → **7 passed; 0 failed**（含 native_table_full_agreement 全表机械对合＋sample_native_anchors＋AI 块 fn 全=0x6f70a0c0 空桩断言），EXIT=0。日志 .local/battle-gtlnote-w/jass_e0211.log。
4. evidence_index_format（索引行改动面）：`cargo test --workspace --test evidence_index_format` → **5 passed; 1 failed**＝唯一红 `E-0264 开发列整格 119 字超 100`＝**HEAD 既存红与本刀无关**（28e52203/fdd7bf53/d4723596 三窗同判例连续移交·归其域窗零代修）；本刀 E-0278 行=单段上限套件（全行遍历）通过＋整格以同式机械复刻核 **84≤100**（补丁脚本断言：整格 84·三段 38/14/30 全≤45·CR 守恒 397）。日志 .local/battle-gtlnote-w/eif.log。
5. 全量未跑（多窗口令）。

## 未决项

- TRACKS.md TR-BATTLE 指针行 cell 陈旧（前沿行现读 R359·实际已至 R536）＝归索引/文档窗，本刀不动。
- E-0264 开发列 119 字超限＝HEAD 既存红持续移交（判例链 28e52203→fdd7bf53→d4723596→本窗），归 E-0264 域窗（单位呈现链消费窗）收口时一并迁「索引行迁移」节。
- 沿留移交（R537 起）＝R535（CARRY5）沿留①–⑧承原样（①0x89f 微体带②FUN_6f8a4580 体级③FUN_6f675d20 体级④FUN_6f5f2f40 caller 面⑤FUN_6f633860 体级⑥FUN_6f677ef0 余六 caller 宿主⑦链关支 ai=0 可达性⑧R529 沿留②–⑤）——均归取证窗按需，本刀不取。
