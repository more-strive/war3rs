# LOADCHAIN-EV3 装载链沿留续取证窗任务记录（2026-12-10，菜单台账 R173）

## 目标

E-0338 LOADCHAIN-EV2（R168）沿留移交四件中可静态三件零桥清账：①7d 事件准确发出站定谳
（在网络泵 wire 域定位 7d 送达码的实际发出体，与 E-0271 既有证据对合）；②[MM+0x370]
新增子对象身份小项定谳；③CallbackObserver 独有槽 3/7/9 体级转录（与基类 CObserver
槽 2/4/5 已闭面对合）。TLS 动态身份（TEB 槽号/表基/跨线程序）＝运行期面只登记不领。

## 号位与基点

- 台账末节实读：R172 已有落痕（MENU-ORDER-W 节在档、落库 `80fed62d`）→按实读顺延取
  **R173**（任务书预排 R171/R172 在途口径已陈旧，号位行已注明错开）。
- 基准身份：`testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、
  `Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  ——certutil 实跑逐字一致；探针 G0 机械钉同值。

## 证据 ID 与查库依赖（零 REA job、零新 E-ID）

E-0338（G1–G4＋EV2 增补①–④）、`evidence/summaries/e0338ev2-loadchain-ev2.txt`
（S2 会话接口 vt/S3 构造站/S4 键 7d 生态 33 站普查）、E-0271（事实① kind 域/刀二
FUN_6f30b940 域界/增补 门三体）、E-0210（泵 FUN_6f3086a0/六带/fire 终端 FUN_6f30ada0
170 站/增补 FUN_6f3098d0 六段）、E-0219（记录外层格式＋typed 全表
`e0219h-typed-dispatch.txt` 0x1a→6f83e280 [dword]→6f2fdb10／0x1b→6f83e410→6f2fde10、
真档记录序首组 [0x10][0x19][0x1a][0x1b][0x1c]）、E-0335（INPUT-EV2 注册链 0x6f30ed60→
ed20→3119c0＋slot3 thunk 语义/EV3 Q1 走查体）、E-0319（+0x610 latch 语义）、E-0328
（Storm "delete" 标签族）、E-0325 增补七（FUN_6f09cca0 焦点移交）。
在库 raw 复用：`out-20261112151953-e2219e-turnwalk-jrbl.json`（FUN_6f3098d0 20759B 全文，
探针 S1.5 机械复认 case 0x1a 分支文本 `FUN_6f2f6e70(&local_1f8,"CNetEventGameClose",…)`）。

## 定谳范围（三件全落）

1. **①7d 事件准确发出站＝wire 域定谳（未决5 残面闭）**：泵 FUN_6f3098d0 两级分派
   （粗 remap 0x6f30acb4→主跳表 0x6f30acd0 按 slot-1）→case0x1a 臂 0x6f30a399→
   **CNetEventGameClose ctor FUN_6f2f6e70（213B 体级）**＝栈事件 {vt 0x6f9869a4
   （RTTI .?AVCNetEventGameClose@@）, +8=0x4009007d, +0x10=slot, +0x14=读器
   0x6f83e280 [dword] 出参＝kind 域（E-0271 事实① 字节直证）}→ParseError 门→
   日志（fmt 0x6f987f9c）→**fire call FUN_6f30ada0@0x6f2f6f1f**（ecx=玩家记录）；
   E8 唯一 caller=0x6f30a3d5；GameStart ctor FUN_6f2f7a40 同族对合（vt 0x6f9869b0、
   键 0x4009007e、读器 0x6f83e410、唯一 caller 0x6f30a41e）。wire 序列化面＝
   [1a][dword]；0x6f2ef 带两站（FUN_6f2ef940 11 键批扫/FUN_6f2efa10）＝注销面。
2. **②[MM+0x370]＝定谳（未决3 闭）**：＝嵌入式装载请求记录基址（FUN_6f2d8880 载荷
   布局逐域对合）；记录 +0 域＝**属主屏回指针＝MM 本身**（FUN_6f2d8880
   `mov [esi],[ebp+8]`＋case6 臂 `push ecx; add ecx,0x370; call`@0x6f2d8643-4a）；
   **vt[3]＝CMainMenu slot3=0x6f2d2410**（vt 0x6f983c90 RTTI .?AVCMainMenu@@）⇒
   注册 target=MM→fire→跳表 case0x16 臂＝EV2② 到达链 target 侧终局；case0x14 体
   （FUN_6f2cbb40）双注册 {0x40090073→送达码 0x15}＝case0x15 到达源；arm 体
   FUN_6f2d3c80 全转录＋FUN_6f30f960（+0x610 latch 比对→provider 通知尾）；写方带
   三体勘正＝同偏移跨屏复用（Tournament/Clan/OKCancel by-name 子帧柄），MM 域语义
   另立；静态负扫描闭（MM 带 disp32/SIMD 0x370 写站全零）。
3. **③CallbackObserver＝主虚表恰 6 槽勘正＋独有槽体级（闭）**：EV2 S3.8 flat
   「槽6..9」勘正＝邻接三虚表（CallbackObserver 主表 6 槽／CNetObserver vt
   0x6f987010／TSHashTable<CPlayer> vt 0x6f987018，RTTI 逐 COL 钉死）；槽3=
   FUN_6f30fee0（20B 全体逐字节钉＝fn(ecx=event, edx=[this+0x18])）；「槽7」=
   FUN_6f306ba0＝CNetObserver deleting-dtor（"delete" 标签）；「槽9」=FUN_6f30ca60
   ＝TSHashTable dtor（CPlayer TD 名标签）；三体 E8 直调全零。

## 探针读数与哈希

- 探针：`evidence/parsers/probe_e0338ev3_loadchain_ev3.py`（零桥 capstone，脚手架同
  EV2＝probe_e0250e_cells.Img；LF 新件）。
- 摘要：`evidence/summaries/e0338ev3-loadchain-ev3.txt`（807 行），sha256
  `f8cb6cdebafbf60506bd95918a96af94dc5827f70d382dbd02a90c79267e5eda`；**自检
  124 PASS / 0 FAIL**；`--write`→`--check`→`--write`→`--check` 双循环逐字节一致
  （CHECK SAME ×2，同哈希）。
- 中途修正如实记录：S1.3 回调2 检查改 mov/call 双站；S1.5 raw 文本含转义引号改三子串
  复认；S3.1 搜索域改全图（.text 单段漏 .rdata 落位）；S3.2 第二 vt 窗 6B→10B；
  S3.6 尾跳改 je 检查；S3.7 双注册计数改精确站址（体含双分支各一对）；S3.9 写站
  89 86 窗 0x6f2b820e 对齐；0x6f2cbbfb 地址笔误（漏 b）。

## 未决项

- 新增沿留（低优）：FUN_6f852150（provider 通知尾体）／FUN_6f09f000（查柄内层）／
  7d 族其余送达码臂（0x6f2d39xx-4exx）逐体。
- 原样：未决 1/4/6/7/8（EV2 延续）；FUN_6f3098d0 A-F 段余臂粒度＝E-0210 六段表既有面；
  A/B 表 fire 触发语境（泵域既有面）；TLS 动态身份＝运行期面只登记不领（他机通道）。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

- 探针自检双跑同哈希（124/124，CHECK SAME ×2）——实际输出如上。
- `evidence_index_format`：本窗未改 EVIDENCE.md 索引（归收班窗），登记后仍实跑守门
  （`.local/run_test_temp.sh evidence_index_format` 隔离通道，实际输出
  `test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;
  finished in 0.01s`）。
- 行尾守恒：e0338.md/台账（LF 追加）核 i/lf w/lf 不变；tr-glue.md 两处行内替换
  CRLF 11/11 守恒（python 字节级）；探针/摘要/任务记录 LF 新件。
- 本机零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR；零 crates/ 触碰、
  零 dist/.local 出包面、零 e0325/e0231/e0221 系、零 menu_resolution_*、
  零两份 loadchain-accept 任务记录触碰。

## 账目

`docs/evidence/e0338.md` 增补节（LF 追加）＋`evidence/parsers/probe_e0338ev3_loadchain_ev3.py`
＋`evidence/summaries/e0338ev3-loadchain-ev3.txt`＋`docs/tracks/tr-glue.md`（待取证⑧
与前沿行两处，CRLF 行内）＋本台账 R173 节＋本任务记录。EVIDENCE.md/TRACKS.md
不在本窗文件域（索引 token 归收班窗，R168/R170 先例）。
