# RNG-EV 纯取证窗任务记录（2026-12-03 开工／12-04 落档）：对局线 E-0328 U-M18 终裁——JASS 随机发生器

## 目标

终裁 `docs/evidence/e0328.md` 未决 U-M18（阻塞级）：`GetRandomInt`／`GetRandomReal`／`SetRandomSeed` 背后真实的随机发生器；裁定产品 `script_runtime::jass_rng::JassRng`（E-0253 §7 转录）与 `render::particle2::StormRng`（E-0322／E-0326）两模型孰是，判 E-0253 §7／E-0269 §6 伪码读法错在哪一步。

- 窗口性质：纯取证窗（零 `crates/` 行为码、零 REA job、零 `War3.exe` 启动/attach）。
- 四问：Q1 入口与状态指针（逐级调用链）；Q2 核定谳（`0x6f199400` 逐句＋真字节向量）；Q3 初始化体与 `SetRandomSeed` 通道；Q4 包装的范围映射与端点向量。
- 模板：`.zcode/plans/dispatch-template.md`「窗口公共段」。

## 开工核对

- `git fetch` 后 HEAD＝origin/main＝`dbf39e2f`（`docs: DOC-W 任务记录——状态陈述对齐 12a61a17 实测`）。落档前再 `fetch`：HEAD＝origin/main＝`7b0fc312`（其间他窗落 `991deb55` GREEN-W、`cd3edf96` AI-DRIVE-W〔台账 R82〕、`30d87027`／`7b0fc312` E0331b-EV）。
- 二进制哈希（`testdata/WarcraftIIIFrozenThrone/`）：`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（13,187,048 B）✓；`War3.exe` `487622df…5e0f2` ✓；`Storm.dll` `f8f519cf…e63eb` ✓。
- 工作树他窗在途改动（不碰）：开工时＝`crates/war3/tests/common/{mod.rs,jass_corpus.rs,native_ledger.rs}`、`crates/war3/tests/{jass_tick_exec_e0211_e0231.rs,world_entry_script_e0231.rs}`、`docs/evidence/{e0269.md,e0328.md}`（GREEN-W 在途件，已随 `991deb55` 落）；落档时＝ITEM2-EV（`docs/evidence/e0309.md`、`docs/EVIDENCE.md` E-0309 行、对局台账 R81 节、`docs/TRACKS.md` 同几句）、LAN 子屏消费窗（`menuflow/*`、`glue/*`、`tests/menu_lan_subscreen_e0331.rs`）。
- 台账末节「下一刀」：`docs/TRACKS.md` TR-BATTLE ⓪ 记「②取证班＝E-0328 U-M18 RNG 核冲突（阻塞级）」——未被被动过。
- 任务书引用核对：E-0253 §7／E-0269 §6／E-0328 U-M18、U-M10／E-0309 U-I18／E-0322／E-0326／E-0306 在当前 main 可见。

## 证据 ID

- 引用不重证：E-0253 §7（核伪码出处）、E-0269 §6／主摘要 §12（包装 asm、表 dump）、E-0322 Q6／E-0326 事实④（61 词模型与四步向量）、E-0306 C2–C5（CRT 种子 `"SpRi"` 初态真字节）、E-0309 Q2a-5（`RandThreshold_Gen@0x6f8806a0` 与 `DAT_6fbb81d0=-1.0f` 运行期值）、E-0328 增补一第 5 条（CRT BSS 浮点常量静态初始化器）、E-0231／E-0239（CIpse ctor `0x6f103d60`、Agile mgr ctor `0x6f02cf00`、`0x6f035f30`）、E-0211（名表：`GetRandomInt 0x6f1e43e0`／`GetRandomReal 0x6f1e4420`／`SetRandomSeed 0x6f1f64b0`）。
- 本窗零新 E-ID：增补落 `docs/evidence/e0253.md`「增补二」（理由见下「归属定案」）。闭合（经回指，不改原登记档）：E-0328 `U-M18`／`U-M10`、E-0253 §12 未决⑥⑦、E-0269 未决⑤、E-0309 U-I18（两发生器关系）。

## 资源／REA 依赖

- 零桥 capstone（`evidence/parsers/zero_disasm_func.py`）＋`uc_emu32.py` 执行台；共享 REA 桥全程未用（零 job）。
- 产物（均入 `evidence/`，LF）：`parsers/probe_e0328_um18_rng_static.py` → `summaries/e0328-um18-rng-static.txt`（sha256 `e0ffa3bb41014c7a8ed99989a660d306f154961f6c911bacd59c040a4d309c11`）；`parsers/probe_e0328_um18_rng_emu.py` → `summaries/e0328-um18-rng-emu.txt`（`fe2306516ee846adba97e04ee933afc82befe06a8ee2cbcabf95a68370709c03`）；`summaries/e0328-um18-softfloat-vectors.txt`（执行通道副产，2000 行，`509b6b8b19f78489f63f2dd78b25396858df8097e72448acaf7173c376e27ba2`）。
- 产品只读实跑（不入仓）：rustc `#[path]` 直编 `crates/war3/src/script_runtime/jass_rng.rs` 与 `world_runtime/softfloat.rs` 两个只读台（`.local/rng-ev/`，收尾已删）。

## 归属定案（任务书「二选一」）

增补落 **`e0253.md` 增补二**，不落 e0328.md／e0269.md。理由：

1. 错误读法的出处是 E-0253 §7「RNG 核 FUN_6f199400」一段（「表=DAT_6f964e48 dword 表（索引域上界由回绕常量推 ≥244 项）」），其 §12 未决⑥⑦由本次事实闭合——增补归事实被勘正／补全的档。
2. 写入即与他窗产生文件交集：开工 `git status` 实测 `docs/evidence/e0328.md` 与 `e0269.md` 为 GREEN-W 在途未提交改动（`M`）；落档时 `e0309.md` 为 ITEM2-EV 在途改动。`e0253.md` 工作树当时干净。
3. U-M18／U-M10（E-0328）与未决⑤（E-0269）的闭合经对局台账末节追加与 `docs/EVIDENCE.md` 行内指针回指，不改两档正文；三档原文的勘正由各归属窗按增补二·7 勘误候选表落笔。

## 定谳摘要（全文与逐句清单见 `docs/evidence/e0253.md` 增补二）

- **Q1**：三个 native 都取进程级全局单例 `[0x6fbc5fb0]`（CIpse 会话管理器对象首 8 字节，非每 VM 一份；ctor `0x6f103d60` 以 `0x69707365` 初始化）→ `0x6f199400`。`SetRandomSeed@0x6f1f64b0`＝`init(JASS 流, seed)`→步进一次（首抽值另用）→尾跳 `0x6f675fe0(首抽值)` 补 45 条引擎 TLS 流。直取站共 11 处（另 8 处列于增补二·3）。
- **Q2**：四处表读是 `[reg+0x6f964e48]` 字节位移寻址——回绕后计数器＝**字节偏移**（模 188/212/236/244 B＝47/53/59/61 词）；`mixed=rol1(t[o24])^rol2(t[o16])^rol3(t[o8])^t[o0]`，`new=old+mixed`。真字节五种子各 32 步与产品 `StormRng` 读法全等；产品 `JassRng`（＝E-0253 §7 元素下标读法）160 步零相同。表＝64 词（核可达 61 词）；E-0269「272 dword」＝随机表 64＋浮点坡道 80＋CRC-32 128 词。错读步＝把 Ghidra `&DAT_6f964e48 + u`（字节偏移）读成 dword 元素下标。任务书疑点「JassRng 把字节偏移读成了元素下标」两通道证实。
- **Q3**：`0x6f1ae7e0`：`init(seed)={seed, (seed%61)<<2 | (seed%59)<<10 | (seed%53)<<18 | (seed%47)<<26}`；45 流：流 k＝init(L_{k+1}.值)，L₁=init(s)；引擎开局经存根 `0x6f632270` 在 `0x6f280690`（地图旗 0x8000：置位用定值 `'war3'`，否则开局累加器）与 `0x6f280340` 重置。
- **Q4**：`GetRandomInt(a,b)`＝`a==b→a`（不步进），否则 `a + ((u64)r × ((|a−b|+1) mod 2³²) >> 32)`，基址恒为首参；`GetRandomReal(a,b)`：`|*a−*b| < 2.0e-7f`→返 *a 不步进，否则 `*a + span × soft_add(1|r&0x7fffff, [0x6fbb81d0])`，槽运行期＝**−1.0f**⇒ 值域 `[*a, *a+span)`；引擎软浮点三原语为截断式（非 IEEE）。

## 未决项

闭合（经回指）：E-0328 `U-M18`（阻塞级）／`U-M10`、E-0253 §12 未决⑥⑦、E-0269 未决⑤、E-0309 U-I18 关系。

新登（`e0253.md` 增补二·9，均不投 job）：

- **U-R1** 开局累加器的数据块来源与取值语义（`0x6f280690` 的 `[ebp-0x3ca8]`、`0x6f280340` 的种子 `[ebp-0x1c8]`）——承载开局种子前须补证。
- **U-R2** 地图旗位 `0x8000` 的 `mapflag` 名未核。
- **U-R3** `0x6f30d9c0`（JASS 流状态只读指纹）的调用方与用途（E8/E9 与 imm32 取址皆零）。
- **U-R4** 其余 34 处 `rng_init` 调用站各自的种子来源（非本窗范围）。
- **U-R5** 同一条 JASS 流的间接取用（经指针转传）未穷尽；11 站是直取站。
- **U-R6** 运行期/真机验证为零。

待开窗口：**换核写码窗**（纯消费，候选池 7 条见增补二·8——`jass_rng.rs` 换核与 `init`、`GetRandomInt`／`GetRandomReal`／`SetRandomSeed` 三臂、自指钉重钉、引擎 45 流与开局补料可后置；换核牵连全库回归）。

## 实现范围

纯文档＋探针，零产品码：

- `docs/evidence/e0253.md`：认领块＋文末「增补二」（·1 定谳／·2 证据与复现／·3 Q1／·4 Q2／·5 Q3／·6 Q4／·7 勘误候选 14 行／·8 换核候选池 7 条／·9 未决 U-R1..U-R6）。原文一字未改。
- `evidence/parsers/probe_e0328_um18_rng_{static,emu}.py`、`evidence/summaries/e0328-um18-rng-{static,emu}.txt`、`evidence/summaries/e0328-um18-softfloat-vectors.txt`。
- `.zcode/plans/battle-parity-ledger.md` 文末追加 R83；`docs/EVIDENCE.md` 只动 E-0253 行（开发列＋增补列各加一段）；`docs/TRACKS.md` 只动 U-M18 相关几句与轮号指针。
- 共享文档落法：工作树含他窗在途改动（`docs/EVIDENCE.md` E-0309 行、台账 R81 节、`docs/TRACKS.md` 同几句），提交 blob 一律由 `git show HEAD:<路径>` 字节＋本窗增量直造（`路径=blob文件`），盘面按各行尾（CRLF／LF）只落本窗增量。
- 不碰：`crates/**`、`docs/evidence/{e0328,e0269,e0309}.md`、REA 共享桥。

## 验证结果

- 执行台标定：`python -I evidence/parsers/uc_emu32.py <Game.dll> --selftest` →「-- 自检 10/10 PASS」。
- 静态探针：`== 合计 217/217`；执行探针：`== 合计 33/33`。收尾复跑各两遍，「摘要正文＝探针 stdout」逐字节相等，摘要 sha256 与上列一致。
- 产品只读实跑：`jass_rng.rs` 四个状态各 8 步与 M1 转录 32 值全等（即「M1≡产品 JassRng」）；`world_runtime/softfloat.rs` 对向量档「2000 行；不符 add=0 sub=0 mul=0」。
- `cargo test --workspace --test evidence_index_format`（rustc 1.100.0；主目录，`7b0fc312` 的 `crates/`＋他窗在途改动）：首链 LNK1104（链接现象，非测试红），重试一轮 `test result: ok. 5 passed; 0 failed; 0 ignored`。
- 未跑：`./war3rs.ps1 test`／`build` 全量（取证窗零行为代码，按模板「不跑全量」）；运行期/真机（零）。
- 提交：`4c0cc79f`（10 文件；四份共享件走 `路径=blob文件` 通道、父＝基点 `7b0fc312`），已推送 origin/main（全局代理配置下快进，未改配置）。提交后逐文件核对：四份共享件 `HEAD` 字节与本窗 blob 全等、行尾 LF；`docs/EVIDENCE.md`／`docs/TRACKS.md` 的删行均为被本窗改写的旧行；盘面相对 `HEAD` 的差异恰为他窗在途（E-0309 行、台账 R81 节、TRACKS 同三行），未被卷入或覆盖。
- 收尾：`.local/rng-ev/` 草稿删除；留 `.local/rng-ev/keep/`（两个 rustc 只读台的源码与输出、`evidence_index_format` 日志、复跑／提交／推送日志），不入仓。

## 流程偏差自记

- 执行探针的 M1（元素下标读法）转录首版把回绕写成「值−步长＋常量」，与 Ghidra／产品的「原值＋常量」不同——由 rustc 只读直编产品 `jass_rng.rs` 对拍暴露（seed 0 首步须 `3eea5665`），入库前改正并加「M1≡产品 JassRng」钉。
- 增补二的核汇编清单手排版曾有一处抄错并漏 5 条尾声，入库前改为由静态摘要机械重排（62 条逐条对账）。
- 勘误候选初稿把 `***0x6fbc5fb0**`（Markdown 粗体＋取址）误列为笔误，入库前删除。
- 草稿脚本一次经 bash heredoc 打补丁致转义被吃，改为 Write 工具重写；草稿脚本与只读台均不入仓。
