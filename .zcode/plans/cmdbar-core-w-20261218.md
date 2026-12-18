# CMDBAR-CORE-W 任务记录（2026-12-18·battle 台账 R521·tr-battle 可写刀④收尾闭）

## 目标

R518（DOTA-CMDBAR-W 接续刀·7b8b996b）沿留①「发射核 FUN_6f3dc4d0 产品接线」消费落码：把 e0264 增补十五②既档 449B/159 条发射核逐站转录为产品承载，并接成 R518 `EmitCore` 显式输入闭包＝发射链（两发射臂→壳③→〔选择器〕→**发射核**）链面全落。tr-battle 可写刀④收尾闭。

## 证据 ID 与资源/REA 依赖

- **E-0264 增补十五②**（docs/evidence/e0264.md·RENDER-TAIL-EV R115）：发射核 FUN_6f3dc4d0 [0x6f3dc4d0,0x6f3dc691) 449B/159 条·ret 0x38 全形＋壳① FUN_6f3dc6a0（族谱参照）。
- **probe_render_tail_ev.py**（evidence/parsers·153/153 PASS 双跑同哈希 aa42be2e…）②段 34 站级字节钉（b_*）＝转录逐站交叉验证锚。
- **evidence/summaries/render-tail-ev-20261216.txt**（sha ddf2c6f2…·306 PASS）＋**cmdbar-applier-r474.txt**（sha f5d3a940…·31 PASS）＝S0 摘要锚。
- **E-0333 CMD-BAR-EV8/9＋消费注记二十四**（R518）：五体承载移交＋信封单推双消费链正名。
- **零桥细读通道**：evidence/parsers/zero_disasm_func.py（在库工具）对既档体 159 条引用级复读——零 REA job、零新取证（既档体机械读数），与在档 34 站钉全符。
- 基准哈希：Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（python 全哈希开工自核 PASS）。
- 本窗零新探针、零新摘要、零新 E-ID（消费注记十三落 e0264 增补十五②域）。

## 实现范围（crates 三件＋账目五件）

1. **新件 `crates/war3/src/game_hud/cmdbar_emit_core.rs`**：
   - 转录函数 `emit_core`（159 条逐站控制流）：六 dword 局部 `EmitLocals`{edx 直穿/vt+0xEC 返回/px/py/pz/旗(arg7∨arg9)}→&locals 整块作两虚通道 p7→第一信封 `DcEnvelope` 11 参（p4=arg5·p11=兜底 arg13==−1→0／arg14==−1→0x20）→vt+0xDC 第一次→x/y ucomiss 仅无序路由（jp 族无 jne）→arg5 vs arg6 整数 je 安静返 0→改写支（px/py=arg3 解引·pz=arg6）→第二信封（p4=arg6·p2=arg1+4 同）→vt+0xDC 重发→接受支＝arg8 门（==0 跳主体仍返 1）→SEH(0x6f40e800,0)→FUN_6f6715a0→`Emit180` 十参（p5=改写后 pz）→bit23 环旗对（or 0x800000/and 0xff7fffff）→arg7 门→FUN_6f662cc0(单位,1)→FUN_6f633980→返 1。
   - 显式输入闭包：`EmitVt`（slot_ec/dc/180 三虚通道）＋`EmitCallees`（五直调体＋bit23 位写对）——槽宿主/业务语义沿留不建模内业。
   - `ArmEmitWire` 臂形态接线：arg2/arg3=&pt 同址断言锁 EV8 信封形；R518 `EmitCore` 闭包直配（构造形两行同栈帧）。
   - lib 内建 9 向量（全等安静返 0/z 不等改写/NaN 路由/接受支全形/arg8 门/arg7 支/兜底矩阵/旗矩阵/A 臂端到端）。
2. **新套件 `crates/war3/tests/battle_hud_cmdbar_emit_core_r519.rs`**（件名沿派工快照号 r519 不改＝CMDBAR-PKT-EV probe_os_pkt_upstream_r472 落 R519 同例）：S0 既有摘要 HEAD blob sha 锚＋S1 常量钉＋S2 臂→wire→转录全链＋S3 Game.dll 字节门（probe 既钉 join＋本窗补钉 4 站）。
3. **`crates/war3/src/game_hud.rs`** +1 mod 行（python 字节级 CRLF 保形 823→824；班中他窗 resize_viewport 同档落库零冲突）。

### 本窗读法精化（机器读数为准·e0264 增补十五②原文不回改·消费注记十三登记）

1. **arg9 栈参改写站**（0x6f3dc571 `mov [ebp+0x28],eax`＝arg1+4 写回调用方栈槽）：原值先喂旗前置门、后被覆写；两信封 p2 同推 arg1+4。
2. **arg8 接受支门**（0x6f3dc614 `cmp [ebp+0x24],0`）：arg8==0→主体全跳**仍返 1**（je 0x6f3dc683）＝A 臂信封 arg8=0 语境无传播链；arg7 门只控尾部 FUN_6f662cc0 站。
3. **「全等→安静返 0」收窄**：x/y ucomiss 仅无序路由（jp→改写）·无 jne 站；整数值判定只在 arg5 vs arg6（je→安静返 0）。改写条件＝x 无序 ∨ y 无序 ∨ arg5≠arg6。
4. **两信封 p4 差**＝arg5/arg6（edx 载入站 0x6f3dc503/0x6f3dc592）＝A 臂 arg5..6 同值语境第二阶段不可达；B 臂 arg5=h/arg6=0 改写支可达。

## 验证结果（聚焦口径·全量未跑〔多窗口令〕）

- `cargo check -p war3` **EXIT=0**（零 warning）。
- 新套件 `battle_hud_cmdbar_emit_core_r519` **4 passed / 0 failed EXIT=0**（S3 字节门含本窗补钉 4 站机器读数首跑即验全符：0x6f3dc503 `8b5518`／0x6f3dc571 `894528`／0x6f3dc592 `8b551c`／0x6f3dc614 `837d2400`）。
- 同域回归全绿 EXIT=0：`battle_hud_cmdbar_emit_chain_r517` 5/0＋`battle_hud_cmdbar_assembly_r467` 5/0＋`battle_hud_e0333` 30/0＋`battle_hud_e0333m` 16/0＋`battle_hud_e0333n` 9/0（与 R518 记录同读数）。
- rustfmt 两新件 `--edition 2021 --check` **CLEAN**。
- `evidence_index_format` 回归（EVIDENCE 开发行变更后加跑）＝见提交前终跑记录。
- **lib 内建向量（mod tests 9 测）未跑**＝他窗在途 menuflow 域破 lib test cfg（focus4_tests.rs 等 24 error 非本窗面·零触碰零代修）；`--workspace --test` 形态另见他窗在途 camstate 域破 game_client bin（windowed.rs MousePanState）——均他窗面，本窗零触碰。
- 自检红三笔全自身面：向量 B 兜底断言笔误（arg13=−1 应短路 0）／S2 slot_dc 恒返 1 未走两阶段路（改计数式）／S0 摘要读数行断言错行——机器读数为准修正，钉值零改动。

## 未决项（沿留移交·第 522 轮起）

1. vt+0xEC/vt+0xDC/vt+0x180 三槽宿主语义＝对象域窗（e0264 增补十五②沿留③原样）。
2. 直调体五件业务语义（FUN_6f46f330/6f6715a0/6f6338e0/6f662cc0/6f633980）＝沿留。
3. 返 0 双义 no-op/拒收业务义＝运行期/对局域（⑧(b) 原样）。
4. 0x6f41bf00 回调体/0x6f40e800 SEH 包装体 own-body＝按需（558bec 函数体既钉）。
5. arg11/arg12 栈对局部（[ebp-8/-4] 读后未消费）语义＝按需。
6. R520（CMDBAR-GATE-EV·getter 对/入闸 own-body）沿留与 R519（CMDBAR-PKT-EV）沿留①–⑧原样。
7. lib 内建 9 向量补跑＝menuflow 域他窗收口后（套件 S2 已覆盖接线层主向量·内建为转录函数细粒度补充）。

## 对账与取号

开工基点 1c6c8660（任务面零消费）→初取 R519→班中让号两度：CMDBAR-PKT-EV 落 R519（19ac56af·os_pkt 输入域·零交集·其沿留⑨明记「发射链落码面归可写刀④窗」）→CMDBAR-GATE-EV 落 R520（66f4d155·getter 对/入闸 own-body＝本窗沿留空洞②③的取证闭合·零交集）→**终取 R521**。他窗班中三笔与盘面新增 M 件（camstate/menuflow 域窗）零触碰零代修零卷入。Codex 形提交 823b5dd9（fix(ui)）零卷入。

## 账目清单

docs/evidence/e0264.md（消费注记十三·BLOBFILE 自 HEAD blob 纯 LF 尾追加）＋battle 台账 R521 节（同口径）＋docs/tracks/tr-battle.md（前沿行 R521 置顶·R520 降前序＋可写刀④行翻全闭）＋docs/EVIDENCE.md（E-0264 开发行 token·mixed 行级锚替换）＋任务记录本件＝crates 三件＝工作件留 .local/cmdbar-core-w-20261218/ 不入仓。
