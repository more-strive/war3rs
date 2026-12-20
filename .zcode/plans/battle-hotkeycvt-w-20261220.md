# 任务记录：BATTLE-HOTKEYCVT-W（battle 台账 R616·tr-battle 可写刀⑩消费落码）

## 目标
消费 E-0335 增补 HOTKEYTRIG-EV（R603·`docs/evidence/e0335.md` 增补节＋台账 R603 节）＝热键字符→按钮触发码换算链模型层（KNIFEPACK R611 挂刀⑩）：slot3 0x40060064 臂换算分派体 FUN_6f376360 own-body 全链转产品模型层。模型层落码、行为接线沿留不落。

## 证据 ID 与资源/REA 依赖
- E-0335 增补 HOTKEYTRIG-EV（R603）：验收入口＝探针 `evidence/parsers/probe_e0335_hotkeytrig_ev.py` 98/98 同哈希 `eb9b9c3a…d7c91cd`＋摘要 `evidence/summaries/e0335-hotkeytrig-ev.txt`（9681B 纯 LF）。班中开工基线跑 `--check`＝98/98 exit 0（收班复跑同读数）。
- join 单源既档零重证：ctrlgroup.rs 数字键两级表单源（BYTE_TABLE/JUMP_TABLE/ARM_GROUPS/route_ctrl_key·R582 落码＝E-0328 增补五十三/五十四）＋hotkey_load.rs SLOT_SCAN_ORDER/偏移域词单源（R614 落码）＋selection::FN_GROUP_DEFINE_UI 同体 join＋INPUT-EV4②（互斥门写方销案）＋L23/L45/L156 既档键臂 join。
- 机械读数补充通道（只读 PE 直读·零桥零 attach 零新 REA job）：本窗 `.local/battle-hotkeycvt-w-r615/` recon×3（查读体 141 条 SEQ/换算体头段 53 条/尾段 88+31 条）＋表 PIN 提取（tbl_key_byte/tbl_key_jump/tbl_sub_byte/tbl_sub_jump/tbl_const27/tbl_sentinel/cselectmode_vt）——查读体五支出参装配与换算体尾段判序的机械精化来源（探针 SEQ 十进制站值→十六进制站锚脚本机械换算·禁手算）。

## 未决项（沿留移交 R617 起·按需域窗）
1. 下游臂 own-body 九件（FUN_6f375ea0/0x6f375100/0x6f377a50/0x6f377960/0x6f376020/0x6f2529a0/0x6f252a10/0x6f39c720/0x6f37a570）＝R603 沿留②③承原样。
2. FUN_6f3986c0/FUN_6f399230 own-body（主/次码读与位读原语·宿主预读承载）承原样。
3. B/A 组汇合段差（0x6f376b39..0x6f376b4a 间 B 组尾部指令）＝本窗登记沿留。
4. 0x6f3a1f30 臂归属（R603 沿留④）承原样。
5. 控制组命令号 0..9 与 {0x112,0x113,0x300..0x304,0x307,0x100} 键值业务语义（R603 沿留⑥）承原样。
6. 27 订单 id 业务名（0xD0xxx 带既档域词·R603 沿留⑦）承原样；表尾 4 槽 {0xd0022,0xd0021,0xd0010,0xd0007} 不参与 cmp 链＝登记如实。
7. 运行期接线（投递链头段返回值/克隆通道/信息条/声音/施令副作用）＝他机承原样。
8. 子分派码−2 表域外（flags 码−2>254）引擎界站未在档＝模型侧保守落 Default·沿留注记。

## 实现范围
- 新件 `crates/war3/src/game_input/hotkey_convert.rs`（模型层·纯核显式输入承载）：
  ①引擎锚七体 extent＋站锚三族（投递链/slot3/换算体/查读体/子分派）；
  ②门序路由纯函数三件（convert_head_route·convert_tail_route·subdispatch_route——数字键两级表面复用 ctrlgroup.rs 单源不重写＝R611 挂刀明令；子分派 255B 两级表机械转录·例外恰 {0,2,4,30,254}＝bt[4]=0 键值 6 同臂为表值权威如实注记）；
  ③订单 id 27 值表＋23 站对拍链三分组（NetA/NetB/Swap/NoMatch·耗尽末站 jne 直落 A 汇合点机械精化落模）；
  ④查读体 hotkey_scan_12slots（SLOT_SCAN_ORDER 单源·双门槛 [rec+0x94]/[rec+0x138]·比对 [rec+0x190]→[ability+0x5ac]）＋scan_outputs 机械五支装配（位读两支/单哨兵两支/双哨兵零写 ret 1·域词勘注＝四出参源全 ability 域）＋哨兵 0xd0142；
  ⑤slot3 臂表 9 项＋五项表＋CSELECTMODE_VT11＋事件克隆体模型（CLONE_VT_TRIPLE＋0x1cB 原样承载）＋census 3/1/6 宿主谱常量。
- `crates/war3/src/game_input.rs`：mod 声明＋re-export 两块（+17 行·纯 CRLF 1043 守恒·diff -0/+17）。
- 新套件 `crates/war3/tests/battle_hotkeycvt_e0335.rs`（S0–S9c 十四测）。

## 验证结果（实际输出）
- 新套件 battle_hotkeycvt_e0335 **18/18**（期望独立转录自探针 PIN/摘要·生成期检查侧红五笔〔PIN 十进制误减 base×2/奇码 3·0x101 落 bit0 臂×2/矩阵选码〕全测试侧＝产品 PIN 零改动）。
- 同域回归六套 **75/75 零回归**：battle_input_e0335 16·e0335b 9·e0335c 10·takerprot 12·hotkeyld 16·ctrlgroup 12。
- cargo check -p war3 --lib 绿（Finished·2 warnings＝audio/notif_upstream.rs 非大写常量＝他窗在途件所有·非本窗码面）。
- rustfmt 三件幂等 CLEAN（hotkey_convert.rs/battle_hotkeycvt_e0335.rs/game_input.rs；game_input.rs rustfmt write 曾整文件 CRLF→LF 翻转＝python 行尾复原守恒 1043·复跑 --check CLEAN·diff 纯 +17/-0）。
- 探针 --check 复跑 98/98 exit 0（收班口径）。
- **全量未跑（多窗口令）**。

## 对账与取号
- 开工 fetch HEAD==origin/main==a8bf318d6（调度基点一致）＝可写刀⑩未消费实锤（清单行「未消费·R611 挂出」＋hotkey_convert/battle_hotkeycvt 件名 crates 零命中）。
- **班中基点前移四笔**：071ae29a5（姊妹窗 BATTLE-HOTKEYCLR-W battle R615 先落库保号＝**消费注记八被其占用·本窗让号 R615→R616·注记八→注记九**·其提交明文占用两号如实承档）→2a3e4b8ba（RENDER-2D00-EV render R269）→838b763d9（AUDIO-FWDPAD-W audio 轮 112）→82cc8661d（RENDER-3350-EV render R270）；后三笔零共享档交集。
- game_input.rs 盘面版恰＝新 HEAD blob＋本窗 17 行增量（四笔零触此档＝diff -0/+17 实证·免重建）。
- 共享档 blob 自落位前一刻 HEAD blob（82cc8661d）现读重建·显式 --base（形态⑰⑱）。
- 取号四处零占用核：「## R616」台账/tr-battle 前沿行/证据档消费注记九/git log；件名谱 hotkey_convert/battle_hotkeycvt 零占用。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 G0 机读）。
- 盘面他窗在途件（audio hostband 系 ??/render 2f80 系 ??/sdbhost20 系 M/audio.rs M/q2sub 残留）零触碰零卷入；台账 R611 暂不挂面清单全数不碰。
