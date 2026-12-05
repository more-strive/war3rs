# INPUT-EV 窗任务记录（2026-12-05）：对局输入与命令链取证班

- 窗口身份：第十二批 INPUT-EV（纯取证，对局线）。任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md` INPUT-EV 节。
- 开工核对：main=`94438d9a`（git log -3 复核）；Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 实测吻合；`python -I evidence/parsers/uc_emu32.py testdata/WarcraftIIIFrozenThrone/Game.dll --selftest`＝10/10 PASS。
- 验证口径：多窗口令（AGENTS.md 2026-12-05 12:15，提交 07ec75a9）——本窗零 crates/ 触碰，只跑 `cargo test -p war3 --test evidence_index_format`；全量未跑（多窗口令）。
- 预占 E-ID：E-0335（登记前按 docs/EVIDENCE.md 末号复核，现 E-0333；E-0334＝M-TEXT-EV 在途未入库件，只读不碰）。

## 目标（七问）

| 问 | 内容 | 上游未决 |
|---|---|---|
| Q1 | 命令卡点击→能力→订单 id 换算体与 CCommandBar vt 基 | E-0262 未决② |
| Q2 | 框选（拖拽矩形）写入链：FUN_6f3681c0 逐句、FUN_6f363020×21 内层、FUN_6f379120 输入边 | E-0262 未决④ |
| Q3 | 对局帧类 vt 精确切基与 FUN_6f3683f0/8440/81c0 三 handler press/release/drag 槽位终裁 | E-0262 未决③ |
| Q4 | UI 点单带挂接面：FUN_6f69c830/d360/d910/e240 群与泵观察者对象的注册边 | E-0262 未决①＋E-0250 沿留① |
| Q5 | 选集容器类名终裁与 CUnitSet 对象域布局 | E-0262 未决⑤⑧ |
| Q6 | 对局内热键面（按键→命令卡按钮命中→订单下发链、热键来源、匹配规则、聊天互斥门） | 新面（预占 E-0335 主内容） |
| Q7 | FUN_6f373c00 选择提交原语体内层 | E-0262 未决⑥ |

## 证据 ID 与查库账（命中即引，不重取）

已核「载到哪一步」：
- **E-0262**（e0262.md 全文＋e0260-mouseband-sel.txt）：选集容器布局表（+0xc/+0x10/+0x1e0/+0x1f8/+0x200/+0x204/+0x208/+0x20c）、快照原语对 FUN_6f275d90/FUN_6f275b80、选择应用体 FUN_6f379120 下游链、四件套 UI 点单带形状、CInfoPanelGroup vt=0x6f991868（slot27=FUN_6f3aa5e0 12 格装配）、CCommandBar TD=0x6fb8e188（vt 基沿留）、对局帧 vt 域 0x6f98dcxx（基候选 0x6f98dcc0，槽位候选级）、SelectionCircle 39 站分带。dump 复用＝`evidence/parsers/_dump/e0260/` 75 体（本班七问关键体全部在档：0x6f3681c0/0x6f3683f0/0x6f368440/0x6f373c00/0x6f379120/0x6f3519c0/0x6f343dd0/0x6f3756a0/0x6f69c830/0x6f69d360/0x6f3aa5e0/0x6f3bcd60/0x6f275d90/0x6f275b80/0x6f379b40 等）。
- **E-0310 增补二**（e0310.md）：`GetOrderFlags@0x6f399290`（CCommandBar bar=[game+0x3c8]、OrderTypeReg=bar+0x188、按钮记录表=bar+0x160、节点 rec 布局 {+4=a0,+8=orderId,+0xc=a3,+0x10=F,+0x14=a4,+0x59c=a5,+0x5a0=a6,+0x5b4=a8}）、`CCommandBar::RegisterOrder@0x6f3aca90`、`CCommandBar_FindButton@0x6f398950`、`CCommandBar_Ctor@0x6f37fc80`（表 ctor 0x6f37e350/0x6f37e2d0）、50 注册站表、事实五两核逐位路由、事实六 20 变体。**未决②的「CCommandBar 记录侧」已闭；余＝vt 基＋点击→记录→下发的 UI 侧边。**
- **E-0250**（e0250.md）：事实A 推入上游带全表（UI 点单带 0x6f69d0c0 群与命令消费带 0x6f216530/600 同带）、沿留①＝观察者对→消费带中段管道（本班 Q4 同洞）、订单记录 SOrder 形（+0x24=id/+0x48/4c=点）。
- **E-0328**（e0328.md §2.1）：Enable{Drag,Pre,}Select 三旗写 [CGameUI+0x290/298/2a0]＋副作用、SelectUnit→0x6f26ff80 硬上限 12、IsUnitSelected 双表（同步 0x6f272c20=[sel+0x00]／本地 0x6f272c50=[sel+0x1e8]）、ClearSelection、SyncSelections、GetPlayerSelectable。
- **E-0193d**（e0193d-ctor-members.txt）：CGameUI ctor 成员表——`+0xf2 0x1c0B FUN_6f37fc80=CCommandBar（参=+0x10a）`、+0xf1 CInfoBar、+0xf7 CHeroBar、+0xf8 CPeonBar（共参宿主帧 "SimpleConsole"）；CCommandBar 挂 CGameUI 的成员槽/宿主帧边在档。
- **E-0264**：FUN_6f373c00 定性＝14454B 选择面板数据构建体（0x6f373ce5 站读 +0x1d8），选择提交语义归本窗（Q7）。
- **E-0210**（70 码命令域与 SEND_PATHS）、**E-0244**（46 站）、**E-0327**（选择 10 名 native）、**E-0278**（melee 残 native——0x6f399290 在档引用）。

## REA/raw 依赖

零 REA job（零桥 capstone＋uc_emu32；复用 E-0262 的 10 job 10 raw 与 dump，不重投）。

## 进度

- [ ] Q3 对局帧 vt 切基与三 handler 槽位终裁
- [ ] Q1 CCommandBar vt 基＋点击→订单换算体
- [ ] Q5 CSelectionWar3 身份直证边＋CUnitSet 布局
- [ ] Q2 框选拖拽链逐句
- [ ] Q4 UI 点单带挂接面（指针污点扫描＋push imm32 两通道）
- [ ] Q6 对局内热键面
- [ ] Q7 FUN_6f373c00 内层
- [ ] 登记（e0262.md 增补节／e0310.md 文末／E-0335 新档视确成新面）＋索引行＋TRACKS 挂号＋台账

## 未决项

（随班登记）

## 验证结果

（收班时填）


## 验证结果

- `python -I evidence/parsers/probe_e0335_input_chain.py testdata/WarcraftIIIFrozenThrone/Game.dll`＝**54 PASS／0 FAIL**，双跑同哈希（摘要 `evidence/summaries/e0335-input-chain.txt`）；uc_emu32 真字节三式（FUN_6f272110 转发/CCommandBar ctor/CWorldFrameWar3 ctor 双 vt）全过。
- `cargo test -p war3 --test evidence_index_format`＝绿（收班提交前实跑）。
- 全量未跑（多窗口令，2026-12-05 12:15；本窗零 crates/ 触碰）。
- 登记面：e0335.md 新档＋e0262.md/e0310.md 增补节＋EVIDENCE.md（E-0335 行＋E-0262/E-0310 增补 token＋计数 333）＋TRACKS.md 三处＋台账 R103＋任务记录本节。
- 未决沿留五条（见 e0335.md 未决节）；E-0334 已由 M-TEXT-EV 在 2343135f 先落（本窗只读未碰）。


## 验证结果

- `python -I evidence/parsers/probe_e0335_input_chain.py testdata/WarcraftIIIFrozenThrone/Game.dll`＝**54 PASS／0 FAIL**，双跑同哈希（摘要 `evidence/summaries/e0335-input-chain.txt`）；uc_emu32 真字节三式（FUN_6f272110 转发/CCommandBar ctor/CWorldFrameWar3 ctor 双 vt）全过。
- `cargo test -p war3 --test evidence_index_format`＝绿（收班提交前实跑）。
- 全量未跑（多窗口令，2026-12-05 12:15；本窗零 crates/ 触碰）。
- 登记面：e0335.md 新档＋e0262.md/e0310.md 增补节＋EVIDENCE.md（E-0335 行＋E-0262/E-0310 增补 token＋计数 333）＋TRACKS.md 三处＋台账 R103＋任务记录本节。
- 未决沿留五条（见 e0335.md 未决节）；E-0334 已由 M-TEXT-EV 在 2343135f 先落（本窗只读未碰）。
