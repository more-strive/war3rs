# BATTLE-HOTKEYTRIG2-EV 任务记录（battle 台账 R605·2026-12-20·续棒）

## 目标

调度续棒令＝本窗 R603 节沿留移交现读第一优先未闭件＝**①+0x5ac 热键域装载写方（注册域窗）**，并处理续棒对账中发现的 R603 两笔遗留（写方普查初扫误零勘正＋R603×e0328 既档重叠对账注记）。

## 身份与对账

- 开工 fetch HEAD==origin/main==**5bc992c53**（＝TAKERPROT2 续棒 R604 已落库·其窗 ListSessions idle 已收班零撞车）＝台账末节现读 R604＝取 **R605**（「## R605」零占用）。
- 班中基点前移两笔：**a741e3684**（MENU-FRONTGATE3-EV glue·E-0271 零交集）→**d16fedd76**（RENDER-SPI render·零交集）＝blob 全部自落位前一刻 HEAD blob 现读构造·显式 --base。
- 同轨避让：BATTLE-TAKERPROT2-W 续棒（R604 已收班）/RENDER-GATE790-EV 续棒/MENU-FRONTGATE3-EV——零交集。

## 对账两笔遗留（续棒中发现的 R603 问题）

1. **R603 写方普查初扫误零（勘正）**：R603 ⑦/台账 R603 ⑥「+0x5ac 写方恰 0 站＝零静态直写」系检查侧误读——recon11 输出被 head 截断，机器真值 16 站（C7×10＋89×6）当时已入 PIN 且探针 S7 按数据对拍通过（16==16 vacuous pass），但手写叙事声称零。本刀勘正笔修正 e0335 ⑦ 行＋台账 R603 ⑥ token＋R603 摘要 ⑩ 行自相矛盾叙事（「恰 16 站＝零静态直写站」）＝**R603 探针/摘要重锁**（R581-9 先例）：新摘要 sha256 eb9b9c3aaf7055201b449af7e8c9e99b9b3e83751b8e650795beef61cd7c91cd（9681B）、新探针 sha256 7e9a78bddd2cf0f65b6702b963b3c0e9c7b56f62028d0aa086f0a4cb125a813f（78762B），98/98 --write 双跑＋--check 复跑；e0335/台账/tr-battle 三处哈希引用同步更新。
2. **R603×e0328 既档重叠（对账注记）**：R603 窗查库按面关键词（换算/热键）grep，漏了交叉地址 grep——e0328 增补五十三（R578 CINEGATE-EV7）已 full-SEQ 换算体本体专有 callee 四件＋16 小体 own-body（FUN_6f2753f0 控制组写入原语/FUN_6f272320/FUN_6f39c5b0/FUN_6f371760/FUN_6f2529a0/FUN_6f252a10/FUN_6f39c720/FUN_6f69f5f0/FUN_6f37a570/FUN_6f0576f0 等），增补五十四（R581 CINEGATE-EV8）已闭 FUN_6f379b40 543 条＋FUN_6f3752c0 真界三分＋0xd0142=GetIssuedOrderId 哨兵。本刀新节登记既档 join（原节文本不回改）；**R603 沿留②五臂体逐支与 R581① 同面并案**（其已给 FUN_6f375ea0 373B extent）防后续窗重复领取。R603 仍有的独立增量：字母域投递链（0x3519c0→0x3520f0→CSelectMode slot3）、27 订单 id 对拍链、FUN_6f39c5b0 热键查读定性。

## 证据 ID 与查库复用

- E-0335（R603 沿留①＋⑦ 负结论行）；e0328 增补五十三/五十四（既档 join）；e0310（FindButton {a0,orderId} Hash8 键对）；e0325 增补五十四（EscMenu +0x5ac 帧槽域＝跨类噪声归判）；E-0005（FUN_6f023e00 偏好）；HUD-PRESENT-EV2 B4（FUN_6f324ad0 键串族）；L158（FUN_6f399720 tooltip getter）。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致。

## 实现范围（取证闭合面）

1. **设键装载链全闭（R603①）**：
   - **wrapper FUN_6f358750** 40B/20（fastcall；CGameUI getter 门→FUN_6f34dcb0）＝**caller E8 恰 35 宿主全落能力类构造带**（0x6f41 大簇＋0x6f412/415/416/417/47f/4d0/506/507/50d/54b/590/5e1/62c）＝能力类构造期注册热键坐实。
   - **分派体 FUN_6f34dcb0** 28 条 ret 0xc：臂1 FUN_6f398780 查读→FUN_6f3b1060→FUN_6f3b1090；臂2 FindButton→FUN_6f3b1090。
   - **FUN_6f398780** 105B/42＝12 卡槽按键值对查读（[bar+0x154]+8·4×3·stride 0x10·门槛 [rec+0x94]→**[rec+0x190]→[ability+4]==a1∧[+8]==a2**＝FindButton Hash8 键对线性孪生）＝caller 恰 13＝命令栏键域家族全簇。
   - **FUN_6f3b1060** 36B/14（[rec+0x190]→ability→FUN_6f3b1090 写 [ability+0x5ac]→刷新）；**FUN_6f3b1090** 6B thunk（写站 0x6f3b1096）；臂2 直写 [rec+0x5ac]（record 自有域·两存并存如实）；FUN_6f3b1050/0x6f3b1020 孪生 thunk 零静态引用（判零谱式）。
   - **FUN_6f3ac790** 266B/82 tooltip 刷新（[rec+0x190]/[rec+0x188] 门→FUN_6f399720→FUN_6f3aea90·caller 恰 7）＝设键后热键显示刷新闭环。
   - **FUN_6f398d90** record 热键 getter 13B/3（[ecx+0x190]→+0x5ac·E8=0）。
2. **loader FUN_6f3ab180** 2494B/695 extent/sha 钉（逐句沿留）＝能力数据应用大体（FUN_6f023e00/FUN_6f324ad0/FUN_6f3a7960 热键清位 callee 域锚）＝+0x5ac 初始写站 0x6f3ab81b；0x6f3ab363/0x6f3ab96e 伪宿主标签勘正（真宿主本体贴）。
3. **写方普查 16 站分类**：值写 4＋清零 9（析构/复位域）＋跨类噪声 3（e0325 EscMenu 既档/0x6f347665 结构拷贝带/0x6f35f691）。

## 未决项（沿留移交 R606 起）

①FUN_6f3ab180 逐句（695 条·域窗）②FUN_6f3a7960 热键清位体 own-body ③FUN_6f3aea90 tooltip 装载体 own-body ④0x6f347665 结构拷贝域归判 ⑤0x6f3b1050/0x6f3b1020 零引用运行期通道（他机）⑥a1/a2/v 实参值语义与热键字符映射（他机）⑦R603 沿留②-⑦承原样（②与 R581① 并案）＋R601/R602 余沿留承原样。

## 验证结果（实际输出）

- probe2 `python -I evidence/parsers/probe_e0335_hotkeytrig2_ev.py --write`：**90 passed, 0 failed**；复跑 --write／--check 同读数。摘要 evidence/summaries/e0335-hotkeytrig2-ev.txt 6063B 纯 LF sha256 ebeb984167cb392fc142ef6ca20b500085914d8addc05230a3d8d5e476200e86；探针 sha256 0ca53802894f8e80…（57339B）。
- R603 重锁 probe：98/98 --write 双跑＋--check（摘要 eb9b9c3a…9681B·探针 7e9a78bd…78762B）。
- evidence_index_format（受保护 swap 跑法·cargo exit 0）：**6 passed 0 failed**（恢复 sha256 对拍 IDENTICAL）。
- 生成期自检红三笔全检查侧（probe2 引号继承/站址 0x6f3987cf→cc·0x6f3987d7→d4 跳站 vs 比较站机读校正）＝零 PIN 值改动。
- **全量未跑（多窗口令）**。

## 账目

docs/evidence/e0335.md（勘正 ⑦＋哈希引用＋增补 HOTKEYTRIG-EV2 节）＋battle-parity-ledger.md（R603 ⑥/哈希勘正＋R605 节）＋tr-battle.md（R603 前沿哈希勘正＋R605 置顶）＋EVIDENCE.md（E-0335 行 R598/599 合并瘦身＋「；HOTKEYTRIG2（R605）」）＋evidence/parsers/probe_e0335_hotkeytrig2_ev.py＋evidence/summaries/e0335-hotkeytrig2-ev.txt（两新件等号形）＋R603 probe/summary 勘正重锁两件（等号形）＋本记录（工作树形）。工作件留 .local/battle-hotkeytrig-ev-r602/ 不入仓。crates/ 零触碰。
