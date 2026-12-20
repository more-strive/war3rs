# BATTLE-ABILACT-EV2 任务记录（2026-12-20·battle 台账 R594·取证窗续棒·纯取证零码）

## 目标

R592 节沿留移交②③④兑现＝②0x6f359e83/0x6f7033a0 零直调通道的表项驱动源③slot33 广播 arg0 语义（0x40090066 载荷域）④0x6fbed460 初始化写方（新钉全局）。零 REA job（查库先行·空洞零桥 capstone＋PE 直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 crates。

## 对账

- 调度令②③④与 R592 节沿留清单逐字命中（本度无转写偏差）。
- 姊妹窗 BATTLE-SLOT5DEEP-EV2（R595）同轮落库 R593②③＝异号零交集；其 R595 节明文「R594＝姊妹窗 ABILACT 续棒谱未落库先落库保号让位」＝本刀按调度令取 R594（零占用·无需让号）。
- 班中基点前移四笔 {14d2f6646 AUDIO-JASSCLR audio 96→39ee216c7 RENDER-LOCKTAIL render R254→1dc136b8f SLOT5DEEP-EV2 battle R595→e0eca5eca FOLLOWHIT-W battle R596 对账核转零增量→d7958d1d7 REGCHAIN2 核转笔}＝逐笔核触及面与本面零行为交集（R595＝e0335 同档异列·她 SLOT5DEEP 增补节/本窗 ABILACT-EV2 节；R596＝零增量核转）。
- 落库基点＝d7958d1d7（fetch 后 HEAD==origin/main）。

## 证据 ID 与既档引用（查库先行）

- e0094：广播族既档主体（槽31/32/33 下行＋槽34/35 上冒对＋cd50 渲染状态机「三 helper 均走 FUN_6f0ca010/0ca0f0」＋E-0059 命名互证）——slot31/32/34a/35a 四体机读逐位 join。
- e0236：『0x84=广播下行』＋「字号/字体变更全树广播机制」既档——slot33 语义既档 join。
- e0224：FUN_6f09cea0 字号 setter「rt+0x34 变值才写+vt+0x80 通知」既档——机读逐位 join。
- e0334：CTextFrame 族覆写 slot31/32（0x6f0a9d10/0x6f0a9d30）既档 join。
- e0302：0x6f0c9830＝(0,-1,[ebp+8]) e0321 清路对合既档 join（arg0 终端）。
- e0169/e0134/e0124：0x6f0a3a10 既档（21 files）。
- 0x6f04f1a0/0x6f04f200＝0x6f04f 大域既档原语（100/44 files·引用即闭）。
- 新钉：FUN_6f09cd13（+0x2c 状态重装体·arg0 源）。

## 实现范围（机读钉值·探针 PIN 全量）

③slot33 广播 arg0 语义＝+0x2c 状态槽载荷透传链：slot31/32 下行体 SEQ（e0094 join）＋字号源 FUN_6f09cea0 SEQ（e0224 join）＋arg0 源 FUN_6f09cd13 57B/22（新钉·0x6f04f200→[this+0x2c]＋slot33 下行透传）＋终端链 cd50(param 尾跳传递)→0x6f0ca010 渲染状态机 getter（mov eax,[0x6fbba11c]）→0x6f0ca020(1) SEH 建层→0x6f0c9830 19B/8（读 [ebp+8]）→0x6f0a3a10(0,-1,param)（e0302 既档对合）＋CTextFrame 族恰 3 类覆写消费＋调用方谱 76 命中→真 66/伪 10→CFrame 系可证恰 2 站＋64 真站跨类噪声域声明（R589⑦ 先例形）。
④0x6fbed460 全谱恰 2 站＝宿主 F 独占·BSS 零态＝沿留④翻案为负（raw 恰 4＝真 2 站 0x6f703402 写/0x6f7033ba 读全在宿主 F 体内＋a3 形 0x6f705425/a1 形 0x6f703990 两伪站边界剔除；初始化写方零·首帧差值门 jbe 首过安全）。
②两体全镜像零引用＝判零翻案（R593⑤ 先例同形）＝E8/E9＋imm32＋push＋mov reg,imm（含 bf/be）＋ff15/ff25 全零＝R592「表项驱动沿留声明」修正为判零（勘正候选：编译器残余未引用发射体·或运行期函数指针通道静态不可见＝沿留运行期承原样；R592 caller 谱恰 4 不变）。

## 未决项（沿留移交 R597 起·按需域窗）

①0x6f0ca020 195B/63 全 SEQ 逐句②0x6f0a3a10 295B 全 SEQ③FUN_6f09cd13 间接通道源（运行期承原样）④0x6f04f1a0/0x6f04f200 own-body⑤64 真站跨类噪声域逐站归属（低优先）⑥运行期件＝R585 UNPROVEN 承原样（他机）。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_battle_abilact2_ev.py：47/47 SELF-CHECK ALL PASS；--write 双跑＋--check 复跑同哈希 sha256 42d5d8a7b70bdb9879b54fd845741c28264fa8840046fd013b12b5555f69f625（摘要 4460B 纯 LF·探针 sha256 f1a5628c5bb821d50440b006225e976e9c24d6ed4949e9d1ca8893ba8ff5aa9a 22723B·七体 SEQ＋66/10 站校验＋全谱普查在 PIN）。
- 生成期自检红如实＝builder 检查侧四笔（长形 [reg+0x84] 站漏扫→补 ff 9r 84 00 00 00 形/0x2B sub 形漏→补/BSS 检查 v2o raise 形→改 secs 遍历/宿主 F 前垫 1-2B cc 非 3 连墙致 host_of 误判真站→改 extent 硬界判定），机器读数为准零 PIN 值改动。
- 触及 docs/EVIDENCE.md＝加跑 evidence_index_format（受保护 swap 跑法）。
- 全量未跑（多窗口令）；纯取证零码无 cargo 面。

## 账目

docs/evidence/e0335.md（增补 ABILACT-EV2 节·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base d7958d1d7）＋docs/EVIDENCE.md（E-0335 行增补列＝早段瘦身「INPUT-EV4：热键换算域＋互斥门＋四小体（12-20）」删＝承载=INPUT-EV4 增补节（R589 全文在档）＋摘要 e0335-inputev4-ev.txt＋台账 R589 节三承载机械核在档；尾 token「；ABILACT2-EV：广播 arg0＋判零＋零 init（12-20）」＝格 149→157≤160·段全≤50·CR 397 守恒·恰一行差）＋.zcode/plans/battle-parity-ledger.md（R594 节尾追加）＋docs/tracks/tr-battle.md（前沿 R594 置顶·动态锚第一条前沿行〔R595 行〕1:1 前插·未触区字节恒等断言内置）＋evidence/parsers/probe_battle_abilact2_ev.py＋evidence/summaries/battle-abilact2-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）。
工作件留 .local/battle-abilact-ev-r592/（recon3/recon3b/recon4/recon4b/recon5 py＋json·gen_probe2·probe_template2·build_blob×4·blob×4）不入仓。
