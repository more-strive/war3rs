# BATTLE-HOTKEYTRIG-EV 任务记录（battle 台账 R603·2026-12-20）

## 目标

battle 台账 R601 节沿留移交④（＝R600② 承原样）「热键字符→按钮触发码换算体＋聊天互斥门写方」体级取证。e0335.md 新增增补节 HOTKEYTRIG-EV；互斥门写方半边经查库裁定引用即闭（INPUT-EV4② R589 既档已闭至体级），本刀兑现换算体半边。

## 身份与对账

- war3rs 仓库 D:\code\GameCode\war3rs，分支 main；ZCode 派工体系窗（GLM-5.3-Flash）。
- 开工 fetch HEAD==origin/main==851820f41（audio 轮 103 顶）；前身窗 sess_25fa86b2（BATTLE-READYCALLEE-EV·续棒满 2）ListSessions 现态＝idle＝未运行，其面已落库 9ae284a73（battle R601）＝无复活撞车。
- 台账末节现读 R601；R601④ 现文即本面（换算面未闭·L161 沿留承原样）→按 R601④ 顺延执行。
- **班中基点前移四笔**：9d01421af（AUDIO-HOSTWIRE-W audio 轮 104）→d0250c19e（AUDIO-SHORTTAG-EV audio 轮 105）→98cbeaa15（**BATTLE-TAKERPROT2-W battle 台账 R602**＝姊妹写码窗先落库保号·本刀**让号取 R603**·其在档明文预告「姊妹取证窗 HOTKEYTRIG 在跑＝异列可并行」＝E-0335 行其动 cell3 开发列·本刀只动 cell6 增补列＝异格不冲突）→2d26a09b（RENDER-GATE790-EV render 台账 R259·触 EVIDENCE E-0291 行＝与本面 E-0335 行异行）。blob 自落位前一刻 HEAD blob 现读构造·显式 --base。

## 证据 ID 与查库复用（只引不重取）

- E-0335 主档＋各增补节：Q6（L48 热键面开局）、INPUT-EV2（L101 沿留）、INPUT-EV3（L160-161 键分发主臂头段＋末跳沿留）、**INPUT-EV4（R589）①②**＝0x6f3520f0 own-body 全 SEQ＋互斥门 [CGameUI+0x1ac] 写方 FUN_6f34ebd0/FUN_6f3900a0（＝本面互斥门半边销案依据）、INPUT-EV4⑥ FindButton 命令栏键域家族 census、L156 三模式 slot3 臂表、L23/L45 CSelectMode 键臂既档。
- E-0174 D7：键码门 FUN_6f152dc0＝VK→引擎键码 48 行（0x2xx 特码源·字母透传域）。
- e0213:696：键盘事件域 [e+8]=0x40060064（按下）/0x40060066（释放）。
- 换算面既有覆盖 grep：docs/evidence/ 与 evidence/summaries/ 全文「换算」零命中＝空洞成立。
- 目标二进制：Game.dll sha256 e04d1716603c…0c3a 动前实跑一致（recon1 输出核对）。

## 实现范围（取证闭合面）

1. **投递链站级**：FUN_6f3519c0 的 0x40060064 臂（站 0x6f351b7c→0x6f351bbe 尾跳 0x6f3520f0）→0x3520f0 头段转发门（slot6=0x6f350ba0 机读）→CSelectMode slot3 0x6f3756a0 own-body（extent/sha/臂表十臂机读）→0x40060064 臂→**换算分派体 FUN_6f376360**。
2. **换算分派体 FUN_6f376360 own-body**：[0x6f376360,0x6f376f5f) 2454B/746 全 SEQ。键值域九臂：数字键→控制组命令号（两级表 0x6f376c20×0x6f376bf0）→FUN_6f2753f0/FUN_6f69f5f0 按号施令＋FUN_6f379b40 组唤回；0x300..304/0x307/0x100→薄壳 0x6f34e100/0x6f34e180；0x112/0x113→选择循环；**字母域→FUN_6f371760 事件克隆体→FUN_6f39c5b0 12 卡槽热键查读体**→27 订单 id 对拍链（23 站三分组）→FUN_6f33b410 声音→FUN_6f3752c0 子分派。
3. **FUN_6f39c5b0 own-body**：141B/141 全 SEQ；4 组×3 槽（stride 0x10）扫读；**热键比对站 0x6f39c607 `cmp [ecx+0x5ac],ebx`＝按键值 vs [rec+0x190]→+0x5ac**；主/次码读＋哨兵 0xd0142 对拍；出参四写 ret 0x30；caller 恰 1＝换算体独占。
4. **FUN_6f3752c0 own-body**：381 条全 SEQ；flags&0x3ff 位域分派＋码−2 表（0x6f375400×0x6f3753f4）→0x6f377a50/0x6f377960；caller 恰 6。
5. **FUN_6f371760 事件克隆体**：17B/17 全 SEQ；vt 三段覆写 0x6f95214c→0x6f952160→0x6f956550。
6. **caller census×3**＋**+0x5ac 写方负结论**（89 disp32/SIB＋C7 imm 两形全 .text 恰 0 站）。
7. 归判：键路径＝直派发非事件注入（与点击路 0x1a0065 事件注入不同形）＝**换算体面闭（落档不落码）**。

## 未决项（沿留移交 R604 起·按需域窗）

①+0x5ac 热键域装载写方（零静态直写站＝他形/运行期候选·注册域窗）；②0x6f375ea0/0x6f375100/0x6f377a50/0x6f377960/0x6f376020 下游臂 own-body（其中三体有 INPUT-EV4⑥ 既有锚）；③0x6f2529a0/0x6f252a10/0x6f39c720/0x6f38f9d0/0x6f38faf0 own-body；④0x6f3a1f30 臂归属；⑤0x6f2753f0/0x6f69f5f0/0x6f379b40/0x6f272320 施令体内层；⑥控制组命令号 0..9 与特码键值业务名；⑦27 订单 id 业务名（0xD0xxx 带）。R601 沿留①②③⑤⑥＋R602 沿留①-④承原样。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_e0335_hotkeytrig_ev.py --write`：**98 passed, 0 failed**；复跑 --write：**98 passed, 0 failed**；--check：**98 passed, 0 failed**。摘要 evidence/summaries/e0335-hotkeytrig-ev.txt 9633B 纯 LF，sha256 abb66c66c7f2ce8b7c62fa42bf4aeba5eb226f0b3593a5090e1b3452d9e32a0a（双跑一致）；探针 sha256 c7cd152a8ed468fc30b76b4ac28d8d70e9b87ad484c16814062b7551c3a114c8（78714B）。
- PIN=builder .local/battle-hotkeytrig-ev-r602/（recon1-11→gen_probe）自 Game.dll 机械读数注入零手抄；生成期自检红多笔全检查侧（builder 探针引号转义/TPL 花括号转义/站址 0x6f3765ab→0x6f3765ac 按机读校正）＝零 PIN 值改动。
- 共享档四 blob 构造断言全过（前缀恒等/CR 守恒 397/恰一行差/行数 +1/前沿锚唯一）；evidence_index_format（受保护 swap 跑法·cargo exit 0）**6 passed 0 failed**（恢复 sha256 对拍 IDENTICAL）。
- **全量未跑（多窗口令）**。

## 账目

docs/evidence/e0335.md（增补 HOTKEYTRIG-EV 节·BLOBFILE 尾追加）＋.zcode/plans/battle-parity-ledger.md（R603 节·同款）＋docs/tracks/tr-battle.md（前沿 R603 置顶前插）＋docs/EVIDENCE.md（E-0335 行增补列尾 token「；HOTKEYTRIG（R603）」＝格 140→157）＋evidence/parsers/probe_e0335_hotkeytrig_ev.py＋evidence/summaries/e0335-hotkeytrig-ev.txt（两新件 PATH=blobfile 等号形）＋本记录（工作树形）。工作件留 .local/battle-hotkeytrig-ev-r602/ 不入仓。crates/ 零触碰；盘面他窗在途件（sdbhost20 两 M/audio-hitcc M/render-sdbhost20 M/q2sub 残留/render-gate790 系）零触碰零卷入。
