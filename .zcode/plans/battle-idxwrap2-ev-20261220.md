# 任务记录：BATTLE-IDXWRAP-EV2（battle 台账 R612·纯取证零码·续棒）

- **日期**：2026-12-20　**窗口**：ZCode 派工体系取证窗续棒（GLM-5.3-Flash）　**线**：battle（E-0335 域·IDXWRAP 同窗续做）
- **调度基点**：续棒令签发 HEAD==c12a7ecb4（本窗 R610 落库提交）；开工现读班中基点前移两笔 6ce7a20eb（RENDER-BAND4·render R268）→da74b93ef（AUDIO-2D30·audio 轮 111）＝均与本面零共享档行为交集

## 目标

R610 节沿留④兑现＝0x6f26df90 TIME_OF_DAY 大核 own-body 逐句（374B/129 条）；余力接沿留③＝0x6f26dea0 间接通道域窗（52B/22 条）。纯取证零码，零 REA job，零桥 capstone＋PE 直读，避开姊妹写码窗 BATTLE-HOTKEYLD-W（可写刀⑪消费面）。

## 证据 ID 与资源/REA 依赖

- 查库先行：0x6f26df90/0x6f26dea0 全库仅 R610 自钉引用级（族带 census）＝own-body 逐句空洞成立；join 基准＝R610 族带既钉（df20 SEQ/df60 extent-count-kind/df90 E8 恰 10）＋e0340 df60 三重＋e0313:211 键 2＋e0254:76 FloatListener＋e0213:71 0x80262＋e0287:804 FUN_6f1c7fe0。
- 新登记面：0x6f02a4b0（构造原语）/0x6f03af40（键 2 格读原语）/0x6f1f8870（38B 解除包装）全库零 own-body。
- REA job：零。Game.dll sha256 e04d1716…0c3a 动前实跑一致。

## 实现范围（全部落档不落码）

1. **df90 TIME_OF_DAY 大核 own-body 全 SEQ**：[0x6f26df90,0x6f26e106) 374B/129 条 ret+cc(10) pre_cc2 sha e908b87e…d4f＝thiscall 零栈参＋SEH 帧＋栈 cookie [0x6fb6a774]（E-0169 join）。双段订阅装配结构：段 A（+0x70 域）门→0x6f02a4b0 双构造（'DayLength'/'DayHours'/'Misc' 字面量 ASCII 机读定性）→读链 [edi+0x5c]→0x6f03adf0（df60 同槽 e0340 join）→软乘 0x6f0527e0→格选择器 0x6f2676d0(2)→软除 0x6f052af0（0.0f＝R609 裁定 join）→键 2 格读 0x6f03af40→引用计数对＋vt[0] 析构→挂新；段 B（+0x74 域）门→构造→格选择器(2)→0x6f03aeb0 FloatListener 订阅（e0254:76 join）装配 push 0x80262（站 0x6f26e0a1＝e0213:71 同事件码 join）＋push edi＋flag 1→释放旧→挂新。体内 E8 恰 10（R610 既钉逐位 join）＋E9 零＋间接 call 恰 4 站全 vt[0] 析构形。**语义定谳＝TIME_OF_DAY(键 2) 双订阅装配核**。尾后 cc10→次体 0x6f26e110。
2. **dea0 间接通道域窗（沿留③兑现）**：[0x6f26dea0,0x6f26ded4) 52B/22 条 ret4+cc(12) sha c1f02d06…830＝间接 call 恰 2 形（vt[2] unsubscribe 站 0x6f26deaf＋vt[0] 析构站 0x6f26dec0）＋or [esi+0x6c] 置旗＝df20 and 清位对偶＝**订阅域 [+0x6c 旗＋0x70/+0x74 槽] 四体互锁闭环（df90/dea0/df20/df60）**。
3. **caller 谱＋宿主归容**：df90 E8 恰 2 {0x6f1c836a∈FUN_6f1c7fe0 域（1044B 机读 extent·站 idx246·站窗＝[容器+0x6c] 零旗门→df90＝df20 同式样）/df20 站}；dea0 E8 恰 4 {0x6f1f8888∈0x6f1f8870 38B 新登记（game 解析＋flag1 解除包装）/df60 站/0x6f35cf02∈0x6f35ce90（0x800 旗或＋game 门）/0x6f540584∈0x6f540530}。三上游全钉＝TIME_OF_DAY 订阅域调用面闭环。

## 验证结果

- 探针 evidence/parsers/probe_battle_idxwrap2_ev.py **61/61 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑 exit 0 同哈希 sha256 7f07674082af117389a0fc32d8f81b98c0c21ece7bee1dc326236a687d455006；摘要 evidence/summaries/e0335-idxwrap2-ev.txt 5152B 纯 LF；探针 sha256 71dec09442b5d0cca88ea5739b39e0337c5b8f8bbc3a3ff1902dfffea2498df4 27537B。
- 生成期检查侧红 11 笔全 builder 侧（seq 解包顺序互换×2／find_ins text-hex 颠倒／st_ctx site_text 取位／indirects 解包错位／gate 子串空格×2／**df90 尾后 cc 手数错 20 实 10＝walk note ret+cc(10) 机器权威定谳**／沿留次体地址 e11a 残留改 e110）＝机器读数零改动。
- docs/EVIDENCE.md 触及＝加跑 evidence_index_format（blob 回灌工作树后）。
- **全量未跑〔多窗口令〕**。

## 落库账目

- docs/evidence/e0335.md 增补 IDXWRAP-EV2 节（BLOBFILE 尾追加·显式 --base·前缀恒等）
- .zcode/plans/battle-parity-ledger.md R612 节（同款）
- docs/tracks/tr-battle.md 前沿 R612 置顶（锚第一条前沿行 R610 行 1:1 前插·零可写刀挂载）
- docs/EVIDENCE.md E-0335 行尾 token「；IDXWRAP2（R612）」＝格 136→151≤160·余量 9·CR 守恒 397·恰一行差恰一格差
- evidence/parsers/probe_battle_idxwrap2_ev.py＋evidence/summaries/e0335-idxwrap2-ev.txt 两新件（PATH=blobfile 等号形）
- 任务记录本档（工作树形）；工作件留 .local/battle-idxwrap-ev-r610/ 不入仓

## 未决项（沿留移交 R613 起·按需域窗）

①0x6f02a4b0/0x6f03af40 两 callee own-body＝新登记面 ②0x6f1f8870 38B 解除包装域＝登记不展开 ③0x6f1c7fe0 体（1044B）＝既档域窗体级另刀 ④FUN_6f1c7fe0 起 0x6f1c7fe0/0x6f1c7fe3 3B 起点差＝记法差登记 ⑤紧邻次体 0x6f26e110 own-body＝带形登记不展开 ⑥R610 沿留①②⑤⑥承原样。**R610 节沿留③④就此闭合（df90 129 条逐句＋dea0 间接通道双形＋caller 谱＋宿主归容落档不落码）**。本刀落库即收班不自任接续〔落库即补位制〕。
