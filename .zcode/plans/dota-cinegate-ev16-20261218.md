# DOTA-CINEGATE-EV16 任务记录（2026-12-18 深夜续棒·battle 台账 R491）

## 目标

调度续棒令：R489 沿留自判挑①子集＝八站新宿主三小体 own-body 逐句（FUN_6f17ffa0 185B＋0x6f181fc0/FUN_6f182030 孪生对 104B×2＝393B/179 条·深夜拆小批；FUN_6f182ef0/FUN_6f1830d0 两大体留另批；③0x6f18478c 宿主、④84 站全景亦留另批）。纯取证零码零 REA job（零桥 capstone＋PE 直读）。

## 开工对账

- fetch 后 HEAD=46dd9c95＝台账真身末节现读 R489＝初取 R490；**构造期班中 FRAME-SCROLL2-EV 他窗先落库 R490**（4d1cfbd3·零交集·仅台账/tr-battle/e0333 域件）＝**改号 R491（先落库保号、后到让号）**＝现读台账末节 R490＝取 R491 零撞号；blob 全部自现 HEAD（4d1cfbd3）真身重构造。
- 面路由遵守：e0333/minimap（FRAME-SCROLL2-EV 在办＝R490 已落库）与 render 各面零触碰。
- 盘面陈旧基 M/未跟踪件全部零触碰；增量自 HEAD blob 构造（BLOBFILE·显式 --base 4d1cfbd3）。

## 证据 ID 与资源/REA 依赖

- 主体：docs/evidence/e0328.md（本刀增补十六节；R486 增补十二 extent/站归属/caller、R487 增补十三孪生分野同型对合既档引用）。
- join（引用不重证）：docs/evidence/e0210.md（FUN_6f04d4f0＝read dword·wire 载荷编解码层）、docs/evidence/e0212.md（FUN_6f04d460＝w3i 解析核）、docs/evidence/e0213.md（FUN_6f04d310＝S7 流值对象界检）。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（探针 S0 门核符）。
- REA 桥：零 job（桥冷走零桥 capstone 通道）。

## 实现范围（定谳面）

1. **FUN_6f17ffa0 own-body＝wire 流批量 dword 数组读入容器**（185B/81 裸 ret）＝fastcall（ecx=流值对象 {+0x10 界,+0x14 游标}/edx=容器 {capacity/usage/array}）：哨兵门（[esi+4] 零→cmove 0xffff0）→FUN_6f04d4f0 前置读 count→流越界先决门→count>哨兵→游标=界+1 越界标记早退（流内 count 防御）→grow 块（FUN_6f183f40↔FUN_6f182820 族·clamp 2）→usage 绝对写回→逐元素 FUN_6f04d460 填数组；caller E8 恰 1 {0x6f1816ec}（R486 复验）。
2. **0x6f181fc0≡FUN_6f182030＝append-many 模板双实例**（104B/49 ret 8×2）＝尾后槽批量追加（返旧 usage＝追加起点索引）；**三通道静态零引用＝死码候选**（CONT 族形态）；**体字节恰 3 处差 {clamp imm8＋grain rel32＋primitive rel32}＝与 R487 极值扫描孪生完全同型**（A 绑 FUN_6f183f40↔FUN_6f182820·clamp 2／B 绑 FUN_6f184010↔FUN_6f182860·clamp 0x40）。
3. **宿主 FUN_6f1816d0 extent 补钉**（38B/17 裸 ret）＝**非标序言形（push esi/push edi·无 55 8b ec）＝R486「FUN_6f1816a0 邻域」表述精化（55 8b ec 回扫假宿主坑实证）**＝流批量数组装载包装体（capacity/usage/批量三连）。
4. **流读取原语三胞胎 FUN_6f04d460/490/4f0 extent 补钉**（48B/20 ret 4×3）＝指令级同构三实例（站址位移伪差归一：call 同落 FUN_6f04d310·je 站内绝对目标各异＝伪差第二形态）；FUN_6f04d310 extent 补钉 106B/54 ret 8。

## 未决项（沿留移交·R492 起）

①八站新宿主余量 ×2 own-body 逐句（FUN_6f182ef0 465B/FUN_6f1830d0 440B 大体对另批）②FUN_6f184010/FUN_6f1840e0 扩容原语对 own-body 逐句 ③0x6f18478c 第三包装域站宿主体 ④FUN_6f029dd0/FUN_6f02a6e0 余站宿主域（28/56 站全景）⑤包装体族＋append-many 双实例死码候选运行期间接调用面＝unknown 维持 ⑥e0270 事实⑤勘正候选＝归 e0270 域窗 ⑦R478 沿留②③④原样。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_e0328_cinegate_ev16.py --write`：首跑 **98 PASS / 4 FAIL**（手抄条数 11→机器读数 17〔dump head 截断〕＋裸 ret 尾空格两处＋三胞胎字节对拍误判）→修正后次跑 **101 PASS / 1 FAIL**（je 站内绝对目标＝站址位移伪差第二形态）→归一对拍后 `--write` 双跑＋`--check` 均 **102 PASS / 0 FAIL**。
- 摘要 evidence/summaries/e0328-cinegate-ev16.txt＝1997B 纯 LF，sha256 `e8932c3153dee9d80315f37c444cfa8159cb73635b2e94395b70462eb71d827c`。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 账目

- docs/evidence/e0328.md 增补十六节（盘面 w/lf 直追加·174876→181352B·改号重建核符）
- .zcode/plans/battle-parity-ledger.md R491 节（BLOBFILE 自 HEAD blob 4d1cfbd3 真身纯 LF 构造·显式 --base·提交前重 fetch）
- docs/tracks/tr-battle.md 前沿行 R491 置顶·R490（FRAME-SCROLL2）降前序（BLOBFILE·动态锚 1:1 前插）
- evidence/parsers/probe_e0328_cinegate_ev16.py＋evidence/summaries/e0328-cinegate-ev16.txt 两新件
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；e0333/minimap/render/storm 面零触碰；他窗在途件零触碰零代修零卷入
- 工作件留 .local/dota-cinegate-ev14/（recon 侦察件·增量构造件）不入仓

## 收班

R489 沿留①（子集三小体）就此闭合。落库即收班不自任接续（深夜拆小批照旧；额度紧）。
