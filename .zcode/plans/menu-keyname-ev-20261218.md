# MENU-KEYNAME-EV 任务记录（2026-12-18·menu 台账 R473）

## 目标
消费 menu 台账 R471 节（MENU-CONFIRMFIX-W 28e52203）沿留移交①「0x201/0x203/0x309 键码语义名」（E-0167 未决⑤）＋兜底面②「倒计时初值写入方」（写方普查 disp32 全节＋caller 谱·站宿主归属落档前 extent 区间包含核验）。纯取证零码（零桥 capstone＋PE 直读·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）。

## 对账（开工第一步）
- 调度基点 HEAD=13edc251（快照）＝fetch 后现读 af0c79e2（RENDER-SIFLD3-EV R196·与本面零交集）＝班中前移至 8eeb82d4（ce3b7a7e MENU-COCFIRE-EV 续棒二 R472／589bb3da BATTLE-CARRY4-EV R534／dd3361ff BATTLE-CARRY5-EV R535／5faa5441 RENDER-SDBTAIL-EV R197／8eeb82d4 BATTLE-GTLNOTE-W R536·均非 menu 本面域）。
- 查库先行＝**双面均命中既档销案面**：①E-0167 未决⑤已由 E-0272 事实④（2026-11-18）销案（零桥 E-0174 键码门 48 行推导）——R471 移交行「0x201=RETURN 候选…不代证」为陈旧指针（未核 e0167.md 末尾增补节）；②倒计时初值写入方已由 E-0315 §Q5（2026-12-02）闭（Unicorn 真字节）＋e0246 批 h 已钉减量站 0x6f299133/slot25 尾跳——R471 移交行「原样」为陈旧指针。按「范围已被并行窗消费」先例转复钉对账窗；R471 兜底面（disp32 全节普查＋caller 谱＋extent 包含核验）在档未做＝本刀零桥真字节补全。
- 撞号让号：本窗初取 R472，被 MENU-COCFIRE-EV 续棒二先落库保号（ce3b7a7e·其面 R470 沿留① dialog apply 与本面零交集）→**改取 R473**。

## 证据 ID
E-0167（本刀增补节落档）·E-0174 D7 键码门·E-0272 事实④⑤·E-0315 §Q5·E-0277 残障 setter·e0246 批 h（0x6f299130 减量站/slot25 尾跳/三帧非空门）·E-0166（FUN_6f0aa0e0 SetText 同族）·R466 CDialogWar3/R467 CPlayerSlot。零新 REA job。

## 资源/REA 依赖
- Game.dll testdata 真字节（sha256 e04d1716…0c3a 动前实跑一致，探针内置断言）。
- 复用 evidence/parsers/probe_e0250e_cells.py（Img 定界/函数范围/锚点·importlib 同目录装载·先例 probe_e0250e_bodies.py）。
- .local/menu-keyname-ev/ 工作件（recon/普查明细 census_full.txt/run1/run2 日志）不入仓。

## 实现范围
- **S1 键码门 FUN_6f152dc0 真字节机械推导**：体界 [0x6f152dc0,0x6f153062)·头三段路径门（数字/字母恒等·F 带 +0x290·字节索引表 0x6f15312c×跳表 0x6f153064）＝50 行全推导；**0x201=VK 0x0d（回车）·0x203=VK 0x09（TAB）·0x309=VK 0x79（F9）·0x200=VK 0x1b（ESC）**；E-0174 D7 既档 25 行对合；gate caller 唯一=FUN_6f153710 宿主（站 0x6f15387d·extent 包含）。
- **S2–S4 倒计时域体级 SEQ**：FUN_6f29f580 own-body 19 条（初值写站 0x6f29f58c=0xf·文本刷新/拆钟/布防全锚）＋slot25 SEQ 12 条＋COC slot55 尾段锚＋vtable 七槽 dword 对合＋FUN_6f299130 own-body 16 条＋caller 谱。
- **S5 menu 带写方普查**：[0x6f288000,0x6f2a0000) 写态 disp32=0x194 恰 7 站·域归属分类（COC 倒计时域 4 站写方集闭＋跨域三站 CPlayerSlot/CDialogWar3/残障 setter）·七站 extent 区间包含核验全过。
- **S6 全节普查**：全 .text 143 站计数＋menu-glue 带清点＋盲区声明（lea/add 取容器址形态·域完备性由体级 SEQ 背书）。
- **新钉＝FUN_6f29f580 双入口路径**：装配布防 E8 0x6f2902a0（COC slot55 尾段·批 h 三帧非空门 je 0x6f2902ae 恰 3 站跳过的「倒计时尾段」·全库零在档）＋Show 重布防 E9 0x6f297d73（slot25）＝E-0315 §Q5 单路径模型精化。
- 落档：e0167.md 增补节＋台账 R473 节＋tr-glue 前沿 R473 置顶＋可写刀同笔挂「confirm arm 闭值精化」〔未消费〕。
- crates/ 零触碰·EVIDENCE.md/TRACKS.md 索引 token 零触碰（增补列 token 回填归索引窗）。

## 未决项
- R471 沿留③（FUN_6f0566d0 查询域逐站语义·E-0192 六带）原样；R471 沿留④（gameover.rs CONFIRM_KEY/CANCEL_KEY 标签勘正）归 E-0177 域窗（本刀 S1 已机器定谳 0x201=回车·其域窗可直接引用）；R472 沿留①–⑥原样（MENU-COCFIRE 续棒二移交）。
- disp32 直扫盲区（lea/add 取容器址后 [reg+小位移] 写形态）已声明；倒计时域写方集完备性由域函数体级 SEQ 全解码背书（S2/S4），全节 143 站仅作跨域普查维度。
- 残障 setter FUN_6f29c670 三 caller（0x6f296d90/0x6f2987f5/0x6f29a710）宿主 extent 未逐站核（E-0277 TeamSetup 域既档·零新增）。

## 验证结果
- probe_menu_keyname_ev.py **50/50 PASS**；双跑同哈希 **cfd7d8513450f513f1f9ad49aaf6e6b1074b2b32473af5af2047c007699624c2**（摘要 152 行/8217B 纯 LF·run1==run2 stdout 全等）。
- 自检红六笔全自身面修正（机器读数为准）：S1 字母门字节窗长 8≠6／gate caller 站址=宿主混淆（E8 站 0x6f15387d∈宿主 0x6f153710）／F 带 imm 场偏移 +2≠+3／slot25 SEQ 漏两 mov ecx,esi／三帧非空门 je 恰 3 非 1／全节扫描节界 None 回退。
- cargo 门不适用（索引 token 零触碰＝evidence_index_format 不适用）；全量未跑（多窗口令）。

## 共享档增量
docs/evidence/e0167.md（增补 2026-12-18 R473 节）＋.zcode/plans/menu-parity-ledger.md（R473 节）＋docs/tracks/tr-glue.md（已取证行前插＋可写刀行尾追加）——BLOBFILE 自落位前一刻 HEAD blob 构造（纯 LF 逐档核对）·显式 --base·提交前重 fetch。
