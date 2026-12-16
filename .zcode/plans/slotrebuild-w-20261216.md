# SLOTREBUILD-W 任务记录（菜单台账 R429·消费落码窗）

- **开工**：2026-12-16；GLM-5.3-Flash；调度基点 50f3a94e；fetch 后 HEAD=086b5b5d（origin/main 同点）＝MENU-BTNSTATES-EV R427 已落库；台账末节（HEAD blob）现读 R427＝首取 **R428**；落位前重 fetch 发现班中他窗推进（71a55df2＝TGA-FULL-W＋MENU-BTNSTATES-W·后者消费 R427 占号 R428 已落库）＝按「先落库保号、后到让号」改取 **R429**。基准哈希双符开工核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`，sha256sum 实跑）。
- **对账**：git grep 6f282b40（loadchain.rs/netglue.rs 注记引用·R200 已落）／6f281aa0（teamsetup.rs 注释「体未取」占位·未消费）／6f282d40（crates/ 零命中＝未消费）→任务面零被他窗消费。近 36h 提交无 SLOTREBUILD/GS 带域写码刀。

## 目标

消费 E-0287 增补 F/G/J/O/R/S/T＋E-0321 消费注记七（均已闭合、码侧零消费）：
1. 新模块 `glue/teamsetup/slot_table.rs`：CNetGlueGameSetup（NGS·[0x6fbe4fe0]）槽带模型
   ＝9B 槽记录带＋中继表/反查表＋旗 byte/容量 byte＋校验不变式＋整带拷贝/重建体
   ＋活跃玩家索引收集器＋REBUILD 主链＋首空闲色查找器。
2. `apply_team_change` 观战回玩家支接首空闲色（替换「保留目标槽自有色」工程承载）。
3. `parse_map_lobby_meta` 初始槽位推导注释按证据对齐（色＝0 基玩家号等）＋删
   「无体级证据＝工程承载」句。
4. 随移支按 e0321 消费注记六定谳现读复核（五字节序/源槽复位五字节＋rec[7]=1/
   观战臂 0x600c+0x64）；旗假支（color/race/handicap 随移）＝该档未闭合维持注记。

## 证据 ID

- **E-0287 增补 F**（R401 SLOT-COLOR-EV）事实㉘–㉛：.w3i 玩家号 0 基（语料三样本）；
  REBUILD 值源链（序言 0x6f282b53 GS+0x44 中继填充＝FUN_6f282d40；活跃支门
  FUN_6f282ae0=[+0x28]&2；活跃支逐槽 {+3/+4/+5/+6/+8}＋尾 FUN_6f286d70；缺省支
  {word 0xff00, dword 0x1600c0c(+4=0x0c/+5=0x0c/+6=0x60), byte 0x64}；尾臂
  [GS+0xc]==2 占槽 1..min(count,2)−1 经 FUN_6f283ca0）；FUN_6f282d40 收集器
  （state∈{0,1} 压缩序·观察者追加 state==5·容量门 [CGameWar3+0x44]=0xc）；
  FUN_6f281b60 色 getter（中继→槽对象 +0x264·==5→0xc）；FUN_6f286d70 反查表写
  （[GS+0x74+color*4]=idx）；FUN_6f281cc0 队（+0x278·min(槽数−1) 钳·观察者支
  FUN_6f282ad0?0xc:0）；FUN_6f281c70 种族（+0x25c &0xBF｜原值 bit6·==5→0x20）；
  FUN_6f281c20 残障（+0x29c float×[0x6f9517b8]→int·==5→100）；FUN_6f281aa0 首空闲色
  （扫反查表 0..11 首个 ==0xc·E8 恰 2 站 {0x6f28196b∈FUN_6f281920, 0x6f283d21∈
  FUN_6f283ca0}）。
- **E-0287 增补 G**（R403 SLOT-LOAD-EV）事实㉜–㊱：三单例分立（[0x6fbe4fe0]=NGS
  0xB4·ctor FUN_6f27ed60·vftable 0x6f975558·工厂 FUN_6f281460；[0x6fbe4fe4]=TGS
  0x58；[0x6fbe4238]=CGameWar3）；GS+0x28 位源链（位0=w3i 0x40 经 0x100000＝
  FUN_6f282ad0 读器·位1=w3i 0x20 经 0x200000＝FUN_6f282ae0 读器·位2=REBUILD
  arg2；写站 0x6f282bae/0x6f282bbe/0x6f282bda·cap=arg1 低字节站 0x6f282bab）；
  NGS ctor 填 +0x44..+0xA3＝24×dword=0xc；CGameWar3+0x44 容量门 0xc（ctor 站
  0x6f1bac42）。
- **E-0287 增补 J**（R407）事实㊺：CTestGameSetup slot3 链式生命周期协议
  （建立→装载准备 DAT_6fb69028=2→7d→7e→7f→偏好旗→清旗·六臂）。
- **E-0287 增补 O**（R420）事实 O1–O6：数据核=CSaveGame（vt 0x6f965c60）；槽记录集
  结构 {+0x3ec flag, +0x3f0 记录数, +0x3f4 记录基址, +0x3fd 容量 byte}；校验体
  FUN_6f2834c0 不变式（count≤cap·占位 rec[2]==2→rec[0]∧rec[3] 恰一非零·占位
  玩家号查重·9B 步进）；两判（分组支=玩家号非零可见站 0x6f299a87/0x6f299a8d·
  标准支=槽状态==2 可见站 0x6f299e5d）；字段表 {+0 玩家号/+2 槽状态/+3 电脑旗/
  +4 队伍/+7 电脑类型/+8 handicap}；旧 7B→9B 补 {+7=1,+8=0x64}·新 8B→9B 补
  +8=0x64；GS 镜像带 +0x18。
- **E-0287 增补 R**（R423）定谳①–⑥：FUN_6f287280=`lea eax,[ecx+0x18]; ret`；
  FUN_6f282df0=`mov eax,[ecx+0x1c]; ret`；FUN_6f281ec0 装载完成体带段（整带拷贝
  FUN_6f286bd0＋散字段三写 {+0xc,+0x10,+0x11}＋观察 team 清遍历·哨兵 0xc 跳过）；
  REBUILD 站段全形（0x6f282b56 [NGS+0x14]=1→收集→相等早退 0x6f282b65→esi==0 支
  三清 {0x6f282b83 带首/0x6f282b8a count/0x6f282b91 base}→esi≠0 支 FUN_6f230010
  →count 写 0x6f282ba3→cap 写 0x6f282bab→旗位三站）；带重建核 FUN_6f230010
  （new_count×9 分配·min(new,old) 保留拷贝·[带+0]=count 写站 0x6f23002c·
  [带+8]=base 写站 0x6f230033）；cap 语义链（FUN_6f2834c0 count≤cap ja）。
- **E-0287 增补 S**（R424）事实 S1–S9：FUN_6f2834c0＝装载+校验薄壳（127B 纯读·
  FUN_6f842fd0 装载驱动单呼＋校验段）；FUN_6f230010 [带+0]=count 写站（勘误候选⑨
  ＝带首 dword 写值=count 非旗）；FUN_6f286bd0 带首三字段全形（[带+0]=count 站
  0x6f286bdd·[带+8]=base 站 0x6f286bfa·[带+4]=count 站 0x6f286c31·逐记录
  movq 8B＋第 9B byte 拷贝）。
- **E-0287 增补 T**（R425）事实 T1–T5：带首 dword 纯读站恰 0＝只写镜像字段裁定；
  FUN_6f2822d0 带全清体（五字段 {+0x18,+0x1c,+0x20,+0x24,+0x29}＋[+0xc]←arg 对局型）；
  FUN_6f282ad0=位0 薄壳 7B；FUN_6f282ae0=位1 读器；站 0x6f2872cd cap==1 读站。
- **E-0287 增补 U**（R426）事实 U1–U6：GS=NGS 同对象（[0x6fbe4fe0]）；带实例三
  （数据核 +0x3ec／NGS+0x18／栈装载集）；REBUILD 三 caller 全 NGS。
- **E-0321 消费注记六**（R397 队伍申请链定谳）：FUN_6f286670 双路（自定义势力
  FUN_6f282ad0=[+0x28]&1＝槽位重派；FUN_6f281df0 环绕扫目标；FUN_6f282ea0 移槽
  五字节随移 {player_id,download,slot_status,is_computer,ai_difficulty}·旗真
  ⇒color/race/handicap 不随移；源槽复位 Open dword 0xff00＋rec[7]=1·
  team/color/race/handicap 全程不动；FUN_6f281920 观战两臂 0xc 化 word 0x600c＋
  0x64；固定槽门 FUN_6f281ba0）；旗假支（color/race/handicap 随移·∧FUN_6f282b20
  真〔[+0x0c]==0〕）＝沿留②未闭合维持注记。
- **E-0321 消费注记七**（R401）：FUN_6f281aa0 派色体定谳＝引擎观战回玩家色＝
  首空闲色 ≠ 产品承载「保留目标槽自有色」＝本窗替换依据；初始槽色真源＝
  槽对象 +0x264＝0 基玩家号＝`parse_map_lobby_meta` color: pnum.min(11) 正确·
  pnum−1 否决。

## 资源/REA 依赖

- 零 REA job、零新 raw、零新 E-ID、零探针（红线：本窗零取证）。
- 验收向量（只读消费）＝`evidence/summaries/slotcolor-w3i-pnum.txt`（三样本
  fields_a[0] 0 域值钉）＋`probe_slotload_ev{,2,3,4}.py`／`probe_prefs_*_ev.py`
  摘要既档读数。
- 语料三样本（DotA v6.83d／(4)LostTemple／(8)Battleground）按既有套件门处理：
  缺语料即 skip，不伪造。

## 证据契约（写码前钉死；输入→预期）

- **C-1 校验不变式**（O2/R 定谳⑤）：输入 9B 带＋cap；预期＝count≤cap 为假→拒；
  占位（rec[2]==2）记录 rec[0] 与 rec[3] 恰一非零为假→拒；两条占位记录玩家号相同
  →拒；全过→过。
- **C-2 整带拷贝**（R 定谳④/S9）：dst 带 count/base 换 src，逐记录 9B 全拷贝；
  min(new,old) 保留语义＝重建后前 min(new,old) 条记录保留旧值（FUN_6f230010）。
- **C-3 收集器**（F 事实㉙）：输入 12 槽 state 数组＋观察者开关；预期＝state∈{0,1}
  压缩序（i 升幂）；state==5 仅在开关真时追加在尾；输出条数 ≤12（容量门 0xc）。
- **C-4 REBUILD 主链**（F ㉙/R 定谳③）：活跃数与现 count 相等→早退零变化；
  活跃数 0→带三清；否则重建带→count=活跃数→cap=arg1→flags 位0←w3i 旗 0x40/
  位1←w3i 旗 0x20/位2←arg2；活跃槽 rec={+3 电脑旗,+4 队,+5 色,+6 种族,+8 残障}
  ＋reverse[色]=槽序；非活跃槽＝缺省支常量 {pid=0,dl=0xff,team=0x0c,color=0x0c,
  race=0x60,ai=1,handicap=100}（rec[2]/rec[3] 缺省支写站证据未记＝按 0 承载·
  登记沿留）。
- **C-5 四 getter 域映射**（F 事实㉚）：色＝中继[idx]→玩家索引→槽对象 +0x264
  （槽对象 state==5→0xc·中继值 ≥0xc→0）；队＝+0x278 min(槽数−1) 钳（观察者态
  ＝flags 位0?0xc:0）；种族＝+0x25c：`race&0xBF | (race&0x40)`（==5→0x20）；
  残障＝+0x29c float×100.0f→int（==5→100；[0x6f9517b8] 位型未在档＝按写面
  E-0266 事实㉕ ×0.01 逆运算候选承载·登记沿留）。
- **C-6 首空闲色**（F 事实㉛）：输入反查表 12 dword；预期＝扫 0..11 首个 ==0xc
  返回其索引（红 0 起扫）；全占用→None。
- **C-7 观战回玩家派色**（E-0321 注记七）：apply_team_change 中源槽 team==0xc
  →目标槽 color=find_first_free_color(reverse_from_slots)；非观战回玩家支不变
  （旗真 ⇒目标槽继承自有 color/race/handicap）。
- **C-8 初始槽位推导注释对齐**（F 事实㉘㉙/注记七）：色=pnum.min(11)＝0 基玩家号
  直写（pnum−1 否决）；w3i fields_a[0]=0 域；残障初值 100＝缺省支 byte 0x64 对合；
  种族位码映射不变（3→8/4→4 勘正维持）。

## 验收输入/预期（新套件 tests/gamesetup_slot_table_e0287.rs）

- T1 校验不变式四支（好带过/count>cap 拒/占位双零拒/玩家号重拒）。
- T2 整带拷贝＋min 保留（构造 old 3 条/new 5 条→前 3 条保留旧值）。
- T3 收集器（{0,1,5,0,1,2,...} 混合态→压缩序钉值；观察者开关两支）。
- T4 REBUILD 主链（早退/清零/重建＋旗位三源＋缺省支常量钉值）。
- T5 四 getter 域映射（色/队钳/种族锁位/残障换算·观察者态三支）。
- T6 首空闲色（空表→0；占用 {0,1}→2；全满→None）。
- T7 apply_team_change 观战回玩家支（源 team==0xc→目标槽 color=首空闲色；
  非观战支零漂移＝既有 lan_startgate T4 语义维持）。
- T8 w3i 语料三样本（DotA/LostTemple/Battleground fields_a[0] 钉值；缺语料 skip）。

## 未决项（登记，不写猜测回退）

- U-1：REBUILD 缺省支 rec[2]/rec[3] 写站证据未记（增补 F 只记 {0xff00, 0x1600c0c,
  0x64} 三段）＝落码按 0（Open/人）承载，登记沿留。
- U-2：FUN_6f281c20 残障读换算常数 [0x6f9517b8] 位型未在档＝按写面 ×0.01 逆运算
  100.0f 候选承载（E-0266 事实㉕ 写面 ×0.01 对合），登记沿留。
- U-3：FUN_6f281ba0（活跃支 +3 电脑旗 getter）域源未在档＝落码以槽对象域显式输入
  （type==2→电脑）承载，登记沿留。
- U-4：E-0321 注记六沿留②（旗假支 color/race/handicap 随移）维持注记不承载
  （该档未闭合）。
- U-5：E-0321 注记六沿留①（[+0x28] 位0/位1 分立建模）维持——产品以 w3i 0x40
  同源供两位。
- U-6：REBUILD 活跃支 rec[0]/rec[1]/rec[2]/rec[7] 写站证据未记（活跃支只记
  {+3,+4,+5,+6,+8}）＝活跃槽四域按缺省支常量+占用语义（rec[2]=2）承载，登记沿留。
- U-7：反查表在移槽/观战臂处的运行期维护（FUN_6f286030 双维护在档；移槽路径
  维护未取证）＝apply_team_change 的反查表从 slots 现算快照（活跃占用槽色→槽序，
  其余 0xc＝REBUILD 缺省支语义），登记沿留。
- U-8：⑤ 行可见性两判（O3）与 CTestGameSetup slot3 链（J ㊺）＝选做，产品有
  现成宿主才接，无宿主只登记。

## 实现范围

- crates/war3/src/glue/teamsetup/slot_table.rs（新）
- crates/war3/src/glue/teamsetup.rs（mod 声明＋apply_team_change 观战回玩家支）
- crates/war3/src/glue/mapinfo.rs（parse_map_lobby_meta 注释对齐＋删工程承载句）
- crates/war3/tests/gamesetup_slot_table_e0287.rs（新）
- 消费方接线：apply_team_change 签名未变（反查表内部从 slots 现算快照·U-7）＝
  popup.rs/host_session.rs/lan_startgate T4 三处调用点零改动。

## 验证结果（实际输出）

- 新套件 `cargo test --workspace --test gamesetup_slot_table_e0287`＝
  **9 passed; 0 failed**（T1 校验不变式/T2 拷贝+min 保留/T3 收集器/T4 REBUILD
  主链四场景〔位1 活跃支/缺省支/早退/清零/旗位/尾臂〕/T5 四 getter/T6 首空闲色/
  T7 观战回玩家派色/T8 真语料 DotA v6.83d/T9 布局锚）。
- 同域回归五套件＝lan_startgate_e0338 **4/0**＋menu_chatroom_teamsetup_e0321
  **6/0**＋menu_lobby_dropdown_e0321 **4/0**＋menu_teamcolor_geom_e0287 **6/0**＋
  slot55_band_chain_e0287e **7/0**＝27/0。
- glue::teamsetup 内嵌（`cargo test --workspace --lib glue::teamsetup`）＝
  **10 passed; 0 failed**（1174 filtered out）。
- `cargo check -p war3`／`cargo check -p war3 --all-targets`＝绿；本窗触面
  （teamsetup.rs/slot_table.rs/mapinfo.rs/gamesetup_slot_table_e0287.rs）零
  warning（余 warning 均在他窗在途件 drawpass.rs/opttabs.rs/focus4_tests.rs 等·
  零触碰）。
- rustfmt 四触面单文件 `--edition 2021` 跑通，格式后套件复跑 9/9 维持。
- 语料门：DotA v6.83d 在 testdata（T8 实跑钉值）；(4)LostTemple／(8)Battleground
  不在本机 testdata＝skip 形保留不伪造。
- **全量未跑〔多窗口令〕**。
- 自检红三轮三笔（全自身缺陷）：①格式串花括号 `{0,1}` 未转义（assert 消息
  `{{}}` 转义坑再证）；②`SlotPlayerState::default` state=0 撞收集判据（0=活跃）
  ＝空槽承载改 state=2（手写 Default）；③校验断言对象错置＝REBUILD 活跃支产物
  经 `FUN_6f2834c0` 校验段为拒形（活跃人类槽 rec[0]=0）→校验段属装载会话路径
  （S2 caller 全谱）裁定伴生，断言改缺省支带。

## 收尾账目

- docs/evidence/e0287.md 消费注记六（BLOBFILE 自 086b5b5d HEAD blob 纯 LF 尾追加·
  显式 --base 086b5b5d）
- docs/evidence/e0321.md 消费注记九（同口径）
- .zcode/plans/menu-parity-ledger.md R429 节（同口径）
- docs/tracks/tr-prefs.md 前沿行 R429 置顶 1:1 替换（11 行守恒·同口径）
- 源码四件＋任务记录（见实现范围）
- 工作件留 .local/slotrebuild-w/（blob 构造脚本/replace_t4.py）不入仓
- 选做⑤ 未落码：O3 两判（teamsetup_ui 无行级显隐门挂点）／J ㊺ CTestGameSetup
  链（产品无生命周期宿主）＝登记不落码（消费注记六「登记不落码两件」）。
