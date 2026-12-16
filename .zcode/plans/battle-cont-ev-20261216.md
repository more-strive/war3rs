# BATTLE-CONT-EV 任务记录（battle 台账 R429·2026-12-16）

## 目标

接棒窗（前身 BATTLE-NEXT-EV sess_aa1b68b8 已收班 R422=60121ae6）：消费 battle 台账 R422 沿留④＝R409 沿留⑥「kind0x100 两发送体臂选条件与 0xa0010 回落臂分派条件」（R396 勘误追记一沿留③·R395 沿留②原样接转·三度照录接转链 R415⑦/R416⑥/R417④→R422④ 未被消费·e0213 域静态可闭件）＝纯取证零码。开工对账现读台账末节 R426＝初取 R427＝落库前重 fetch 发现 BATTLE-CMDBAR-EV6（ce9703ca）/EV7（760177ce）（e0333 命令卡 P4 sink/脏计数域·与本窗零内容交集）已先落库保号 R427/R428＝按「先落库保号、后到让号」改取 **R429**（探针文件名保初取号＝BATTLE-NEXT-EV probe_battle_next_ev_r421 先例）。

## 证据 ID 与依赖

- 既有证据 join（查库先行命中即引零重证）：E-0213 增补 R395①⑦⑩（kind 链/⑦ 0x1a0065 幽灵点击带/⑩ 0x10064 无光标形带）、R396 勘误追记一（0xa0010 归属邻接体 0x6f69ffa0）、R398③（FUN_6f3ae4e0 旗组装薄包装全形＋发送体栈记录十槽）、R409 C4（sender_codes_for_kind 成对返回形态）、R422④⑤（FUN_6f34fc10 命令错误提示体/FUN_6f36d1a0）、E-0257（快照体 FUN_6f685560 attack_context_snapshot·站 0x6f3a6481 在档互证）、E-0340:586（分派核 FUN_6f3a62a0 1604B）、E-0210（0xa0013 UnitOrderTargetImage2/0xa0015 UnitOrderTargetImageFogged2/0xa0010 UnitOrderBasic 码名）、e0264 g1（FUN_6f635190 非进行局态门）、e0318（FUN_6f668e40 GetUnitRace）、R415（FUN_6f673620 AutoCastButtonClick 真身主）、slot3-arms 档（FUN_6f392c10 bit2 谓词）、e0333i（查询类归组）。
- 本刀零新 E-ID 零 REA job（桥冷＝零桥 capstone 通道·rea-job.mjs --status 实测驱动未运行）零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。
- 基准哈希 Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（探针 S0 断言＋开工 sha256sum 实测同值）。

## 定谳概要（详情在 docs/evidence/e0213.md 增补 BATTLE-CONT-EV R429 节）

1. **kind0x100 两臂体同构薄包装**＝FUN_6f3ae5d0 [0x6f3ae5d0,0x6f3ae65f) 143B/54 条·ret 0x20·尾 call 0x6f69fda0（0xa0013）／FUN_6f3ae780 [0x6f3ae780,0x6f3ae80f) 143B/54 条·ret 0x20·尾 call 0x6f6a02b0（0xa0015）＝call 前 133 字节全等仅尾 call rel32 互异；8 栈参＋六段位组装 esi→发送体。
2. **分派核 FUN_6f3a62a0 kind0x100 case 臂选门**＝byte 表 @0x6f3a68f4（{0:kind2, 1:kind4/6, 2:kind0x100, 3:其余 251}）×跳表 @0x6f3a68e4；臂选门 @0x6f3a67a6＝[ebp+8]==0 ∨ [ebp+0xc]==0→a0013（站 0x6f3a6810·第 5 参=[ebp+0xc]）/两非零→a0015（站 0x6f3a67de·第 5 参=&[ebp-0x68]=FUN_6f685560 attack_context_snapshot 快照缓冲·E-0257 join）；r==0x57 特判；其余非零→释放 arg2 清零→二次定位 FUN_6f3bee80→FUN_6f34fc10 错误提示（R422④ join）/零→臂选块（恒 a0013）＝臂选门零支可达根因＝首定位失败释放路径；[ebp+8]=arg3?FUN_6f635190(arg2):0；[ebp+0xc]=arg2 光标信息对象（活性门 byte[+0x20]&4）。
3. **外层劈分与第三语境**＝⑦ FUN_6f3a0fd0→a0015 站 {0x6f3a141b, 0x6f3a149e}／⑩ FUN_6f3a4af0→a0013 站 {0x6f3a4ded}（R395 join 站复钉）；FUN_6f3a6af0（宿主 FUN_6f3a09b0 事件跳表尾跳 0x6f3a0a44）kind0x100 恒走 a0013 站 0x6f3a7006（容器内 a0015 站零负结论）。caller 全谱＝两臂体各恰 3 E8 站（E9 全零）。
4. **0xa0010 回落臂三级链全闭**＝sender 0x6f69ffa0→FUN_6f3ae4e0（R398③ join）→FUN_6f375ea0 [0x6f375ea0,0x6f376015) 373B/129 条·ret 0x14＝0xa0010 直发总装体（查询类 FUN_6f276490/6f276040→非零 FUN_6f34fc10 返 0/零→arg3 bit14→FUN_6f2725e0→FUN_6f673620 AutoCastButtonClick→旗 3 位→站 0x6f376002→返 1）→FUN_6f3752c0＝UI 域 realize 总分派体（**0xa0010 臂门＝arg3&0x3ff bit0** @0x6f375320；0x280→FUN_6f376020/0x18→FUN_6f375100/kind 表 @0x6f375400 {2,4,6,0x100}→FUN_6f377a50·0x20→FUN_6f377960）＝6 站六容器 caller 谱。
5. **分派核 caller 全谱 6 站**（R395 4 站 join＋新 2 站 FUN_6f39a0e0/FUN_6f3a5e20 14B 适配薄壳）；负结论＝全族十函数零 imm32 间接引用（纯直调）＋UI 域带 FUN_6f377a50 call 谱零核/零臂/零发送体引用（下游三体＝纯字段 setter this+0x18/0x20/0x28）。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件（盘面 M 全他窗域）零触碰零代修零卷入。落库件＝docs/evidence/e0213.md（增补节尾追加）＋.zcode/plans/battle-parity-ledger.md（R429 节尾追加）＋docs/tracks/tr-battle.md（前沿行 R429 置顶·R428 降前序·1:1 锚替换）＋evidence/parsers/probe_battle_cont_ev_r427.py＋evidence/summaries/battle-cont-ev-r427.txt（两新件）＋本任务记录。工作件留 .local/battle-cont-ev/（recon1 caller 谱脚本/两表 dump/HEAD blob 快照/增量件/blob 件）不入仓。

## 验证结果（只认实际输出）

- 探针 evidence/parsers/probe_battle_cont_ev_r427.py：**145 PASS / 0 FAIL**（S0 sha 门＋S1 两臂体全形/133B 同构＋S2 核 kind 切换/0x100 case 臂选门＋S3 caller 谱/⑦⑩ 站复钉＋S4 0xa0010 三级链＋S5 UI 总分派体/门表＋S6 第三语境负结论＋S7 核 caller 谱/UI 带负结论）。
- `--write` 双跑＋`--check` 复跑同哈希 sha256 `2bc336ab035f9333133411f1b7832ea59e9ffe6e49a34840adadd861b9c2c224`（--check 口径 True）。
- 自检红一轮 14 笔全自身钉值缺陷（操作码变体手编码族＝03f6/83c0fe/33c0/0f45f0/imm32 站址偏移/字节序/je rel8 形）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 纯取证零 crates＝cargo 门不适用＝evidence_index_format 未跑（EVIDENCE.md/TRACKS.md 索引 token 零触碰）；**全量未跑（多窗口令）**。

## 未决项（沿留移交 R430 起）

①FUN_6f3bef10/FUN_6f3beeb0/FUN_6f3bedd0 定位族三形体级（0x100 case 门语境·按需）②FUN_6f3b3a60/3b3ac0/3b3a90 三 setter 与 FUN_6f377a50 下游 UI 面语义（UI 域窗按需）③FUN_6f635190 体级参数面（e0264 g1 语境已档·按需）④FUN_6f376020/FUN_6f375100/FUN_6f377960 三臂体级（UI 域 realize 分派余臂·按需）⑤FUN_6f3a6af0 kind{2,6}/{4} case 块余项（事件域窗按需）⑥R422 沿留①②③⑤原样接转（E-0323 域窗/E-0129·E-0151 域窗/他机件/运行期键名）⑦R426–R428 沿留原样接转（e0333 域）＝R409 沿留⑥就此双面闭。

---

# BATTLE-CONT-EV2 续棒追记（battle 台账 R430·2026-12-16）

## 目标

调度续棒令（前刀 R429 67d8965e 已落库已推）：battle 台账末节沿留现读顺延第一未闭件＝R429 沿留①「FUN_6f3bef10/6f3beeb0/6f3bedd0 定位族三形体级（0x100 case 门语境·按需）」＝纯取证零码。fetch 后 origin/main 3a44610b（menu 轮收口一笔·零交集）；台账真身末节现读 R429＝取号 **R430** 零撞号。

## 证据 ID 与依赖

- join 零重证：R395①⑦（FUN_6f3bee50/6f3beee0/6f3bee80 名与第五形 45B）、e0333i 查询类归组（cls0=FUN_6f2760d0·cls2=FUN_6f276210+FUN_6f276170）、E-0005（FUN_6f023e00=CPreferencesWar3 单例惰初始化）、E-0009+E-0032（FUN_6f023ed0=偏好读取器·域 0..0x4e 79 项·176 调用点）。
- 本刀零新 E-ID 零 REA job（桥冷＝零桥 capstone 通道）零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台；基准哈希 Game.dll e04d1716…0c3a（探针 S0 断言）。

## 定谳概要（详情在 docs/evidence/e0213.md 增补 BATTLE-CONT-EV2 R430 节）

1. FUN_6f3bef10（54B/19 条·ret 0x18）＝arg6≠0→FUN_6f276880（5 参）/==0→FUN_6f276350（4 参·不透传 arg5）；caller 恰 2 站（核 0x6f3a66dc＋⑦ 0x6f3a1386）。
2. FUN_6f3beeb0（42B/15 条·ret 0x18）＝arg6==0→FUN_6f276210（cls2 join 复钉）/≠0→FUN_6f276690（新查询类·零档命中沿留）；caller 恰 1 站＝核专属。
3. FUN_6f3bedd0（88B/27 条·thiscall 形 ecx 未用＝静谓词）＝CPreferencesWar3 单例（E-0005）→偏好读取器 FUN_6f023ed0 键 0x2c→bl=(键0x2c==0)→键 0x2d→门 [键0x2d]≠0∧FUN_6f0576f0(2)≠0→返 (键0x2c≠0)/否则返 (键0x2c==0)；核语境＝结果仅门 esi flags bit4(0x10)；caller 恰 6 站＝六分派容器全带共用旗源。
4. 五薄壳族全谱：FUN_6f3bee50（cls0）/FUN_6f3beee0（kind4/6·共享零支 FUN_6f276350）/FUN_6f3bee80（45B＝R395 join·cls2 第二形）＋caller 谱（BEE50 恰 3/BEEE0 恰 2/BEE80 恰 4）＋六体零 imm32/E9 纯直调负结论；核 kind4/6 case selector＝flags bit2（FUN_6f392c10 位）。

## 验证结果（只认实际输出）

- 探针 evidence/parsers/probe_battle_cont2_ev_r430.py：**65 PASS / 0 FAIL**（S0 sha 门＋S1/S2/S3 三体全形＋S4 族旁三薄壳复钉＋S5 六体 caller 谱/零间接负结论＋S6 核内三站语境）。
- `--write` 双跑＋`--check` 复跑同哈希 sha256 `8ccda038819389aa170d668c46e09f0b330870dd8f9f0997f577df4d1a5dee8a`（--check 口径 True）。
- 自检红两轮 6 笔全自身钉值缺陷（站址 bede0 误写 bee00/je 复测长度/sete al 编码 0f94c0/核 je rel8 形 74 0e/死行清理）逐笔真字节修正。
- 纯取证零 crates＝cargo 门不适用；**全量未跑（多窗口令）**。

## 未决项（沿留移交 R431 起）

①FUN_6f276690 体级（新查询类）与六查询类支目标 {FUN_6f276350/6f2767e0/6f276880/6f276690/6f2765e0/6f276530} 体级（查询类域窗按需）②键 0x2c/0x2d 偏好业务名（E-0009 表域窗）＋FUN_6f0576f0(2) 谓词语义③UI 域 realize 余臂三体（R429④原样）④三 setter 与 FUN_6f377a50 下游（R429②原样）⑤FUN_6f635190 参数面（R429③原样）⑥FUN_6f3a6af0 余 case 块（R429⑤原样）⑦R422 沿留①②③⑤＋R426–R428 沿留接转（域窗件）＝R429 沿留①就此闭。

---

# BATTLE-CONT-EV3 终棒追记（battle 台账 R431·2026-12-16）

## 目标

调度终棒令（第 2 次续棒上限·落库即收班；前刀 R430 74ca4276 已落库已推）：台账末节现读 R430 顺延取 **R431**＝R430 沿留①「FUN_6f276690 体级（新查询类·零档命中）与六查询类支目标 {FUN_6f276350/6f2767e0/6f276880/6f276690/6f2765e0/6f276530} 体级」＝纯取证零码。fetch 后 origin/main 44eb62a8（audio/menu/render 三笔·零交集）。

## 证据 ID 与依赖

- join 零重证：R409 C2（FUN_6f2765e0 聚合体建模本体·初值 0xdd·cmovl 取最小·受理 0 即出·FUN_6f6806d0「不接线」注记）、R395①⑦⑩（⑩ 直调 6f276530 站 0x6f3a4cb1·e0333i cls 归组）、R430 五薄壳全谱。
- 零新 E-ID 零 REA job（桥冷＝零桥 capstone 通道）零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台；基准哈希 Game.dll e04d1716…0c3a（探针 S0 断言）。

## 定谳概要（详情在 docs/evidence/e0213.md 增补 BATTLE-CONT-EV3 R431 节）

1. 聚合取最小体族七体全转录（三维互异＝源槽/闭包/实参数）：FUN_6f276350（[+0x1f4] 直读＋FUN_6f680900 4 参）/FUN_6f2763f0（**第七体新发现**·[+0x1f4]＋FUN_6f6809d0·E8 全零直调负结论）/FUN_6f276530（guard [+0x20c] 形＋FUN_6f680620·⑩ join）/FUN_6f2765e0（guard＋FUN_6f6806d0 6 参＝R409 C2 本体字节坐实＋「不接线」勘正候选→站 0x6f276649 接线实证）/FUN_6f2767e0/FUN_6f276880/FUN_6f276690（guard 三体＝BEEE0/BEF10/BEEB0 非零支唯一 caller；6f276690＝R430「新查询类」正名＝同族聚合体）。
2. 闭包族 caller 谱（零 imm32 纯直调）：FUN_6f680620 17 站/FUN_6f6806d0 6 站/FUN_6f680780 5 站/FUN_6f680900 4 站/FUN_6f6809d0 2 站＝cls 三体（e0333i 已档）与 AGG 族共享同一闭包核。

## 验证结果（只认实际输出）

- 探针 evidence/parsers/probe_battle_cont3_ev_r431.py：**120 PASS / 0 FAIL**；`--write` 双跑＋`--check` 同哈希 sha256 `d20c7eba5f4620d688e90a2621a596a5ac9c7751a6b8bcad51fe390320dbc610`。
- 自检红一轮 12 笔全自身钉值缺陷（SEH imm32 位址 f+6 误 f+5/guard 形触发站 edi+7 中隔 je）逐笔真字节修正。
- 纯取证零 crates＝cargo 门不适用；**全量未跑（多窗口令）**。

## 未决项（沿留移交 R432 起）

①cls 三体 FUN_6f2760d0/6f276170/6f276210 体级（e0333i 已档归组·体级未转录·查询类域窗）②五闭包体级（逐员核·按需）＋FUN_6f2763f0 vt/间接引用通道（本刀零直调负结论）③四直调容器语境（FUN_6f375810/6f3770b0/6f3a1620/6f3a5e40·UI/事件域窗）④UI 域 realize 余臂三体（R429④原样）⑤三 setter 与 FUN_6f377a50 下游（R429②原样）⑥FUN_6f635190 参数面（R429③原样）⑦键 0x2c/0x2d 偏好业务名（E-0009 表域窗）⑧R422/R426–R428 沿留接转＝R430 沿留①就此闭。
