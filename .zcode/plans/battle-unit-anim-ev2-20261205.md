# UANIM-EV2 任务记录（2026-12-05：E-0332 未决 1／2／3／5／6／8＋R100／R104 新观察 11–17 定谳——纯取证）

## 目标

纯取证窗（对局线）：承接 E-0332（台账 R98）与其两窗消费（R100／R104）移交的未决，把单位动画链从「台架已挂进对局实体」推进到「行为触发可落码」。零 REA job（零桥 capstone＋uc_emu32）、零 War3.exe 启动／attach、零 `crates/` 行为码。

七问：Q1 kind 8 事件面（行走↔站立切换触发，未决 3，最优先解锁 UANIM-3）；Q2 生命周期调用点（死亡·腐朽·消散四站／出生站立两路／暂停⇒全局冻结）；Q3 未决 1／2（保持回调登记方／精灵旗标 0x4000000／animProps 装载）；Q4 未决 5 未执行向量＋新观察 17 定谳；Q5 未决 6 对局宿主矩阵段（＋GEOA 入口线索回填 e0264）；Q6 未决 8 非单位归属站；Q7 新观察 11–16 定谳。

## 开工核对（2026-12-05）

- `git log -3 --oneline`＝`8d5d77ab`／`47076e40`／`81752543`（UANIM-2 两笔文档＋一笔代码）。工作树他窗在途件（不碰）：`game_hud/**`、`session_hud.rs`、`native_ledger.rs`、`game_hud_session_e0255.rs`、`battle_hud_e0333.rs`（HUD-W）、`docs/EVIDENCE.md`／`docs/TRACKS.md`／`docs/evidence/e0262.md`／`docs/evidence/e0310.md`（多窗共享行）、`evidence/parsers/probe_e0333c_tooltip_static.py`、`fit_e0334.rs`。
- 目标二进制：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工实测一致）；`uc_emu32.py --selftest` 10/10 PASS。
- 对局台账末节＝R104（UANIM-2）；R103 重复节头仍在（两节逐行相同）——收班时照任务书顺手去重。本班预期不占新 E-ID，确成新面才取预占号 E-0336（登记前核 HEAD 末号与未跟踪件）。
- 用户令段重读：AGENTS.md「多窗口开发不要全量跑（2026-12-05）」在册——本窗只跑 `cargo test -p war3 --test evidence_index_format`。
- 权威档已读：`docs/evidence/e0332.md` 全文、两份消费窗任务记录（R100／R104）、台账 R98／R100／R103／R104 节；指定本机记忆 15 篇已读。

## 证据 ID 与依赖

| 证据 | 用途 |
|---|---|
| E-0332 全文（事实①–⑫、契约 1–9、未决 1–8、消费注记两份、新观察 11–17） | 权威面；本班只做未决收窄 |
| 上游只引不重取：E-0265（动画带安装链）、E-0299、E-0302（采样族）、E-0306（事实⑮⑳㉑）、E-0318（Rarity）、E-0264（未决③ GEOA）、E-0276 | 引用不重取 |
| 三摘要 `evidence/summaries/e0332-unitanim-{static,corpus,emu}.txt` 与三探针 | 读数源（可复跑不改） |

## 资源／REA 依赖

零 REA job。资源依赖：`testdata/WarcraftIIIFrozenThrone/Game.dll`（＋Storm.dll 双 DLL 台架）。取证通道＝零桥（`zero_disasm_func.py`／`zero_disasm_cs.py`／全镜像字节扫描）＋`uc_emu32` 真字节执行。

## 取证记录（七问全部落点；事实本体与向量在 `docs/evidence/e0336.md`〔E-0336 新登〕与摘要 `e0332b-unitanim-ev2-emu.txt`）

- **Q1 kind 8 事件面（未决 3，主闭）**：触发泵＝**每帧 Draw 的 kind7＋kind8 成对派发**（绘制入口 FUN_6f182300/FUN_6f1820c0 各两分支、菜单路 FUN_6f0a44a0、胶合 FUN_6f2d8110/6f2d8390、FUN_6f76f9b0 倒序——全镜像 E8 站清单在摘要 A11）；事件对象族＝精灵内联 0x20 步×9（kind8←S+0x1b4 旗 2、kind7←S+0x174 旗 0）；登记 FUN_6f18edb0→ecd0（bit4）／派发 FUN_6f18ea90→e700（旗&2→**槽8 不回写**／槽4 经 setter 回写；一次性 bit4 自清）；三宿主（FUN_6f653220／CUnit vt+0x1ac／vt+0x40）按速度比较习语登记 stand_cb（相等）或 walk_cb（不等）；速度门读出域＝FUN_6f03d9f0 位级 +0x02800000＝原始×32（[+0xc0] 存储域 ÷32）、有效原始阈 2^−5、分量门 0.15f/0.01f 原始域；FUN_6f64c650＝swim(0x3c) 同步；FUN_6f677dd0＝cur 暂写主标签＋旗 0x1000 重发＋复原；vt[0x98]＝订单掩码∩单位字掩码经 vt+0x110 通知（钉值级）。**fact ⑩ 归属修正**：两派发站＝FUN_6f67f1e0/FUN_6f67f270（kind7 查询回调），FUN_6f67f170 是另一域函数。
- **Q2 生命周期（未决「四站条件」闭）**：FUN_6f672d60＝CUnit 槽 +0xc 消息分派体（选择子表 0x67304c×跳转表 0x672fe8）：死亡 0xD0155→(1,0,1) 无守卫；腐朽 0xD0158→[0x5c]&0x200 门＋加 flesh(0x1b)＋(2,0,0)＋置 0x400；flesh 撤 0xD0159→撤 flesh＋(2,0,0)＋清 0x400 置 0x800；消散 0xD015B→(3,0,1)。发送方＝FUN_6f65ab50 死亡转移体（[0x5c]&0xc00 门）＋vt+0x1ac 复位广播扫射（无件条件）。出生站立两路（FUN_6f66b7b0）＝(0,0x200,1) 返回时长 **≠0→+0x90(4,0,1)／==0→+0x8c(4,0x200,1)**（真字节 F1/F2）；S8.30 选择量＝DestructableRestoreLife 的 birth 布尔。FUN_6f77a400 **零引用**＝「暂停⇒全局冻结」通道静态休眠（双通道）。
- **Q3（未决 1/2）**：保持门 setter 通道直调站全集＝胶合域 5 体，单位域零直调（虚调面沿运行期配方）；旗 0x4000000 写方＝FUN_6f2ce650×3/6f2edd80（胶合）＋FUN_6f6a1250（单位域经 CUnit vt+0x80＝FUN_6f67c4d0）；animProps 列名只被访问体引用（+0x100/+0x104 硬编码）——**FUN_6f338420/6f338a20 点名错认更正**（BuffArt/Builds 族聚合装载）。
- **Q4（未决 5＋观察 17）**：真字节全闭——深队列判据＝入队前环尾记录循环性（勘误候选 9 定谳）；**bit12＝换队头内容尾保留／无 bit12＝截深 1（fact ④ 括注读反修正）**；按索引体 edx=idx 排队路；CAnim 旗 0x10 保存/恢复两体（[+0x98]→内体、0x80 门）；观察 17 定谳＝回绕帧采样序列域＝动画对象 [+0x58]（R104 render_sample_input 正确）。
- **Q5（未决 6）**：宿主矩阵段钉值（FUN_6f1ab240→FUN_6f12f0a0〔收 kind7/8 出参〕→FUN_6f12f4c0）；GEOA 三条入口指针回填 e0264.md（施加体仍未定位）。
- **Q6（未决 8）**：CDestructable +0xc／+0x120（直请求 {4,0x1c}）、CItem +0x124/128、FUN_6f6bc120 birth→stand 链式——钉值级。
- **Q7**：观察 11–17 全定谳（11/12/13/14/15/16 见 e0332.md 增补节；17 成立）；未决 4／7 仅运行期——配方在 E-0332，未执行。

## 未决项

1. 'lga+' 记录 +0xc0/+0xc4（速率 ÷32 存储域／速度分量）写方（E-0333 增补已定句柄域）。
2. CUnit vt+0x40/+0x1ac/+0x80 运行期调用节奏（一次性登记的再武装时序）。
3. kind7 出参在带渲染体 FUN_6f12f0a0 内的消费语义与 [unit+0x300/0x2f8/0x2fc] 写方。
4. 未决 4（首帧 delta／显式时间槽写站时序／请求时 RNG 状态）与未决 7（采样容差 2 例）——仅运行期可得，配方在 E-0332，本班未执行。
5. Q6 余站（FUN_6f6a3650／FUN_6f630f20 等归属未取证）与 FUN_6f3a77b0 死代码来源；精灵 vt 槽 28（保持门）单位侧虚调面。

## 验证结果

- 探针 `evidence/parsers/probe_e0332b_unitanim_ev2_emu.py` **41/41 PASS**；`--write` 双跑同 sha256 `be07050752db3a19e090fec538ac828cfb09ae1b5210196696cecee77253f397`、`--check` 逐字节一致（摘要 `evidence/summaries/e0332b-unitanim-ev2-emu.txt`）。
- 零 REA job、零 War3.exe 启动/attach、零 `crates/` 触碰（工作树他窗在途 crates 文件只读未碰）。
- `cargo test -p war3 --test evidence_index_format`：**5 passed / 0 failed（5/5）**——盘面终态（本班 EVIDENCE 三处增量＋他窗在途行共表）实跑；**全量未跑（多窗口令）**。
- **提交与提交后自纠（如实记档）**：代码零、账目首笔 `a7ffa4d2`（9 文件：e0336.md 新建＋e0332.md 增补节＋e0264.md 指针段＋EVIDENCE/TRACKS/台账三 BLOBFILE＋探针＋摘要＋本任务记录）。回读抓到 EVIDENCE 索引头计数未随行数更新（建 blob 时计数 replace 作用在被 join 丢弃的副本上——334 行对 333 头，守卫计数断言必红；盘面 334/334 且守卫 5/5 绿系读盘面所致）→纯文档修正 `031ffd59`（计数头 333→334）。共享文档走「HEAD＋替换串」生成时，替换必须作用在最终 join 的同一份字节上，入库前对 HEAD blob 复核一遍。
- 坑实录：①派发族穷举首轮漏 FUN_6f18ea90/e700 包装（kind7 泵差点误判为死代码）——「穷尽」须覆盖包装链全集后重扫；②`ucomiss;lahf;test ah,0x44;jp` 习语首轮读成有序/非序——emu 输出与模型矛盾时以 emu 为准回读字节（jp＝有序且不等）；③FUN_6f03d9f0 位级偏置首轮算成 ×2^40——位加的指数增量按 0x02800000>>23=5 计算；④uc_emu32 桩 argc 错引起栈失衡（fetch 毒值）——替身须按真实 ret n 对齐；闭包晚绑定（lambda 捕获循环变量）两处；⑤x87 栈平衡：回调内部槽请求的 ST0 返回必须逐个弹。
