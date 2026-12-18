# 任务记录：BATTLE-CARRY10-EV（battle 台账 R545·纯取证零码窗）

## 目标

消费 battle 台账 R544 节沿留移交①②（R545 起·按需域窗）＝①EH 池带余体 own-body（析构 callee 0x6f59fb20/0x6f59e620 零在档→体级全转录）＋②FUN_6f8a4310 的 26 站谱（21 唯一 callee）own-body 族（先全量查库防单名假阴性·命中即引用即闭只做余项）。

## 开工对账与取号

- 调度基点 HEAD=31700cc5d；开工 fetch（首连 TLS 瞬态失败一次·重试即通）后 origin/main==HEAD==cf6ef881（TESTVEC-SYNC-W 轮 90·audio 域·与本窗五件零交集）；班中基点前移一笔（见下方勘正注记）。
- 台账末节现读 R544 零占＝取 R545；tr-battle 前沿行现读 R544 置顶（现文为准）。
- 前身窗 sess_e4ecf90c（CARRY9 续棒 2/2 满）收班退休＝非死窗接替、无在途稿；其面（R544 定谳①–④）已由 31700cc5d 落库＝引用即闭。
- 盘面在途 M 两件（crates/war3/tests/game_host_chain_e0212_e0209.rs／game_hud_render_e0209.rs）＝他窗 HUD 域在途＝零触碰零卷入。

## 勘正注记（班中基点前移一笔·首建消息快照不回改·本注记为准）

首建提交 f7c9cc6f7 消息「班中基点零前移」句系首建快照：实际班中基点前移一笔 cf6ef881→645185ac（TESTVEC-SYNC-W 续棒＝audio 台账轮 91·五件＝audio 台账/任务记录/tr-audio/两 HUD 测试件·与本窗六件零交集·且其提交消息已点名本窗两件 ?? 留盘件零触碰）＝本窗按 CAS-FAIL 换基纪律三 blob 自 645185ac HEAD blob 重建后重提＝**首建提交 f7c9cc6f7 的实际提交基＝645185ac**（BLOBFILE 构造基==提交基恒等）·消息基点叙述以本注记为准（先例＝e36a4066d MENU-SCRIPT3-EV R485 基点勘正注记二追记笔同形·消息不回改）。

## 查库先行（证据 ID 与命中面）

21 唯一 callee 逐址扫 docs/evidence/ 全文＋evidence/summaries/（FUN_/0x 两形＋全历史增补节）＝**6 件引用即闭（开档核到 own-body 级·R543/R544 教训笔执行）**：

| 地址 | 既有证据 | 级别 |
|---|---|---|
| FUN_6f8a4c70 | e0278 R542 定谳② | own-body 202B/76·sha bf54ad5e 在档 |
| FUN_6f03b720 | e0313 | extent [0x6f03b720,0x6f03b748) 40B 附着点默认体 |
| FUN_6f1c5010 | e0213（CTARGET-NAMES R395 增补） | own-body 33B ret 8＋SEQ |
| FUN_6f1c3330 | e0333 ⑤＋e0340 增补七 | 语义形 [ecx+idx×4+0x58] 6 条＋槽表体级直证 |
| FUN_6f206680 | slot3-arms-ev-bodies TK | own-body 全 SEQ（句柄对赋值原语） |
| FUN_6f66ea60 | e0278 L4＋C-B19 | 创建旗查询体三掩码站在体 E8 144 站＋谓词已落码 create_flag_query_6f66ea60 |

其余 15 件空洞成立（仅列表/语义点名/零在档）→ own-body 全转录。①两析构 callee 查库仅本窗 R544 自身引用＝零在档确认。

## 资源/REA 依赖

- Game.dll testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 动前实跑一致。
- 零 REA job（全程零桥 capstone＋PE 直读）；无共享桥触碰。
- 复用先例机械：probe_battle_carry9c_ev.py 体校验框架；FN_4310_SEQ（R544 在档）提供 26 站 caller 站址与调用语境机器读数（零手抄来源）。
- dump/构建工作件（不入仓）：.local/battle-carry10-ev/{dump_bodies.py,dump_out.txt,dump_out2.txt,census_t.json,build_probe.py,build_registrations.py,fix_builder.py,*.blob}。

## 实现范围（定谳摘要·全文见 e0278 本日注记）

1. **①析构对 own-body**＝FUN_6f59fb20 [0x6f59fb20,0x6f59fb53) 51B/23 条·sha 85b11b86…453ea（Release×2＋尾清理 call 0x6f771b16·census E8 恰 0/E9 恰 17 全落 EH funclet 池带＝纯 EH funclet 引用形·次入口 fb30 E9 恰 2）＋FUN_6f59e620 [e620,e648) 40B/18 条·sha 29a872cf…78ed3（尾 jmp→0x6f04d0e0 裸 ret 桩·E9 恰 34）。
2. **②15 件空洞 own-body 全转录**＝A1 0x6f8a9fa0 49B／A2 0x6f8a8390 46B／A3 0x6f3648a0 27B／A4 0x6f89b4c0 27B／A5 0x6f8a7200 108B／A6 0x6f8a9920 61B（单 caller）／A7 0x6f8a51c0 471B（SEH）／A8 0x6f8a5c40 265B（单 caller）／A9 0x6f89bf80 27B／A10 0x6f8abff0 172B／A11 0x6f8a48b0 584B（SEH·单 caller·独立体核实＝FUN_6f8a4580 本体 [4580,4796) 区间不含 48b0＝区间包含核验通过）／A12 0x6f8abe30 221B／A13 0x6f8a93e0 303B（ret 0x14＝e0330 签名 join）／A14 0x6f8a9510 241B（ret 0xc＝e0330 签名 join·e0330-ai-deep 语义行逐项 join）／A15 0x6f8a9960 66B（R541 extent 零漂移复钉）。
3. **顺带**＝FUN_6f8a4580 extent [0x6f8a4580,0x6f8a4796) 536B/176 条新钉（ret 4 @4793·SEH push 站 0x6f8a4586 R542 join 复钉）＝A11 独立体核验的定谳面。
4. crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰（evidence_index_format 不适用）；零行为代码。

## 验证结果（实际输出）

- probe_battle_carry10_ev.py：**274/274 SELF-CHECK ALL PASS**（RUN1/2/3 同）。
- --write 双跑＋--check 复跑摘要同哈希：sha256 **d6df82668ac10f68140c3c18949c727944dabac00cad94fb3ef91104900c69e5**（三次一致·HASH SAME x3）。
- 同域回归三支：probe_battle_carry9_ev.py --check＝152/152 PASS；probe_battle_carry9b_ev.py --check＝10630/10630 PASS；probe_battle_carry8_ev.py --check＝SAME（5b253dd3…2582 恒等）。
- 纯取证零码＝cargo 门不适用；**全量未跑（多窗口令）**。

## 未决项／沿留移交（R546 起·按需域窗）

① 本刀 15 体新发现的 callee own-body 族（6f89e780 分派尾调／6f771b16 带参 free／6f651510／6f053660 向量／6f03e3a0／6f8a9b30／6f8a65c0／6f677900／6f4791b0／6f597800／6f6356a0／6f635580／6f672a90·查库后按需）；② FUN_6f8a4580 own-body 逐句（extent 本刀已钉）；③ R542② 0xd0006 订单域窗／R534③–⑤承原样。另登记＝A5/A7/A11 三处 eb05 跳过惯式的空支合并点语义（空支 eax=0 并入 test [eax+0x2d0] 路径）按机器读数如实登记·运行期语义归 AI 域窗裁定。

## 账目

docs/evidence/e0278.md（注记增补·BLOBFILE 自 cf6ef881 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R545 节尾追加·同款）＋docs/tracks/tr-battle.md（前沿 R545 置顶·R544 降次位·动态锚 1:1 前插）＋evidence/parsers/probe_battle_carry10_ev.py＋evidence/summaries/battle-carry10-ev.txt 两新件＋本任务记录新件＝共六件。构建器自检：三 blob UTF-8 合法·纯 LF·尾行终止符完整·构造基＝提交时现读 HEAD。

## 过程坑（本窗自记）

- Bash heredoc 反斜杠吞噬再证（构建器补丁经 heredoc 注入 `\0` 变 NUL 字节＝SyntaxError source cannot contain null bytes）→ 改 Write 落修复脚本替换回 `\0` 两字符即愈＝既有记忆配方复用。
- 走查真界算法两坑自纠：①`eb N` 短跳＝体内跳过/合并点·不可作体尾（初版把 A5/A7/A11/A12/A13 五体早停·A7 471B/A11 584B 均被截半）；②E9 外跳遇 jcc 目标＝候选止点时不得续走误判（A1 je 目标恰为止点本址＝体含合并尾）。修正后 17 体 extent 全过「cc 垫/次序言/分支目标域」三判据＋同域回归零漂移。
