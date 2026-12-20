# BATTLE-AFB0-EV 任务记录（battle 台账 R609 对账销案笔·2026-12-20）

## 目标
R608 节沿留移交②兑现＝0x6f03afb0 own-body 体级逐句（定性张力复核）。开工查库判定＝own-body 既档全转录在档（R588 CAMDEEP-EV·e0340.md 增补 127B/44 条 sha＋11 站全谱），按 FRONTDEEP 销案笔先例（47d78ea22）转对账销案笔：零重证零新 REA job，只落机械对拍 join 与张力裁定。

## 证据 ID 与资源/REA 依赖
- 主锚：E-0335（docs/evidence/e0335.md TAILJUMP-EV 节 R608 沿留移交②＋OVR340-EV 节）；R601 OVERRIDECENSUS（9ae284a73）。
- own-body 既档：e0340.md 增补（R588 BATTLE-CAMDEEP-EV）＝[0x6f03afb0,0x6f03b02f) 127B/44 条 sha 3a81e6fde31f4cf0…·尾 ret 4+cc(1)＝float 属性写核；join 凭据＝evidence/parsers/probe_e0340_camdeep_ev.py PIN（bodies.afb0＋anchors.afb0 12 站）。
- 张力两档：e0213:71（「FUN_6f03afb0(&DAT_6fbb81d4) 定时器族移除」·FUN_6f26b550 case 0x80262 臂）vs e0247:190（「SetLife(0.0)」·0x6f65c4dd 死亡站）。
- 常量裁定（既档）：e0134:175（.data 零填充尾区·节内偏移 0x5f1d4≥rawsize 0x5f000＋CRT 初始化 thunk 0x6f001a30 显式写 0＋全引擎 2551 读站 0 绝对写站＝E-0245 勘正候选⑥ 裁定）；e0231:805-806（0.0f 三证）。
- 生命链既档：e0314:70-72（[0x6fbb81d4]=0.0f 槽·vt+0x124 SetLife 槽·Set=FUN_6f67b310→FUN_6f03afb0·NaN→0 门）；e0240:42-43（CUnit vt 0x6fa4a704）。
- SetTimeOfDayScale join：e0313:206/317（lea ecx,[esi+0x5c] 调）。
- Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致，testdata\WarcraftIIIFrozenThrone\）。
- 通道＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台；crates 零触碰。

## 未决项（沿留移交 R610 起·按需域窗）
- ①e0213:71 站节点身份＝FUN_6f2676d0(2) 返回值域（0x80262 事件语义）＝e0213/e0231 域窗。
- ②FUN_6f26dbb0 索引包装族（含后继 0x6f26dbd0 体 6f039900 调站）own-body＝按需。
- ③R608 清单①③④⑤⑥⑦⑧承原样（0x6f49ae4b 宿主归容／0x6f470310／0x6f3c64c0／0x6f6607d0／0x6f4e2900／CEffectProcedural vtable 全表）。

## 实现范围（销案笔·零码）
- 机械对拍 46 项（verify_afb0.py）：afb0 extent/sha/44 条/边界/12 站 join（R588 零漂移·句柄对机读 edx=[ecx+0xc]@0x6f03afb3／ecx=[ecx+8]@0x6f03afb9＝e0340:999 形）；0x6fbb81d4 零填充/动态 thunk 逐条/0x3fa3faf7 全文件恰 1 站@0xbb69d4(_RDATA 0x6fbfb1d4) join；CUnit vt+0x124→FUN_6f67b310／+0x12c→FUN_6f667a40 join；FUN_6f67b310 体内容器同址（0x6f67b329 lea ecx,[esi+0x98]→0x6f67b333 call afb0）＋NaN→0 门（0x6f67b322 comiss/0x6f67b32f cmova）join；死亡站三站 R608 探针 PIN 恒等 join；派发臂（0x6f26b571..57f·节点=FUN_6f2676d0(2) 返回值 getter 形）与 SetTimeOfDayScale（6f26df60 extent [df60,df8e) ret+cc(2)·体内站 0x6f26df6c 前置 lea ecx,[esi+0x5c]＝e0313:206 join）站窗机读；0x6f26dbc1 宿主甄别＝FUN_6f26dbb0（索引包装 ret 8）非 6f26df60。
- 张力裁定＝解除：死亡站 0x6f65c4dd 定性从 e0247:190「SetLife(0.0)」成立（三重机读＝值 0.0f＋节点与 SetLife 漏斗同址＋NaN→0 门同语义）；e0213:71「定时器族移除」＝其自站域级定性（标签源 e0231:187 族列表头读法·常量域中立）；两站异站异节点无事实矛盾·原文不回改。
- 读法差三笔登记（不回改原文）：e0308:369 extent 止于 ret 起点（vs 机读 [afb0,b02f) 含 ret 4）；e0308:370 句柄对 [ecx+0xc]/[ecx+0x10]（vs 机读 [ecx+8]/[ecx+0xc]）；afb0 census 站 0x6f26dbc1 宿主归属。

## 验证结果
- verify_afb0.py **46/46 SELF-CHECK ALL PASS**，双跑输出 byte 恒等（run1.log/run2.log cmp IDENTICAL），退出码 0。
- docs/EVIDENCE.md 触及加跑 cargo test --workspace --test evidence_index_format（读数见台账 R609 节/提交消息实跑记录）。
- 全量未跑（多窗口令）；纯取证零码无 cargo 行为面。
- 工作件：.local/battle-afb0-ev-r609/（verify_afb0.py·run1/run2.log·build_blobs.py·blob×4·消息文件）不入仓。

## 共享档账目
- docs/evidence/e0335.md：增补 AFB0-EV 对账销案笔节（BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base·前缀恒等断言）。
- docs/tracks/tr-battle.md：前沿 R609 置顶（动态锚第一条前沿行〔R608 行〕1:1 前插·未触区字节恒等断言）。零可写刀挂载（销案笔无新独立可落码面·tr-battle 可写刀区零触碰）。
- docs/EVIDENCE.md：E-0335 行增补列＝合并瘦身一笔「OVR340（R607）＋TAILJUMP（R608）→OVR340＋TAILJUMP（R607/608）」（承载＝e0335.md 两节头在档机械核·R264 先例形）＋尾 token「；AFB0（R609）」＝格 150→159≤160·段全≤50·恰一行差·CR 守恒 397。
- .zcode/plans/battle-parity-ledger.md：R609 节（纯 LF 尾追加·显式 --base）。
- 本记录（工作树形）。
- 对账：开工 fetch HEAD==origin/main==b5a5decbe（调度基点一致）；班中基点前移一笔 f4545883（AUDIO-FWDPAD-EV audio 轮 109·与本面零档案交集·EVIDENCE.md 同档异行）；blob 自落位前一刻 HEAD blob 现读重建·显式 --base〔形态⑰⑱〕。
