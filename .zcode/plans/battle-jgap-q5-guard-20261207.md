# battle-jgap-q5-guard-20261207（JGAP-EV Q5＝AI guard 三体消费，纯消费写码窗）

## 目标

消费 `evidence/summaries/jgap-ev-static.txt` §Q6「FUN_6f892d20 AI guard 三调用体」（JGAP-EV
纯取证窗 R116 交付）——RecycleGuardPosition 真臂落码：0x6f1f2980 全体（门/解析/到 guard 域
串接）＋FUN_6f893810 体（guard 域注册）＋FUN_6f6608c0 体（选区掩码走查，flag=0 支）＋
FUN_6f88e130 体（guard 刷新/中立招募）。语义归属＝AI guard 域高段（0x6f89*）三原语串接。

## 证据 ID / 资源 / REA 依赖（查库先行，命中即引）

- **主证据**：`evidence/summaries/jgap-ev-static.txt` §Q6 全节（91/91 断言；sha256
  `73eda1d1…`，e0231.md 增补登记）；探针 `evidence/parsers/probe_jgap_ev_static.py`。
- **归属档**：`docs/evidence/e0278.md`（面⑥ callee 补体行＋消费入口登记；L121–122、
  L297–303）；`docs/evidence/e0330.md`（AI 域交叉——AI2-W R79 已落码 130 名，
  `ai_natives/**` guard_posts 承载；与本窗引擎侧 guard 域〔玩家对象域 +0x2d4〕分立不混同）。
- **深体 callee 在库证据**：
  - FUN_6f044150＝句柄活性取体（e0269 补记六：`6f037350 解析→[+0x20]==0→返 [+0x54]`；
    产品先例形 `world_runtime/motion_supply.rs:124`；e0257 链遍历 walker 同体）。
  - FUN_6f46f440＝find_ability（e0257 §3.3 快表五槽+链遍历；产品
    `world_runtime/attack_find_ability.rs:215` 全量面＋tick_exec 域 `abilities` BTreeMap
    查重先例）；FUN_6f5c6050(1,0,1,1)＝构造键，**体未逐＝e0253 未决②沿留**
    （e0278 面⑦同况形吞；e0258 §4.1 矿侧取金核同形判读 'Agld'＝矿域语境，本窗键值
    不猜＝显式输入）。
  - FUN_6f6698f0＝单位侧实体查询（e0333 L171 读面：`本单位 ∧ FUN_6f6698f0()==0`
    门上下文；**深体未逐**＝显式输入沿留）。
  - FUN_6f1c3330＝槽→玩家记录（E-0109；产品多处消费）；FUN_6f1d1550＝unit 解析门
    （e0253 契约面，产品 units.rs 既有 handle_arg 同面）。
  - FUN_6f89ea30 / FUN_6f8aa520 / FUN_6f898560 / FUN_6f88ca30 / FUN_6f88cb10 /
    FUN_6f635580＝**深体未入档**（仅 e0278 §Q6 转录在档）＝依赖接口沿留，登记请求承载。
- **本窗补录（零桥 capstone 直读 Game.dll；零 REA job、零 War3.exe、零 attach）**：
  摘要 §Q6 两处截断面补全（诊断脚本 `.local/probe_jgap_q5_tail.py`，读数入 e0278 增补）：
  ① FUN_6f6608c0 flag=0 支尾段（0x6f660919..0x6f66095e）＝**与 flag≠0 支同构镜像，差异
  =`and dword ptr [esi+0x20],0xfffffffd`（清 bit1）＋`call dword ptr [eax+0xc4]`（vt+0xc4）
  ——flag≠0 支为 `or [esi+0x20],2`＋vt+0xc8**；两支均 `ret 4`。
  ② FUN_6f88e130 尾段（0x6f88e1eb..0x6f88e229）＝ebx（FUN_6f46f440 命中）≠0 →
  **edi=0..0xc 十二槽循环**：`0x6f1c3330(edi)` 槽→玩家→`[玩家+0x2d4]` 掩码对≠全 1→
  FUN_6f044150→非 0→`push 1; push eax; call 0x6f635580`（thiscall ecx=unit；
  栈参 (guard,1)）——守卫标记广播面；0x6f88e220 `inc edi`／`cmp edi,0xc`／`jl` 循环界。
- **二进制哈希（班前复核）**：War3.exe `487622df…`／Game.dll `e04d1716…`＝档头一致。

## 台账号位

开工 HEAD=3d048bbc（UANIM-EV4 收班 R141）。初认 R142；班中 R142（HUD-SESSION 187feccc）/R143（TRIGCLEAR-EV2 45c55a44）/
R144（TIMER-ELAPSED-EV f80d4155 提交、f8bea595 自修撞号改号 R144）三窗相继
先落保号，本窗两轮让号实取 **R145**（追加前重读台账末节=144 核定）。

## 未决项（登记，不猜）

1. FUN_6f6698f0 深体（单位侧实体查询）——产品＝显式输入（guard 域单位侧实体记录，
   缺省空）；取证窗沿留。
2. FUN_6f89ea30 / FUN_6f8aa520（guard 注册核）深体——产品＝注册请求记录承载
   （R138 DestroyForce destroy_requested 同形先例）；真注册语义=取证沿留。
3. FUN_6f5c6050 体（键 fourCC 定值）——e0253 未决②沿留；本窗消费键＝显式输入缺省 miss。
4. FUN_6f88cb10 / FUN_6f88ca30 / FUN_6f898560 / FUN_6f635580 深体（guard 刷新/招募/
   广播核）——产品＝调用站记录承载（门序与调用形在档）。
5. vt+0x114 返值 bit0x10 门（FUN_6f88e130 门②）——vt 槽语义未证＝显式输入缺省 0
   （cheat_flags 先例形）。
6. FUN_6f6608c0 的 `[能力+0x3c]≤0` 门／`[能力+0x24/0x28]` 子掩码对／vt+0xc4·0xc8 通知
   槽语义——面级在档（迭代结构全档），槽语义深体＝沿留；产品＝能力链成员旗域承载。

## 实现范围

- `tick_exec/native/units.rs`：RecycleGuardPosition 拒面→真臂（0x6f1f2980 门＋
  FUN_6f892d20 三体串接站级转录）。
- guard 域承载（state.rs/records.rs）：玩家域 guard 链掩码对（[player+0x2d4]）＋
  guard 实体记录＋单位侧实体显式输入域＋注册请求记录。
- 新套件（钉值机械解析自 §Q6 摘要＋本窗补录读数）。
- 同域回归：jass_tick_exec_e0211_e0231、native_coverage_audit_e0211
  （ArmedReject→ArmedOk 分类）、melee_closure_audit_e0269（分类不动＝audit 口径核对）。

## 证据契约（写码前定稿；验收输入/预期机械解析自 §Q6 摘要＋emu E8/E9＋本窗补录）

**引擎行为（asm 直录）**：
1. `0x6f1f2980`（cdecl V）：ECX=[ebp+8] 句柄→FUN_6f1d1550 解析→null 静默 ret（零副作用
   零返回）；命中尾跳 0x6f892d20。
2. `FUN_6f892d20`（thiscall ecx=unit）：call FUN_6f893810→push 0 call FUN_6f6608c0
   （**清旗支**）→尾跳 FUN_6f88e130。
3. `FUN_6f893810`：unit vt+0xec owner 槽→FUN_6f1c3330 槽→玩家→`[玩家+0x2d4]` 掩码对
   {+0,+4}：全 1→esi=0；否则 FUN_6f044150 首取→esi（guard 实体）→FUN_6f6698f0(unit)=ebx
   （单位侧实体）→双齐→FUN_6f89ea30(guard,unit) 注册站→`[ebx+0x34]&[ebx+0x30]`≠全 1→
   FUN_6f044150 首取→非 0→FUN_6f8aa520(第二实体,unit) 注册站。
4. `FUN_6f6608c0`（ecx=unit；栈参 flag）：`[unit+0x1e0]&[unit+0x1dc]` 能力链掩码对；迭代
   （FUN_6f044150）逐成员：`[能力+0x3c]≤0`→**flag≠0：or [能力+0x20],2＋vt+0xc8；flag=0：
   and [能力+0x20],~2＋vt+0xc4**（emu E8：置旗支写后旗=2 位级）；子掩码对
   `[能力+0x28]&[能力+0x24]` 续迭代；ret 4。
5. `FUN_6f88e130`（esi=unit）：null→退；`[unit+0x5c]&0x100`→退；vt+0x114 返值 bit0x10→退；
   owner==0xc∧`[unit+0x248]&4==0`→FUN_6f88ca30 站；ebx=FUN_6f46f440(unit,
   FUN_6f5c6050(1,0,1,1))（键体未逐=显式输入）→ebx≠0→FUN_6f88cb10 站；owner→玩家→
   `[玩家+0x2d4]` 掩码对≠全 1→FUN_6f044150 非零→FUN_6f898560(guard,unit) 站→
   `[unit+0x5c]&4==0`→or 4 置位＋FUN_6f6608c0(unit,1)（置旗支）→早出口；bit4 已置→收尾。
   掩码对==全 1 或 FUN_6f044150=0→eb 支：ebx≠0→十二槽循环（slot 0..0xc：
   FUN_6f1c3330 槽→玩家→掩码对≠全 1→FUN_6f044150 非 0→FUN_6f635580(unit;guard,1)
   广播站）→收尾。

**emu E8/E9 钉值**：E8 置旗支写后旗=2；E9a 守卫域空→FUN_6f89ea30 不调∧FUN_6f6698f0 仍
命中（非 0）；E9b 非空→FUN_6f89ea30(guard,unit) 调＋第二实体门后 FUN_6f8aa520 调。

**产品承载映射**：FUN_6f1d1550/解析门=`units.get`（SetUnitOwner 同面）；vt+0xec=UnitRecord.
owner；FUN_6f1c3330=guard_chains 键（玩家槽）；FUN_6f044150 首取=GuardChainRecord.head
（掩码对+head 显式供给——walker 序内部读数不可见先例）；能力链=UnitRecord.abilities 键集
（集合语义序无关注记）；[能力+0x20]=UnitRecord.ability_flags_20；[能力+0x3c] 门缺省 0=
通过（显式域沿留）；FUN_6f6698f0=unit_side_entities 显式输入缺省 0；FUN_6f5c6050 键=
guard_ability_key 显式输入缺省 miss；vt+0x114 bit0x10=vt114_flag10 显式输入缺省 false；
三注册/刷新/广播站=记录承载（深体沿留，OwnerTransferRecord「只承载不点火」先例形）。

**验收输入/预期（新套件 battle_recycle_guard_e0278）**：T1 null 静默零副作用；T2 链空
（emu E9a）→registration 双 None∧unit_side 注入仍记录；T3 链+unit_side 齐→guard_head:
Some（emu E9b 前半）；T4 子链注入→second_head:Some（emu E9b 后半）；T5 清旗支 flags20
bit1=0；T6 置旗支 flags20 bit1=2（emu E8 位级）；T7 门① 0x100→早退零站；T8 门② vt114→
早退；T9 中立招募站三门位；T10 键命中→ability_hit+refresh_call；T11 链非空→notify 站+
置位+置旗走查早出口（广播支不走）；T12 链空+命中→12 槽广播序；T13 bit4 已置→不置位走
eb 支；T14 全域回归（audit ArmedOk +1）。

## 验证结果

（主目录定向实跑，混合树＝他窗多窗在途；聚焦口径，**全量未跑（多窗口令 2026-12-05）**）

- 新套件 `battle_recycle_guard_e0278` **13/13**：emu E8/E9＋补录钉值机械解析——
  E9a 链空 FUN_6f89ea30 不调∧FUN_6f6698f0 读面分立／E9b 双站（guard_head/second_head）/
  E8 置旗支写后=2 位级／清旗支写后=0（and ~2）／十二槽广播序（slot 0/5/11 过滤空槽）。
- 同域回归：jass_tick_exec_e0211_e0231 **20/20**、melee_e0278 **11/11**（RecycleGuardPosition
  拒面断言按证据翻面退役＝真臂空参静默面）、melee_closure_audit_e0269 **1/1**、
  native_coverage_audit_e0211 **15/15**（ArmedOk=1184/ArmedReject=107＝全表 **1184/107/0/0/0**
  ＝R139 班 1183/108 基上 **+1/−1**＝本刀 RecycleGuardPosition ArmedReject→ArmedOk）。
- evidence_index_format **5/5**（blob 置入工作树实跑后还原＝TRIGCLEAR-EV2 窗同法）。
- `cargo check -p war3` EXIT=0，触及件（units/tick_exec/state/records/两测试件）零警告
  （lib 21 warnings 全在他窗在途区域：menuflow/unit_anim/production 等＝HEAD 既有）。
- 六触及件 rustfmt --edition 2021 clean；CRLF 四件（tick_exec 778/778、state 809/809、
  records 719/719、melee_e0278 484/484）纯行尾恢复；units.rs/新套件 LF（工作树原形）。
- fmt 后复跑三套件全绿（13/20/11）确认行为零漂移。
- `cargo check --all-targets` 因他窗 INPUT-W3 在途件 `game_input/**`（ability_override.rs
  unresolved import 等 4 错）破编译＝非本窗文件零触碰如实登记。
- LNK1104 风暴（全 workspace --no-run 31→6→5→5 名单滚动＝多窗共享 target 链接竞争）→
  转定向 --no-run 预热两轮收敛（1→0）后定向实跑＝按既知配方处置。
- 台账号位史：初认 R142；班中 R142（HUD-SESSION 187feccc）/R143（TRIGCLEAR-EV2
  45c55a44）相继先落保号；TIMER-ELAPSED-EV 窗曾与 TRIGCLEAR 撞号 R143（f80d4155 提交时
  卷掉 TRIGCLEAR 三共享文档增量），其后续提交 f8bea595 自修撞号（TRIGCLEAR R143 恢复、
  自身改号 R144）＝他窗事故他窗自修，本窗零卷入；本窗两轮让号实取 **R145**。

## 提交

- 本窗文件：crates/war3/src/script_runtime/tick_exec/native/units.rs、
  crates/war3/src/script_runtime/tick_exec.rs、crates/war3/src/script_runtime/tick_exec/state.rs、
  crates/war3/src/script_runtime/tick_exec/records.rs、crates/war3/tests/battle_recycle_guard_e0278.rs、
  crates/war3/tests/melee_e0278.rs、docs/evidence/e0278.md、
  .zcode/plans/battle-jgap-q5-guard-20261207.md；共享三件 BLOBFILE
  （docs/EVIDENCE.md／docs/TRACKS.md／.zcode/plans/battle-parity-ledger.md）自 HEAD=f8bea595
  字节构造；提交前 HEAD 复验＝blob 竞速盲区闸沿守。
