# 任务记录：BATTLE-CARRY7-EV（2026-12-18·battle 台账 R539·纯取证零码）

## 目标

R537 沿留移交①「ctor callee 四名 own-body」闭合＝0x6f055c90（CCompAI ctor 头站 0x6f8969fc＋[edi+0x14]
子对象站 0x6f896a1f 双 call callee）复钉对账＋0x6f3ca890（[edi+0xa8] 子对象 ctor）/0x6f896860
（[edi+0x10c]）/0x6f51a500（[edi+0x250]）三空洞体全转录。AI 域窗按需件域内自取（沿 CARRY6 先例）。

## 对账与取号

- 开工 fetch：HEAD=e5329cc3（=调度基点）＝台账真身末节现读 R537 零占＝初取 R538。
- 班中基点前移 e5329cc3→166f8e5a（TERRAIN-CLIFF-DECOR 追记）→7726bc88（RENDER-SDB2-EV＝render R198）；
  其中 **BATTLE-GUARDREF-W（battle 写码窗）先落库保号 R538**＝消费 R529⑤（guard.rs 承载精化＋净效果面处置）。
- 本窗面消费核＝R538 沿留④「R537 沿留①–⑧承原样」明言＝**零消费**，让号改取 **R539**（现读零占）。

## 证据 ID 与查库先行

- 消费既档：E-0278（R537 ctor own-body 站表/extent 沿留源）；join 面＝E-0017（CObserver 0x6f95651c 6 槽·
  事实A 23B 全字节）、E-0021 增补/E-0106/E-0055（CObserver ctor 记法）、e0164（0xC B 对象）、e0213:663
  （caller 侧基构造 join）、e0340:62（FUN_6f4747f0 ability 域四宿主）、e0134 增补 AUDIO-EV22（[0x6fbb81d4]
  零填充尾区 float 槽）、e0245（0.0f 裁定）、e0257:90（FloatMini 同形既档）、e0223ev86 摘要（0x6f3cb7c0
  轨迹在册）。
- 查库勘正＝0x6f055c90 两形（裸 hex＋下划线异形）全库检索在册多面＝R537「ctor callee 四名 own-body 全库
  零在档」对本名＝**单名检索假阴性**（勘正登记·历史节不回改本节正引）；0x6f3ca890/0x6f896860/0x6f51a500
  两形零在档＝空洞成立。
- 零新 REA job／零新 E-ID／零 War3.exe 启动/attach／零运行期探针／零视觉判读／零 unicorn/执行台。

## 资源依赖

- Game.dll sha256 e04d1716…0c3a（动前实跑一致，探针 P0 断言）。
- capstone（零桥）＋PE 直读（va2off 全节表）。

## 实现范围（纯取证零码）

- 探针 evidence/parsers/probe_battle_carry7_ev.py 70/70 SELF-CHECK PASS：
  - S1 CObserver ctor 0x6f055c90 复钉 [0x6f055c90,0x6f055ca7) 23B/5 条＝真字节裁定 e0017「23B 全字节
    ret 0」正确；E-0021 增补/E-0106「体 12B」记法勘误候选＝对象尺寸 0xC 混淆；RTTI '.?AVCObserver@@'；
    caller E8 恰 319/E9 0/dword 0；CCompAI 双站在册。
  - S2 0x6f3ca890 [0x6f3ca890,0x6f3ca948) 184B/28 条＝8 组 12B 槽组数组 ctor {[ecx]=8；组 i
    {+4+12i=−1,+8+12i=−1,+0xc+12i=0}；组 0 c 位冗余双写 0x6f3ca898/0x6f3ca8ad；体序组 0 {b,b+4,b+8}／
    组 i≥1 {b+4,b,b+8}}；无 vt 写＝纯数据对象；caller E8 恰 3＝{0x6f3cb7fe∈0x6f3cb7c0, 0x6f474ee3∈
    FUN_6f4747f0(e0340:62 既档), 0x6f896b4d∈CCompAI ctor}＝宿主 extent 区间包含核验三站全过。
  - S3 0x6f896860 [0x6f896860,0x6f8968e1) 129B/27 条＝**FloatMini[8] 数组 ctor**（[ecx]=8＋8 组
    {vt=0x6f96fd80, 值=[0x6fbb81d4]}；mov eax,ecx 体尾异位）；RTTI '.?AVFloatMini@@'；[0x6fbb81d4]
    .data 零填充尾区文件无字节＝加载值 0.0f；caller E8 恰 1＝CCompAI ctor 站 0x6f896b58＝单挂载点。
  - S4 0x6f51a500 [0x6f51a500,0x6f51a58e) 142B/22 条＝6 组同 schema（同族模板两实例·组 0 c 位冗余双写
    0x6f51a508/0x6f51a51d）；caller E8 恰 2＝{0x6f51b3fe∈0x6f51b3c0(全库零在档新登记宿主), 0x6f896d3c∈
    CCompAI ctor}＝宿主核验全过。
  - S5 CCompAI ctor 站位语境复钉（5 call 站＋4 lea 站 0x6f896a01/+0x14、0x6f896b47/+0xa8、0x6f896b52/
    +0x10c、0x6f896c81/+0x250）＋布局紧邻互证三断言（0xa8+0x64==0x10c；0x10c+0x44==0x150；0x250+0x4c==
    0x29c＝CAgentPtr 组清零域 +0x2a0 前沿）＝CCompAI 子对象装配图封闭。
- 定谳登记：e0278.md 注记（R539）＋台账 R539 节＋tr-battle 前沿行 R539 置顶。

## 未决项（沿留移交 R540 起）

- R538 沿留①②③⑤承原样（可选旗 bit1 运行期真供给/CAbility+0x20 bit1 语义名/订单记录 {+0x24,+0x28}
  语义分层/R529 沿留②归档面）。
- R537 沿留②–⑧承原样（[ecx+0x24]/[ecx+0x28] 偏移对象域归属〔CAgent 层〕/FUN_6f8a4580 体级/FUN_6f675d20
  体级/FUN_6f5f2f40 caller 面/FUN_6f633860 体级/FUN_6f677ef0 余六 caller 宿主/链关支 ai=0 可达性〔运行期面
  禁自取〕）。
- 新增按需＝SUB1/SUB3 槽组数组 {−1,−1,0} 12B 槽语义（+0xa8/+0x250 子对象组域归属·形状已钉）；
  0x6f51b3c0/0x6f3cb7c0 两宿主业务名。
- 无可独立落码面＝不挂新「可写刀」（四体均为初始化器·消费接口已登记）。

## 验证结果

- probe_battle_carry7_ev.py：首跑 66/70（自检红四）→ 二跑 67/70（红三）→ 三跑 68/70（红二）→ 终跑
  **70/70 PASS**；自检红九笔全为断言侧笔误、机器读数为准修正（槽组写序两形/0xffffffff 无符号读数/
  FloatMini 步长 15B/capstone 位移 <10 十进制裸形/[0x6fbb81d4] 零填充尾区 None 恰既档事实）。
- 摘要 evidence/summaries/battle-carry7-ev.txt 8500B 纯 LF＝--write 双跑＋--check 复跑同哈希
  sha256 bad9247b8156df94059fcf04340b46fa802a02af7b48c6f9744357caa57c88e3（--check SAME）。
- 纯取证零码＝cargo 门不适用（crates/ 零触碰）＝evidence_index_format 不适用（EVIDENCE.md/TRACKS.md
  索引 token 零触碰）。
- **全量未跑（多窗口令）**。
