# 任务记录：BATTLE-CINEGATE-EV 续棒三（battle 台账 R563·纯取证零码）

## 目标

R560 节沿留移交四件（调度续棒令三·令文引「R562 节」＝实为 R560 增补三十八节沿留清单·沿留指针「R561 起」与台账节序错一格＝序号笔误如实登记）：①泵宿主 FUN_6f05f710 内部（timer 域）②+0x90/vt 对偶语义名（帧消费域）③FUN_6f38c9f0/6f38f250/6f3af120 业务名（联盟域）④CBuffIndicator +0x854/+0x878/+0x99c 三域业务名（buff 域）。

## 证据 ID 与资源/REA 依赖

- 源档：e0328.md 增补三十八（R560·沿留母本）＋E-0176（①引擎主循环/第二泵既档 join）＋E-0333（④CBuffIndicator 主 vt/slot23·24 表 join）＋E-019（单例访问器 join）＋E-0139（双表句柄体 join）＋R560 增补三十八（CSimpleFadeTimer 定谳 join）。
- 本窗新证据：E-0328 增补三十九节；探针 evidence/parsers/probe_e0328_cinegate_ev33.py＋摘要 evidence/summaries/e0328-cinegate-ev33.txt。
- 零 REA job（零桥 capstone＋PE 直读）；Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0）。

## 开工对账与取号

- fetch 后零前移＝battle 台账末节现读 R562（CINEWIRE 续棒 R562 消费落码·crates 面零触碰）＝取 R563＝「第563轮」pickaxe 全库零命中。
- 班中基点前移三笔＝a1199bb59（CINEWIRE R562）/fd6db8a63＋9f67d6932（MENU-CWIRE-EV menu R501/R502）＝EVIDENCE.md 行级不相交（CINEWIRE R562 又把 token 挂表尾列＝第三笔同款·本笔代迁）＝blob 自现 HEAD（9f67d693）重建·显式 --base。

## 定谳面

1. **面①泵宿主**：FUN_6f05f710 [0x6f05f710,0x6f05f944) 564B/168 own-body 全形（E-0176『引擎主循环』join·线程名锚 0x6f956618 体引用机证）＝timer 泵站窗（0x6f05f82c→**0x6f05f833 主泵唯一 caller 站复钉**→cmp edi,0x102 门→test [esi+0x44],2 第二泵门→FUN_6f059b00 E-0176 join→泵带四站·tick 0x6f154d30）＝**E-0170 未决②『泵宿主内部』闭合**（深层逐支沿留域窗）。
2. **面②帧 slot25/26 对偶**：SMF/CFrame 两 vt slot25(vt+0x64)/slot26(vt+0x68) 四成员＝SMF slot26 首门 `cmp [esi+0x90],0`＝**+0x90 读方锚**＝CFrame slot26 全局活动帧清指针形（[0x6fbb9d98]→0x6f09cca0）/slot25 子树遍历形＝方向配对承 R558 站表·业务语义名域窗沿留不推断。
3. **面③buff 遍历带**：**FUN_6f38c9f0 383B/123 own-body＝CBuffIndicator 八槽遍历匹配体**（容器 [this+0x154]+8·域门 [edi+0x978]·匹配键 [edi+0x134]）＝caller FUN_6f34cdb0 120B/42（CGameUI 选择带·单例访问器 0x6f34f3a0·+0x404 帧传参·选择域 callee join）＝FUN_6f38f250 66B/24 遍历分派／FUN_6f3a9190 350B/115 句柄清理壳（0x6f037350 join）＝业务域=CGameUI HUD 帧选择/buff 指示器清理带。
4. **面④CBuffIndicator 布局域**：ctor FUN_6f37eaf0 381B/108（双 vt 写站·PDB 路径锚 0x6f98f3e0·+0x980 CEventTimer/+0x978 持引用/+0x97c 子帧/**+0x99c=CSimpleFadeTimer**（'Misc' 双偏好→FUN_6f318330））＝dtor FUN_6f3862b0 145B/43＝**R560『[外壳+0x99c]=CFadeTimer』勘误候选机证（实为 CSimpleFadeTimer）**＝+0x854 ctor 零触＝延迟构造沿留。

## 未决项

①引擎主循环深层逐支②帧 slot25/26 业务语义名（帧消费域窗）③FUN_6f38c9f0 容器管理器业务名（联盟域窗）④CBuffIndicator +0x854 延迟构造域与 +0x134 匹配键业务名（buff 域窗）。

## 验证结果

- 探针 **88 PASS / 0 FAIL**＝--write 双跑＋--check 复跑同哈希 **sha256 d39aeef5dc5ec4ca327cd7d30e6101414fe3842adab831c744552be2c8783d5e**（摘要纯 LF·探针 sha256 830c1d6cd4d156dadb854191867f2f21a68c4881d8a40f732d8945e9fc40ce89）。
- 自检红一笔全自身面（E5 沿留清单 token 引 R562 实为 R561＝HEAD blob 权威面为准修正）；SEQ 块 builder 机械生成零手抄＋NUL 自检内置；纯取证零 crates＝cargo 门不适用＝**全量未跑（多窗口令）**。

## 账目与收尾

- e0328.md 增补三十九＋台账 R563 节＋tr-battle 前沿 R563 置顶＋**EVIDENCE.md E-0328 行第三笔表尾列代迁笔**（CINEWIRE R562 token 代迁＋裁「消费注记＝可旗供给…（12-18）；」早段〔e0328 消费注记 MOUSE-SELECT-W 节既有承载〕＋加 R563 token·整格 134≤160·CR 守恒）＋探针/摘要两新件＋任务记录。
- 沿留移交（R564 起）＝①引擎主循环深层逐支②帧 slot25/26 业务语义名③容器管理器业务名④CBuffIndicator +0x854/+0x134 业务名＝**R560 沿留①②③④就此闭合**＝落库即收班不自任接续〔落库即补位制〕。
