# MENU-RUNAWAY2-EV 任务记录（2026-12-19·menu 台账 R487·纯取证零码·死窗接替）

## 目标

R486 沿留移交①③主面＋②余力闭合（来源 docs/evidence/e0246.md 批 v 节沿留移交行＝64cbbdda7 落库）：①分发体 id 表语义余面＝id 1..0x20 余臂宿主 own-body 族全转录；③FUN_6f33b050 own-body 逐句（extent 已钉 0xCA/71 条）；②0x10064/0x10065 特支与 >0x10065 域臂四体 own-body（0x6f351d50/0x6f3520f0/0x6f3512d0/0x6f352790）＝余力。⑤⑥⑦不自取承令。

## 对账与身份

- 本窗＝ZCode 派工体系窗（GLM-5.3-Flash），调度基点 HEAD=64cbbdda7（fetch 后现读为准）。
- 死窗接替：前身 sess_7d462bd9·MENU-RUNAWAY-EV 落库 R486 后收续棒令停滞逾 75 分判死；ListSessions 现读 status=idle（非 running），其续棒面即本窗任务面、无在途稿；其留盘 ?? 三件（render-sdbhost7 族）与 menu 线无关，已由 RENDER-SDBHOST8-EV（ef36d58d7）消化窗收走。
- 班中基点前移两笔：ef36d58d7（RENDER-SDBHOST8-EV render R208）、5cd23a09（BATTLE-CARRY11-EV battle R546）——七件均与本窗三共享档＋两新件零交集逐笔核证；e0246.md 未被 battle 窗触碰（其批谱记在 e0278.md）。提交基＝5cd23a09。
- 台账末节现读 R486，零撞号取 R487；批字母顺延 v→w。

## 证据 ID 与资源/REA 依赖

- 主档：docs/evidence/e0246.md（批 w 节增补＝本窗落库；前棒批 v＝R486 沿留来源）。
- 既档 join 引用（零新 REA job·全部查库命中）：E-0231（速度增减观察者 353560/3535c0）、E-0340⑦（island3 释放+分配配对）、E-0333g（callers=6 表·0x6f354240 三站）、E-0335（键分发族/聊天 handler/热键主臂逐句）、E-0213（暂停-恢复编排中枢 351d50 体级＋旗标读取体 30e3c0/异或翻转体 30eb20）、E-0210d18（sendband 四站域）、E-0260 dump（0x6f3519c0.c switch case 全集 identity join）、E-0279（键域臂 3515c0）、E-0129/E-0151/E-0283/R200/e0333⑦/e0256（FUN_6f351690 真体 E8 join 族）。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a 动前实跑一致。
- 前棒探针基建复用：evidence/parsers/probe_e246v_runaway_ev.py（读档/SEQ/ census 助手形）。

## 实现范围（取证定谳摘要）

1. 跳表 33 臂全解＝id→臂宿主主表 33 靶全唯一（33 臂逐臂 89 55 08 5D E9 rel32 机读·e0260 dump 33 case 全对拍恒等）。
2. **id30(0x1e)→0x6f351980 判读触发勘正候选一笔**：R485/R486『FUN_6f351690 extent 0x32A/243·垫 6cc』＝合并读数（0x2E4 真体 215 条＋12cc 垫＋0x3A id0x1e 处理桩 16 条独立体）；独立体判据双闭合（主块零 jcc 进桩区＋E9→桩恰 1 站＝id30 臂·E8 恰 0）；批 t⑤ [ecx+0x180]/[ecx+0x400] 三站归属精化至桩（CGameUI 域与 ECX=this 不变）。
3. 30 臂宿主 own-body 族全转录（911 条 SEQ 全元组·extent/ret 站表/E8 census/尾垫/体 sha256 整流锚/进入通道 census）：28/30 体 E8 直调恰 0＝纯跳表派发面；join＝e0335 聊天 handler（id1）、e0333g 0x6f354240 三站（id3/4/5/12）、e0231 速度支双体（id10/11）、e0340 定时器句柄配对分形（id16 全配对/id18 释放半边）。
4. FUN_6f33b050 own-body 逐句（71 条 SEQ＋E8 恰 4 站全表·含 R486 销旧序列站 0x6f33b07f→0x6f32de80 join 复钉）。
5. 特支/域臂四体 own-body（741 条）：0x6f351d50 编排中枢（e0213 六 callees join＋门读站）、0x6f3520f0 热键主臂（e0335 逐句既档·SEQ 462 条首钉）、0x6f3512d0（e0231＋e0210d18 四站 join）、0x6f352790。
6. 勘正候选四笔（历史节原文不回改·机器读数为准）：①FUN_6f351690 合并读数；②批 t⑤ 三站宿主精化；③e0333g 两站宿主归属（0x6f35335c∈id5/0x6f353543∈id4）；④e0210d18 体起 0x6f351290→站∈FUN_6f3512d0 体。附带：e0340 配对体机器分形注记。

## 未决项（沿留移交 R488 起）

①30+4 体 census 新见 callee own-body 族（查库后按需·只在被消费时再取证）；②e0335 沿留：热键字符→触发码换算体未闭；③id10/11 直调方语义名（站 0x6f3500c9/0x6f34e5a9 宿主按需）；④id30 桩业务语义名（批 t⑤ 消费面域窗）；⑤R480①②/R477①②/R478①③④⑦/R485⑥⑦/R486⑤⑥⑦ 承原样。

## 验证结果（实际输出）

- probe_e246w_armhosts_ev.py **282/282 PASS**：--write 双跑同字节（19914B）＋--check 复跑 SAME；摘要 evidence/summaries/e246w-armhosts.txt 纯 LF，file sha256 d9c58949a584c5408c7f1c577db175f8fe8f690414cecbb17364a52cc4eb7594，summary digest ea758430f2187905f57b1801601ed14075da32564743609ae7d2760d984602a2 恒等。
- SEQ 五段 215+16+911+741+71=1954 条全元组对拍＋体 sha256 整流锚＋跳表 33 项全值＋33 臂 E9 靶主表＋进入通道 census 全表＋join 恰站断言；builder 生成器 gen_probe_w.py 机械产出零手抄；生成器侧 join 自检红三型全自身面修正（站→靶读反/e8_targets hex 串比较/垫字面量转义四态）——机器读数为准。
- cargo 门不适用（EVIDENCE.md/TRACKS.md 索引 token 零触碰）；全量未跑（多窗口令）。
- 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates 触碰。

## 账目

docs/evidence/e0246.md（批 w 节·BLOBFILE 自 5cd23a09 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/menu-parity-ledger.md（R487 节·同款）＋docs/tracks/tr-glue.md（前沿 R487 置顶·R486 降次位·动态锚 1:1 前插＋可写刀挂面「CGameUI vt[3] 键事件分发 33 臂宿主全谱模型层」）＋evidence/parsers/probe_e246w_armhosts_ev.py＋evidence/summaries/e246w-armhosts.txt 两新件＋本记录新件＝crates/ 零触碰＝他窗在途件零触碰零卷入＝工作件（preview_extents.py/gen_probe_w.py/gen_part2.py/patch_*.py/build_blobs.py/blob_*.bin）留 .local/menu-runaway2-ev/ 不入仓。

---

## 续棒：R488（2026-12-19·R487 沿留②主面＋③④余力闭合窗）

- **目标**：R487 沿留②＝e0335 沿留「热键字符→触发码换算体链」全链走查（0x6f3520f0 语义已逐句既档→换算链上游/下游全链 own-body）；③id10/11 直调方宿主；④id30 桩域机语义。①⑤不自取承令。
- **对账**：同会话续棒；班中基点前移三笔（7362903a8 render R209／f4c790f82 battle R548／75604c3f render R210·均零交集逐笔核证）；台账末节现读 R487 零撞号取 R488；批字母顺延 w→x。
- **证据 ID 与依赖**：e0246 批 x 节（本笔落库）；join＝e0335（主臂逐句具名站）/e0167（0x6f3b1ea0 MainPanel 状态 setter＋子面板五槽）/e0192（0x6f3b1b10 子 tab setter＋表臂 callers）/e0209 C4（0x6f3a0af0 路由器）/e0223/e0255/e0340/e0210d18（ch 族）/e0333e（0x6f355ef0 整函数钉 61 条）/e0333g/e0213。Game.dll sha256 e04d1716…0c3a 动前实跑一致。
- **实现范围（定谳摘要）**：①绑定梯 10 槽 cmp 站机读图＋模式槽 5 读＋[+0x138] 门 9 站；绑定槽写站三通道恰 0（块拷/初始化域沿留）；0x1a00xx push 立即数 44 站＝触发码常量域无算术换算体（strict C7 恰 0）——『热键字符→触发码换算』定谳＝绑定槽值→梯位映射→面板/状态触发；②换算链 own-body 22 体全转录 779 条（命中步 0x6f34f280→尾跳 0x6f391f00→预处理族 0x6f3b0600/3b1b10/3b1620(E9 转发 thunk 机读形)/3b1ea0；孪生三对归一化断言；caller 全表机读钉含 CGameUI ctor 站 0x6f34b766）；③直调方对 0x6f350070/0x6f34e550＝速度事件构造＋直调包装定谳（事件码 0xa0084/0xa0085 机读新钉）；④0x6f355ef0 61 条 e0333e 既档 join 引用即闭＋[0x180]∈{1,3} 门＋桩 {3,4}＝值域全谱 {1,2,3,4}。
- **未决项（R489 沿留）**：①22 体 census 新见 callee 族②绑定槽填充体（偏好/设置域窗）③聊天互斥门写方（聊天域窗）④0x62c/0x630 语义名（worldframe 域窗）⑤梯后邻域第二分派体⑥承原样件。
- **验证结果（实际输出）**：probe_e246x_hotkeychain_ev.py 192/192 PASS＝--write 双跑同字节＋--check SAME（摘要 17485B 纯 LF·file sha256 60d64702…b3cb·digest ca98a64c…2525 恒等）；SEQ 23 段 840 条对拍；builder 生成器零手抄；生成器侧 join 自检红多笔全自身面修正（站→靶读反/caller 表机读反转 8 址/类型三处/窗算术两处/掩码助记符前缀/钉长）。cargo 门不适用；全量未跑（多窗口令）；零 REA job 零 War3.exe 零视觉判读。
- **账目**：e0246.md 批 x 节＋台账 R488 节＋tr-glue 前沿 R488 置顶（BLOBFILE 自 75604c3f HEAD blob·显式 --base）＋探针＋摘要＋本记录续笔；工作件留 .local/menu-runaway2-ev/ 不入仓。

---

## 续棒末棒：R489（2026-12-19·R488 沿留⑤主面闭合窗）

- **目标**：R488 沿留⑤＝梯后邻域第二分派体 own-body（站 0x6f3527d3/0x6f3527da 宿主）。本会话续棒 2/2 满＝末棒。
- **对账与查库反转**：班中基点前移一笔 a6d8bb207（render R211·零交集）；**查库反转＝宿主 FUN_6f352790＝批 w S3 C_40060066 域臂宿主既档（0x40060066）＝R488 沿留⑤登记漏查批 w 既档＝勘正笔（R546 漏查族同形）**；真增量面改道：复钉零漂移＋进入通道面＋换算语义释出＋拆体精化＋数据面。台账现读 R488→取 R489，批字母 x→y。
- **证据 ID 与依赖**：e0246 批 y 节；join＝批 w S3（C_40060066 SEQ 既档）/R488（B_arm204 SEQ＋caller 全表）/R487（域臂站）/e0313（模式族五容器）/e0260 dump（case 0x40060066 identity）/e0335（主臂逐句 prose）。Game.dll sha256 动前一致。
- **定谳摘要**：①0x6f352790 复钉零漂移＋进入通道（E8 0/E9 1@0x6f351be7/dword 0＝非虚槽纯域臂面）；②0x6f357f10 换算语义释出＝键值 0x204..0x207＋EDX 布尔→0x80306/0x8030c/0x80308/0x8030a 四 case 触发码（0x6f357f54 表体界外紧邻）＝e0335 沿留②真内核闭合＋EDX 两变体站对（主臂 mov edx,1/本體 xor edx,edx）；③e0335 拆体精化（主臂条件转发四门后处理 vs 本體尾跳转发·『无 handler 路 0x204 段』归属 FUN_6f352790）；④主臂邻域数据面（二级跳表×5＋字节映射 18B＋三级跳表×4）。
- **未决项（R490 沿留）**：①跳表靶体 own-body 族九件②0x8030x 域下游③0x62c/0x630 语义名④聊天互斥门写方⑤绑定槽填充体⑥承原样件。
- **验证结果**：probe_e246y_frontline2_ev.py 26/26 PASS 三跑同哈希（摘要 5336B 纯 LF·file sha256 a827f002…7a8d·digest 745eacd7…032a）；既档零漂移双 join＝gen 机器解析批 w/R488 探针文件 SEQ 列表文本对拍；生成器侧自检红多笔全自身面修正。cargo 门不适用；全量未跑（多窗口令）；零 REA job 零 War3.exe 零视觉判读。
- **账目**：e0246.md 批 y 节＋台账 R489 节＋tr-glue 前沿 R489 置顶（BLOBFILE 自 a6d8bb207 HEAD blob·显式 --base）＋探针＋摘要＋本记录续笔；工作件留 .local/menu-runaway2-ev/ 不入仓。
