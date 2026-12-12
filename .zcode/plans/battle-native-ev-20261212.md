# BATTLE-NATIVE-EV 对局线纯取证窗任务记录（2026-12-12，对局台账 R247）

## 目标

任务书＝对局线剩余 native 缺口批量取证窗（1291 覆盖目标主线推进）：①出缺口清单（audit 现势＋docs/evidence/ 已消费面对照）②按子系统面选批 20–60 名逐名全链取证 ③两级登记＋探针双跑同哈希 ④缺口清单与选批理由入本记录。零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 开工对账（现读为准）

- 哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；哨兵 clean；开工 HEAD=`f22ffcbd`（WSIM-EV11 R246 已落库）。
- 台账末节实读 R246＝任务书快照（R245）已被并行窗推进，顺延实取 **R247**；tr-battle 前沿行 R246。
- 与并行窗避撞：WSIM-EV11（e0231/e0250/ws18 系）已收班但 WSIM 域 native 仍避选；AUDIO-EV7（e0279/audio 台账/tr-audio，在途件在树）、MENU-EV21（e0287/e0277/tr-prefs）、PAUSE-PLAY-FIX-W（tests game_session_pause_play M 件）全避开；EVIDENCE.md/TRACKS.md 索引 token 未触碰（归收班窗）。

## 缺口清单定谳（任务书①；权威源＝native_coverage_audit_e0211 实跑现势）

- **桥级**：`NATIVE_AUDIT_NAMES=1` 实跑（exe 拷用户 Temp 通道，15/15 EXIT=0）＝全表 1291 名 **ArmedOk=1190／ArmedReject=101／TableUnsupported=0／NotInTable=0／Panic=0**；common.j 声明面 1160 名全有臂。ArmedReject=101 拒因直方图：82=AI 空上下文（[0x6fbf1854]==0，E-0330 在档 N28–N35）＋19=结构化拒全在档有因（fire 窗口缺席 12〔施法 9/物品 1/订单 1/源槽 1〕、宿主无存档盘面 3、PreloadGen 注入钟缺省/VersionSupported 版本注入/IsUnitIdType arity 门/重载核深体未展开各 1）。
- **证据级**：docs/matrix.md §3.3 各族行「族 N｜N｜0」；批量取证档 E-0323（镜头 37+迷雾 24）/E-0324（可破坏物 33+声音音乐 33/37+跨族 4）/E-0327（玩家 22/24+触发器 32+组点矩形区域 25+计时器 8）/E-0328（非 AI 剩余六族 152/153）/E-0330（AI 入口 6+专属 124）已于 R59–R71 收官全部名字级缺口。
- **结论：对局线名字级 native 缺口＝0**（任务书前提的「无臂缺口」形态已不存在）。剩余对局线证据缺口＝**深度级五项**（tr-battle 待取证行现势）：
  1. ①攻击域：非阻塞写站 152 候选全表去噪＋0xa9/0xaa 命名标签（E-0257 增补六沿留②③）；
  2. ②运动线：他机最小 2 项＋静态可选项（E-0250 域＝WSIM 邻接避撞不选）；
  3. ③生产真完成站残余＝Queue 槽 0x2100001 语义（E-0256）；
  4. ④E-0261 N1..N9／E-0332 未决①③④⑥运行期项（他机）／E-0254 投影构造体未决①；
  5. ⑤E-0219 u10（非阻塞）。

## 选批理由（任务书②）

按「避开 WSIM 域 native、批量宁精勿滥、一次铺满一个子系统面」三约束筛剩余五项：**取①攻击域**（待取证行首要项；152 站→85 宿主逐体＝批量规模合规；非 WSIM 域；RE 可静态全闭合）。②④含他机/运行期项不可本机闭合；③⑤单点非批量。登记为 **E-0340 新档**（E-0257 增补六沿留②③续刀先例＝E-0239 之 E-0211、E-0242 之 E-0211；取号前全库 grep E-0340 零命中）。

## 证据 ID 与 REA job 清单

- 新 E-ID：**E-0340**（详情档 docs/evidence/e0340.md；摘要 evidence/summaries/e0340-atk-writers-denoise-static.txt sha256=c0bd6e43f4bc07f0b503b4e10d14acaa6eaa25b13f722fb63810abeb26983926 双跑同哈希；探针 evidence/parsers/probe_e0340.py 65/65 PASS）。
- 在档引用不重证：E-0257 增补六/七（152 站四 pattern、12 站宿主、6f6693e0 读链、哈希核、byte33、6f6bd110）、E-0309 事实二（报错码体 0x6f3dcee0 族）、E-0333、E-0242、E-0330、WSIM 系（6f039900/6f04d4f0 原语）、E-0264d、E-0265、E-0212、E-0336。
- REA job（共享 spool rea-job.mjs 桥热免 open_binary，首 job 带保险头；串行零 isError 零切目标）：
  | job | 内容 | raw |
  |---|---|---|
  | e0340a..d | resolve_containing_procedure ×140（4×35） | out-20261212012242/12325/12326/12327-e0340[a-d]-atk-wstation-resolve-*.json |
  | e0340e..h | procedure_pseudo_code ×85（4×21/22） | out-20261212012405/12409/12411/12416-e0340[e-h]-atk-wstation-bodies-*.json |
  | e0340i | 孤儿站 read_bytes×4＋bounded search_bytes×4 | out-20261212012420-e0340i-atk-wstation-orphan-cbpq.json |
  | e0340j | 孤儿属主 xrefs/resolve/0x6f7c0420 体 | out-20261212012631-e0340j-atk-wstation-orphan-own-w6sr.json |
  | e0340k | 152 站 read_bytes ±20B 窗 | out-20261212012801-e0340k-atk-wstation-windows-d4sd.json |
  | e0340l | 18 单位域宿主 callers+info | out-20261212012929-e0340l-atk-wstation-hosts-r230.json |
  | e0340m | 6 已知宿主体＋2 查询体 caller 体 | out-20261212013214-e0340m-atk-knownhosts-6uvz.json |
  | e0340n | 3 宿主 callers（6f67c110/6f66f310/6f64e810） | out-20261212013344-e0340n-atk-lastcallers-svq1.json |
- 零桥通道（本机 capstone 5.0.7＋PE 字节扫描）：站级 Capstone 解码 152/152、孤儿三岛入站双扫（E8/E9 rel32 全 .text＋绝对 dword 全映像）、island3 回调装载 needle。

## 核心结论（详见 e0340.md）

1. 缺口定谳＝名字级 0（见上）。
2. 152 站分类八类＝A1 在档定谳 2／A2 CUnit 域强候选 13（**FUN_6f67c110 条件 setter `if([+0x24c]!=p1)写`＝与 FUN_6f6693e0 vt+0x114 读链构成位串生产链两侧**；FUN_6f64e810×4/FUN_6f66f310×2/FUN_6f643580×2/FUN_6f682b00×4 单位核 callers＋零块/−1 哨兵邻站）／A3=1（FUN_6f653220 未逐句）／D1p player 峰值 10／D1o 他结构正证据 51／D2 域归属判读 65／FP8 编码巧合 5（`c7 /0` disp8 形字节列巧合，机械剔除）／孤儿 5（chunk1/2 死码岛双扫 0/0＋island3 活岛 menu 域）。
3. **勘正（对 E-0257 增补六 fact E）＝「CUnit 核区精选 12 站」中 5 站体级翻为 CPlayerWar3+0x248 峰值域**：单调 max 形（FUN_6f662900 计数＋FUN_6f039860 stat 读＋FUN_6f039900 stat 写＋旧<新写 [P+0x248]，P=FUN_6f1c3330 返值）在 FUN_6f677ef0（增臂）/FUN_6f67b5b0/FUN_6f652c80（减臂）/FUN_6f656da0（死亡处理器减臂，[+0x64]&0x800 门）/FUN_6f65a140（落地增臂）五宿主坐实——宿主级归函不证明写槽对象语义。CUnit 侧留 7 站；位串域真站收窄至 16 站。
4. 0xa9/0xaa 命名面＝E-0309 报错码体 0x6f3dcee0 族（0xdd/0x52/0x8d/0xa2/0xaa/0x72/0x13/0xd9/0x8c）join＝同族引擎命令错误码空间；caller FUN_6f4a15f0 返 0xcf 同 namespace 佐证；fact D 判读候选升格登记（0xa9=前置拒 p1 空/[p1+0x20]&1/非 'item'；0xaa=物品栏拒）；文案映射 UNPROVEN 沿留。

## 未决项（沿留移交 R247 起）

1. A3 FUN_6f653220 基 ebx 对象逐句定谳；
2. D2 层 65 站逐句深读精化（域归属判读→正证据升级）；
3. A2 四宿主（FUN_6f64e810/FUN_6f66f310/FUN_6f643580/FUN_6f682b00）写站语义名（零 init/复位语境推定）；
4. 0xa9/0xaa 文案映射（错误文案消费表）；0x80268 事件键、CPlayerWar3+0x248 峰值字段业务名（各归其域窗）；
5. island3 所在 menu 域对象模型（FUN_6f3532c0 回调链）归菜单线；
6. 待取证②运动线他机 2 项＋静态可选项、③Queue 槽 0x2100001、④E-0261 N1..N9／E-0332 运行期项〔他机〕／E-0254 投影①、⑤E-0219 u10（本窗未动原样）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 探针 `probe_e0340.py`：自检 **65/65 PASS**（班中自检红 5 笔全自身笔误：FP8 宿主漏出判定映射循环／第 5 孤儿站 0x6f3580a1 漏入 ORPHANS／KNOWN_12 未入宿主映射／已知站反查 list(字符串) 崩／D1o·D2 预期计数与判定表实配 30/41 宿主不符）核自己修正后全绿。
- 摘要 `e0340-atk-writers-denoise-static.txt`（215 行纯 LF）：`--write`/`--check` 双跑同哈希 sha256=c0bd6e43f4bc07f0b503b4e10d14acaa6eaa25b13f722fb63810abeb26983926。
- native_coverage_audit_e0211 实跑 15/15 EXIT=0（exe 拷 /tmp/bne-audit/ 执行，cwd=项目根；读数 .local/bne-audit-run1.log）＝缺口权威现势读数。
- 行尾守恒：battle 台账 LF 原子追加（4119→4134 行，diff **+15/0** 纯追加）；tr-battle.md CRLF 65→66、bare LF=0（diff **+2/−1**＝R247 行插入＋前沿行 1:1 整行替换）；e0340.md/本记录纯 LF 新件。
- 共享档并行纪律：写前锚点断言（ledger 基线 4119 行/LF 纯度、tr-battle CRLF 65/R246 行锚/前沿行锚）全过才写盘；写后 git diff --numstat 复核增量方向（见上）。
- 零 crates/ 触碰（cargo check 不适用）；他窗在途件（render walk·mod／tick_exec state.rs／game_session_pause_play M 件＋audio-ev7 系未跟踪件＋plan-sess_30216a08）零触碰零卷入。

## 账目

docs/evidence/e0340.md（新件）＋.zcode/plans/battle-parity-ledger.md（R247 节 LF 追加）＋docs/tracks/tr-battle.md（R247 已取证行＋前沿行 R246→R247）＋evidence/jobs/ 十四件＋evidence/raw/ 十四件＋evidence/parsers/probe_e0340.py＋evidence/summaries/e0340-atk-writers-denoise-static.txt＋本记录（新件）。EVIDENCE.md/TRACKS.md 不在本窗文件域——**E-0340 拟议索引行**（收班窗补登）：`| E-0340 | 攻击域+0x248/+0x24c 写站 152 站全表噪声甄别 | 证据面 | 待消费 | 2026-12-12 | — | [e0340](e0340.md) |`；TRACKS.md 台账末节索引对局行 R245→R247 亦归收班窗同步。
