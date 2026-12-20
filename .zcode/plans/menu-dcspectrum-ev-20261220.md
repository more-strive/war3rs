# 任务记录：MENU-DCSPECTRUM-EV（menu 台账 R529·纯取证零码·2026-12-20·续棒二）

## 目标

R527 节沿留移交①兑现：24 他类 +0xDC 站逐站对象类归容＝同位移跨类谱（E-0271 域）。

## 证据 ID 与依赖（查库先行·引用即闭清单）

- R527 DC 站表既档引用即闭（本会话前刀·25 站全谱＋CLoading 语境唯一站 0x6f0907c3）。
- 24 宿主既档身份 grep：e0264（发射核 FUN_6f3dc4d0 449B 既档·发射 caller 容器 FUN_6f571400·0x6f4af8xx 同构第二簇沿留）、
  e0333:1715（第三转发壳 FUN_6f41bd50→发射核）、e0169/e0335:272（订单受理门前门二 0x6f654890）、e0229 表 f3/f4
  （terrain 变换带 0x6f758300/0x6f759880）、e0328:816（call[+0x7c] 宿主表「terrain 带」）、e0250（放置体 FUN_6f635de0）、
  e0250e-cells-scan（0x6f533ab0/0x6f581db0/0x6f5cd700 'A' 记录·0x6fbb81d4 串址面）、e0250g-agile-asm（0x6f56f980/0x6f56fb70）。
- 零新 REA job；Game.dll sha256 e04d1716…0c3a（动前实跑一致）。

## 实现范围（四桶归容谱）

1. **桶一 vtable 直 RTTI 恰 11 站**：CAbility* slot265 {AcidBomb/Transmute/DrunkenHaze}＋slot83 DamageBonus 四族
   {Corruption/Freeze/Frost/Lightning}＋共享体 {0x6f56f980 ClusterRockets+HealingSpray slot47 双 RTTI／
   0x6f56fb70 BallsOfFire+DeathAndDecay+FlameStrike+Monsoon+Starfall+Tranquility slot48 六 RTTI／
   0x6f6b00d0 ArtilleryVolcano+BuffArtillery slot54 双 RTTI}＋CSelectable 族放置体 0x6f635de0（slot54 六类共享
   {CCaptainAI/CDestructable/CItem/CSelectable/CUnit/CWidget}＝E-0250 既档 join）。
2. **桶二 caller-RTTI 恰 4 站**：DarkSummoning（一级）/Blink（一级·e0264 沿留邻域 join）/IncinerateArrow（一级）/
   Move（二级∈0x6f5e02f0 vt 槽体）＝ability 域。
3. **桶三 既档域 join 恰 7 站**：发射核 0x6f3dc4d0×2（e0264/e0333）/发射容器 0x6f571400×2（e0264:641）/订单前门二
   0x6f654890（e0169/e0335）/terrain 带 0x6f758300+0x6f759880（e0229/e0328）。
4. **桶四 静态零进入通道候选恰 2 站**：0x6f4bfbe0/0x6f581db0＝E8 恰 0＋全节区 dword/imm32 恰 0＋无 vtable＝四通道零
   （比 R597「284f90 有 imm32 注册站」更强的零＝静态不可达候选·cells 域既档面邻接·运行期承原样）。
5. **谱定谳**：+0xDC 槽同位移跨类谱＝能力/特效域主带 15 站（slot265/83/47/48/54 槽位各异·共享体形态并存）＋对局对象域
   1 站＋既档域 7 站＋静态零通道 2 站＝偏移跨 vtable 布局广泛复用·**与 CLoading（slot55）零跨类触发**＝R527
   「唯一触发面＝屏 1 重进谱」维持成立。

## 账目（文件清单）

- docs/evidence/e0271.md（增补·DCSPECTRUM-EV·纯 CRLF 尾追加·CR 279→284 守恒断言）
- docs/tracks/tr-glue.md（前沿 R529 置顶·动态锚第一条前沿行〔R528 已落码形行〕1:1 前插·未触区字节恒等断言内置）
- docs/EVIDENCE.md（E-0271 行本窗世系 token 三段瘦身〔S55RETRIG（R527）/SEQ（R522）/CASE1FIX（R523）＝承载
  S55RETRIG-EV/SEQ-EV2/消费注记五各节头在档机械核〕＋尾 token「；DCSPECTRUM（R529）」＝格 154→159≤160·段全≤50·
  CR 守恒·恰一行差）
- evidence/parsers/probe_e0271i_dcspectrum_ev.py＋evidence/summaries/e0271i-dcspectrum-ev.txt（两新件·PATH=blobfile）
- .zcode/plans/menu-parity-ledger.md（R529 节·BLOBFILE 尾追加）
- 工作件留 .local/dcspectrum-ev-r529/（recon5·facts.json·gen_probe3·build_blobs4·dbg9·blobs/）不入仓
- crates/ 零触碰；本记录为工作树形。

## 验证结果

- 探针 probe_e0271i_dcspectrum_ev.py **27/27 SELF-CHECK ALL PASS**（S0 哈希＋24 站逐站 vtable/caller/zero 通道复验
  ＋桶计数 vtab=11/caller=11/zero=2＋total24）。
- --write 双跑＋--check 复跑同哈希：sha256 d2b607b6fef6433da1175bfc3070217939ee7c10d92e38575156fb0d91545fda
  （摘要 2250B 纯 LF）。
- PIN=builder .local/dcspectrum-ev-r529/{recon5→facts.json→gen_probe3} 机械注入零手抄；生成期自检红 1 笔全检查侧
  （探针 secs 五元组解包）——机器读数零改动。
- evidence_index_format：受保护 swap 跑法（读数见班中记录）。
- 全量未跑〔多窗口令〕。

## 班中记录

- 续棒令受理（R527 节沿留移交①·取证窗身份·前身＝本会话 S55RETRIG R527 8996b50f4＋核转笔 4c27bf96d 已落库）。
- 开工 fetch HEAD==origin/main==88d42a67e（FLAPMODEL 核转笔顶·menu 台账末节现读 R528）＝取 R529（「## R529」零占用；
  PANELDEEP＝battle 台账 R598/Q2FARM＝render R257＝异台账零撞）。
- 件名谱 dcspectrum/e0271i 零占用；盘面他窗在途件零触碰零卷入；sentinel clean。
- 格长手估误差继续登记（token 组合两度实测核·终值 154→159 脚本回填）；tr-glue 前沿锚＝写码窗「已落码」形与取证窗
  「已取证」形并存＝动态锚改按 first_line 前缀构造（硬编码「已取证」形锚 count=0 假阴性一次）。

## 未决项／沿留移交（R530 起·按需域窗）

1. 桶四两件静态零通道的运行期可达性（函数指针/表槽·他机承原样）。
2. 桶三 0x6f571400 发射容器 extent/体级（e0264 沿留承原样·域窗按需）。
3. 0x6f654890 前门二体级（e0169/e0335 沿留承原样）。
4. 共享体 slot47/48/54 多 RTTI 装填机制（vtable 表邻接布局·域窗按需）。
5. R527 节沿留②–⑤承原样。
