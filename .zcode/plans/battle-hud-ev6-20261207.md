# battle-hud-ev6-20261207（对局 HUD 线 HUD-EV6＝E-0333 沿留清账纯取证窗）

## 目标

E-0333 在册沿留取证定谳，交付落码契约给后续纯消费写码窗。三组：

- ①「增补（HUD-EV5，R149）」沿留静态面（EV5 未决清单，e0333.md L626）：
  - 未决① 布局帧树派发者与 u,v 归一化站（负结论一通道在档＝`call [reg+0x38]` 全镜像恰 4 站均不在 UI 帧域；本窗补第二通道定谳）；
  - 未决② Draw 执行台与三管线（地形图/单位点/视野遮罩绘制管线语义——FUN_6f3a3120 837 条；本窗字节钉转录升级，线索级→转录级）；
  - 未决③ 变换 ctx 构建四体 FUN_6f0d0a80/FUN_6f1ab770/FUN_6f1ad1e0/FUN_6f1ad3f0（本窗定谳或转录；前两体查库在档→引用零重取，后两体全库零命中→本窗转录）；
  - 未决⑤ 成本槽 [+0x58c/90/98] 运行期填充时机（六处通用 ctor 域外的运行期填充站）；
  - 未决⑥ 'PnUA'（0x41556e50）记录构造数据面（记录侧标签零写站——构造域定谳；e0328 互证＝'AUnP' 升级能力 tag、UnitSetUpgradeProgress 0x6f1fb2d0→FUN_6f471b90 查询同 tag）；
  - 未决④ [bar+0x144] 运行期布防触发面＝运行期项，维持他机配方不取；未决⑧ EV2 运行期取值＝同前维持。
- ② E-0209 沿留③④（归属窗面）复核定谳：③＝FUN_6f1c3330(+0x260 种族域) 对象身份与 FUN_6f1c58b0 上下文；④＝E-0157 §⑧ 勘误候选完整化（FUN_6f323b70/6f326230 体）。
- ③「消费注记七（HUD-W6，R156，提交 2cc46520）」新登记沿留逐条复核定谳（e0333.md L639）：成本格高/测宽/字号运行期真值；FPS/mem 运行期源四体（tick/帧计数/浮点时刻/块遍历）；帧树走查序（槽 9 walk）；mem 时刻槽 BSS 初值；R142 四域收口（字形/纹理/鼠标/宿主矩形屏上锚）；EV5 未决①–⑧维持（＝本窗主任务）。

## 证据 ID（查库命中即引）

- E-0333 全档（正文＋HUD-EV2/EV3/EV4/EV5 增补＋消费注记一–七）＋摘要 e0333f-hud-ev5-{static,emu}.txt（static sha16 aaecf7d7…、emu f27590c2…）＋e0333a/d/e 各摘要。
- E-0303（FUN_6f0d0a80 展开 12→16 在档：12 浮点三组原序、每三后补 0、末位 1.0f 列主序）；E-0300 增补八（FUN_6f1ab770 乘法方向在档；普查＝FUN_6f0d2370 体内站 0x6f0d2392 调 6f1ab770）。
- E-0271（FUN_6f154da0 体级在档：GetTickCount→f64 表 {0.0,2^32}@0x6f9517c0→×0.001f→f32 秒）。
- E-0216 事实①（槽9 渲染主槽 FUN_6f099210 完整体＋子链遍历形＝帧树走查序在档）；E-0223（九宫/槽9 遍历消费）。
- E-0328（'AUnP' 0x41556e50＝升级能力 tag、FUN_6f471b90 查询、vt+0x2fc）；E-0239/E-0231（FUN_6f0308c0＝AGILE tag 注册站、FUN_6f0341e0 建节点、节点布局 {+4 hash,+0x18 tag,+0x70 域对象引用,+0x78 父 tag}）；E-0279（'lga+' 句柄域 FUN_6f037350）。
- E-0209 L360-361/L371/L433/L442-443（选择者三站、0x6f3392c0 SetActiveSkin、沿留③④原文）；E-0183 L40（同选择者一站）；E-0147（0x6fbe5d88 全库恰 2 引用＝0x6f323b70 门＋0x6f3392ce 唯一写；FUN_6f3392c0 先验后存安装器）；E-0134 L42（FUN_6f332f60≡FUN_6f332a80 克隆、链 FUN_6f324ad0→FUN_6f323b70→FUN_6f326230→查询）；E-0124（版本化名解析族）；E-0157 §⑧（勘误候选原文）。
- E-0335 L158（他窗在途件，只读引用不卷入：FUN_6f3b5010＝CCommandButton slot23 tooltip 装载体）。
- E-0255（FPS/mem 站概述级）；E-0094/E-0102（观察者注册查询核 FUN_6f0566d0＝壳、FUN_6f04d1f0 前置＋FUN_6f04d1f0→桶走查内层）；E-0164（FUN_6f0ac090/0d0/110/160/6f0566d0 五体定案指针）。

## 资源/REA 依赖

- testdata/WarcraftIIIFrozenThrone/Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工已核）＋War3.exe `487622df…`（已核）；War3Patch.mpq 语料（probe_e0130_mpq_effective.Arch 复用）。
- REA 共享桥：本窗判活后按需；零桥 capstone/uc_emu32 通道为主（先例配方＝probe_e0333f_hud_ev5_static.py＋B.Bin 基建）。

## 通道

- 零桥 capstone 静态（B.Bin：whole/ins_at/lines/callers/dword_refs/func_of/push_imm_sites/disp_write_sites/串/节表）＋uc_emu32 按需。
- 摘要 evidence/summaries/e0333g-hud-ev6-static.txt（一级目录、e0333g 前缀避让他窗）；探针 evidence/parsers/probe_e0333g_hud_ev6_static.py；双跑同 sha256＋--check 逐字节一致。

## 红线（本窗执行）

- 零 crates/ 触碰；零 War3.exe 启动/attach；零运行期探针；不运行阻塞型可执行程序；不写行为代码。
- 运行期项不取：EV5 未决④布防触发面、EV2 未决⑦运行期取值（配方在档他机）；消费注记七沿留的字号/格高运行期内部值如静态不可辨则如实登记沿留。

## 多窗并发（2026-12-07 本班）

- 本窗文件面＝docs/evidence/e0333.md（HUD-W6 已收班＝面空闲）＋evidence/parsers/probe_e0333g_hud_ev6_*＋evidence/summaries/e0333g-hud-ev6-*＋evidence/raw/jobs 如有＋任务记录本件。
- 他窗在途（零触碰）：JGAP-Q7-W（presentation.rs＋boolexpr 三件＋audit）、BLIGHT-EV2（e0278.md＋blight-ev2-*）、SAVELD-W2（misc_ui_flow 两 flow_save＋e0328_bridge＋battle_cache_hashtable_e0319＋e0319.md）、FXENV-FHDRV-W（world_entry/**＋e0313.md）、TIMER-EV2（e0231.md＋e0231-timerev2-*）；工作树在途件 entry.rs/stream_vm.rs/e0335.md 同属他窗零触碰（e0335 只读引用）。
- 共享三文档提交＝BLOBFILE 自 HEAD 字节构造＋提交后 git diff HEAD~1 HEAD 三文档逐行核他窗段落存在性。

## 台账号位

开工 HEAD=470295b5（UANIM-EV5 R157）；台账末节=R157；本窗备认领 **R158**。班中 R158/R159/R160（BLIGHT-EV2 4d08cb45）/R161（FHDRV-W 0f2ce6e9）/R162（BOOLEXPR-W6 ca621b67）/R163（SAVELD-W2 0ebde286）六窗相继先落保号，本窗多轮让号实取 **R164**（blob 构造前重读 HEAD=0ebde286 末节=163 核定；本窗认领未落任何提交，让号干净；EVIDENCE/TRACKS 两 blob 因班中两次基点前移（31b9fc78→c76bf622→0ebde286）全部重建后提交）。

## 验证计划

- 探针双跑同哈希＋--check；evidence_index_format 套件绿（token 段≤50 字）；纯取证窗不跑全量（多窗口令 2026-12-05）。

## 实现范围

纯取证，零 crates/ 触碰。落点＝docs/evidence/e0333.md 增补（HUD-EV6）节（工作树直列追加 CRLF 保持，78 行）＋探针 evidence/parsers/probe_e0333g_hud_ev6_static.py＋摘要 evidence/summaries/e0333g-hud-ev6-static.txt＋本记录。零 REA job（桥全程未触）、零 War3.exe 启动/attach、零运行期探针。

## 验证结果

- 探针实跑 **351/351 PASS**（首跑 342/9＝七处期望值/站偏移/扫描法当轮修：FUN_6f154d40 26 条、FUN_6f0d2370 sha16 取 e0333a 在档值、FUN_6f0d3370 定谳改双零孤儿、FUN_6f1ad140 站偏移 ×2、负结论①扫描加指令起点校验、槽行含 +0x594＝14 行、FUN_6f58c43a 站偏移——逐 FAIL 如实）；二跑 349/2（FUN_6f0d3370 孤儿定谳＋负结论① 29 站勘误候选登记）→三跑 350/1（负结论① 29 站宿主域核实后落勘误候选）→**351/351 全绿**。
- 摘要 `--write` 双跑同 sha256（stdout 双跑哈希 04083f2a… 同）＋`--check` 逐字节一致；摘要 39,566 B sha256 `04083f2ab88f2d58ec3a835fbd77c2073fe67cbeff6a1d68f403d3dff0e19504`；探针 sha256 `38134b646acdfa273d6e698c9951ae11e8adb7010a64c818282b1619bc74e31e`。
- evidence_index_format：见收班段。
- **全量未跑（多窗口令 2026-12-05）**——纯取证窗零 crates/ 触碰。

## 未决项

①Draw 执行台化（837 条 emu＝专项窗）；②FUN_6f0d3370 静态孤儿运行期进入面；③成本槽块拷贝域与 lea 形非 HUD 域宿主（0x6f686430/6f693130/6f699570/6f103d60/6f105930）接收者类归属；④'AUnP' 记录创建原语逐站（能力域取证窗）；⑤FUN_6f09ba20 基体→子帧槽14 逐槽调用形；⑥宿主矩形屏上锚代码站；⑦FUN_6f3655d0 1403 条深体（唯一调用方已钉）；⑧EV5 未决④布防触发面／⑧运行期取值（他机配方）；⑨K12/K13/K14 归属窗裁决。
