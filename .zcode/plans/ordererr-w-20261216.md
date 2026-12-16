# ORDERERR-W 任务记录（对局台账 R409·消费落码窗）

- 身份：war3rs 对局线写码窗（GLM-5.3-Flash，ZCode 派工窗）。开工基点：git fetch 后 HEAD=71a55df2=origin/main 同点。
- 调度基点 50f3a94e；任务书取号 R408 已被 BATTLE-REALIZE-EV 同窗自任接续（4f010248）占用＝台账末节现读 R408，本窗顺延取 **R409**（先落库保号、后到让号）。

## 目标

消费 E-0213 增补 CTARGET-NAMES-EV R395/R396（7b33c0a4）的命令错误显示与光标映射面，落码纯核模块 `crates/war3/src/game_input/order_error.rs`（game_input.rs 只加一行 `pub mod`）＋新套件 `crates/war3/tests/order_error_table_e0213.rs`。码侧现状＝三址 FUN_6f353620／FUN_6f2765e0／FUN_6f36d1a0 全库 crates/ 零命中（开工 git grep 复核零命中），音效半边已有 `audio.rs COMMAND_FEEDBACK_LABELS` 8 标签（宿主 0x6f34_fc10）。

## 证据 ID 与依赖

- **E-0213 增补 CTARGET-NAMES-EV R395**（docs/evidence/e0213.md L337–354）：①kind 码→发送码链 ②返码 0xdd/0x57 业务名 ③FUN_6f353620 全表 217 项（200 键+17 NULL）⑤六体体级（FUN_6f2765e0/FUN_6f38b940 等）②④事件/光标字段。
- **E-0213 增补 CTARGET-NAMES-EV R396**（同档 L356–365）：勘误追记一（0xa0010 实属邻接体 0x6f69ffa0·分派条件未证＝不建模）＋追记二（⑩尾站三 mov）。
- 摘要 `evidence/summaries/ctarget-names-ev-20261216.txt`（527 行：附录 A 站级钉值／附录 B 217 项全表／附录 C 光标 token 与 RGB 前 9 组）。
- 探针 `evidence/parsers/probe_ctarget_names_ev.py`（174 断言·双跑同哈希 e895d7c3…06d61）；机械导出工作件 `.local/ctarget-names-ev/keys_6f353620.txt`（200 行·码/串址/键三列·LF）＝测试期望数组的机械来源（与手抄模块表互检）。
- join（零重证）：E-0210（码名表）／E-0250（0xdd 未识别订单）／e0262 R346（光标 token 注册表+着色表）／E-0130③（光标资产轴）／e0340（kind4 'CloseEnoughRange' 近距门）／E-0279 增补①（命令反馈 8 音标签·switch 0x6f34fd0c）。

## 证据契约与验收输入/预期（写码前先立）

- **C1 错误码→串键表**：索引=码−3（`add eax,-3` @0x6f353628）；表界 `cmp eax,0xd8`+ja @0x6f35362b（无符号出界即缺省）；跳表 [eax*4+0x6f353ed8] @0x6f353636；入表域码 0x03..0xdb＝217 项；17 缺省(NULL)码 {0x15,0x20,0x45,0x54,0x55,0x64,0x65,0x66,0x68,0x6b,0x71,0x7c,0x92,0x94,0xb7,0xb8,0xb9}；非空键恰 200。验收：表长 217／非空 200／NULL 码集全等／全 217 逐项（期望数组自 keys_6f353620.txt 机械生成，与模块手抄表对拍——手抄错即红）／边界 0x03→"Nofood"、0xdb→"Replaceme"、0x02→None（下出界）、0xdc→None、0xdd→None（出表·R395② 钉）。
- **C2 聚合体**（FUN_6f2765e0·164B·ret 0x18）：`mov edi,0xdd` @0x6f27660f 先置（空选集 [esi+0x20c]==0 je @0x6f276614 直返 0xdd；空链同返 0xdd）；逐员 `ecx=[esi+8]` 零员跳过（test/je @0x6f276635）→FUN_6f6806d0 六参透传 @0x6f276649；返 0＝`xor edi,edi` @0x6f276660 受理即出；否则 `cmp/cmovl` @0x6f276652/54（有符号）取最小。验收四向量：空选集→0xdd；首员受理→0（后续员不触＝闭包计数断言）；全员失败→最小返码（初始 0xdd）；单员 0x57→0x57／单员 0xdd→0xdd。
- **C3 返码显示路径**：无串键→无文本无音效直退（0xdd：FUN_6f353620 出表缺省返 0＝无文本无音效·R395② 钉）；有串键无音效→只交付串键（0x57→"Cantpawn"：串键在案＋FUN_6f34fc10 音效表无 0x57 无音效支·R395② 钉）。**码→音效标签键控不在档**（E-0279 增补① 只钉 8 标签宇宙与无命中→stop 0x6f33b4f0，未钉逐码键控）＝音效半边以调用方显式输入 `sound_present` 承载，不建模逐码判定。文本显示原语 FUN_6f350700 未建模（不造 UI）。验收：0xdd→(None,false)；0x57→(Some("Cantpawn"),false)；0x03+sound→(Some("Nofood"),true)；0x03−sound→(Some("Nofood"),false)。
- **C4 kind→发送码映射**（R395①·R396 勘误一后口径）：kind2→0xa0011 UnitOrderTargetPoint；kind4·6 无光标信息形→0xa0012 UnitOrderTargetImage（kind4＝近距 'CloseEnoughRange' 变体门·e0340 join）；kind4·6 有光标信息形→0xa0014 UnitOrderTargetImageFogged；kind0x100→0xa0013+0xa0015 两发送体并存（分派族 0x6f3ae5d0/0x6f3ae780 两臂·臂选条件未证＝成对返回不择一）；0xa0010 UnitOrderBasic 回落臂**不建模**（勘误追记一：0xa0010 imm 实属邻接体 0x6f69ffa0·分派条件未证）。验收：六 kind 向量＋五码名对（E-0210）＋0xa0010 名不进表（None）。
- **C5 光标面**（R395④·附录 C）：token 11 串按址序 {Normal,Select,Target,TargetSelect,InvalidTarget,HoldItem,Scroll,Left,Right,Up,Down}（0x6f9895c0..0x6f989614+0x6f95b308/0xc）；id↔token 钉值仅 4=InvalidTarget／5=HoldItem／6=Scroll／7=Left，其余 id 未钉→None。着色 RGB 表 0x6f98dc24（3B/项·id*3 步进·**表域 18 项**）：前 9 项钉值 ffffff/ffff00/ff0000/00ff00 ×2 周期+ff0a20（id8 破周期）；**id9..17 未钉＝沿留**（探针只断言前 9 组；不读新字节）。验收：11 串序／id4..7／RGB 9 项逐项＋9..17→None＋表长 18 事实。

## 未决项（登记沿留）

- ① FUN_6f2735e0（1453B 订单 realize 体）全转录——照录 R396 沿留②（归取证窗）。
- ② CGhostImage 字段业务名全表——照录 R397 沿留①（归取证窗·类布局专项）。
- ③ FUN_6f6737c0／FUN_6f673640 确认音两体消费——归 E-0279 音频域窗（本刀零触碰）。
- ④ 运行期键名（R394 沿留③）——归运行期域。
- ⑤ 码→音效标签逐码键控（FUN_6f34fc10 switch 八臂码值）——证据空洞，登记未决；补齐后 C3 的 sound_present 显式输入可替换为域内查询。
- ⑥ 光标 RGB 表 id9..17 十项字节——探针只钉前 9 组；补钉归取证窗。
- ⑦ kind0x100 两发送体（0xa0013/0xa0015）臂选条件；0xa0010 UnitOrderBasic 回落臂分派条件（R396 勘误一沿留）。
- ⑧ 聚合体 FUN_6f6806d0 点单原语产品接线（IssueInstantPointOrderById 0x6f1e9140 内层·e0309 join）——本刀以闭包显式输入承载，不接运行期。

## 实现范围

- 新件 `crates/war3/src/game_input/order_error.rs`：C1 表＋查询、C2 聚合纯函数（泛型迭代器+闭包）、C3 交付面、C4 映射+五发送体锚、C5 光标 token/RGB 面、址锚常量段。纯核零接线零 UI。
- `crates/war3/src/game_input.rs`：仅一行 `pub mod order_error;`（mouse_event 与 pickup 之间·字母序）。
- 新套件 `crates/war3/tests/order_error_table_e0213.rs`：C1–C5 全部验收向量；期望 217 项数组自 `.local/ctarget-names-ev/keys_6f353620.txt` 机械生成（与模块手抄表对拍）。
- 不做：FUN_6f2735e0 全转录、CGhostImage 全表、确认音两体、运行期键名（照录沿留）。

## 验证结果（实际输出）

- `cargo check -p war3`：Finished dev profile，零警告（18.04s）。
- 定向套件＋同域回归（cargo test --workspace --test order_error_table_e0213 --test game_input_e0094_e0213 --test order_validation_e0261，EXIT=0）：
  - game_input_e0094_e0213：**23 passed; 0 failed**
  - order_error_table_e0213：**12 passed; 0 failed**（T2 全 217 项机械对拍＝模块手抄表 vs keys_6f353620.txt 导出件首跑即过＝转录零错；rustfmt 后复跑仍 12/12）
  - order_validation_e0261：**4 passed; 0 failed**
- 首轮 game_input_e0094_e0213 17 红＝「临时容器写盘 code 5 PermissionDenied」＝TEMP 根写盘环境红（在档配方：TMP/TEMP 重定向 .local/ordererr-w/tmp 后复跑全绿·非回归）。
- rustfmt --edition 2021 三件（order_error.rs／order_error_table_e0213.rs／game_input.rs）全过。
- 全量未跑（多窗口令）。
