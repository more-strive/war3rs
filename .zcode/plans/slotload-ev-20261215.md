# 任务记录：SLOT-LOAD-EV CGameState 槽对象域装载写方取证窗（menu 台账 R403·R402 沿留①②③⑤消费·纯取证零码·零 REA job 桥冷零桥）

日期：2026-12-15　模型：GLM-5.3-Flash　窗口身份：war3rs 主目录（main）取证窗

## 目标

消费 menu 台账 R402 节（5c9fc1ff·SLOT-COLOR-EV）「沿留移交（R403 起）」五项：①CGameState 槽对象域 w3i 装载写方（+0x264/+0x278/+0x25c/+0x29c 逐域站·FUN_6f1ca1e0 第一段哈希 [0x6fbb82bc] 装载链）②GS+0x28 byte 位0/位1 写站（R397 沿留① 同域）③[CGameWar3+0x54] 计数装载站（16/24 界注）④标准图 Open 槽行显示色⑤会话建立请求链槽表传播段（FUN_6f283540/FUN_6f2833f0→FUN_6f282510）＋R392 沿留①④照录。

## 开工核与前窗现态

- 前窗 sess_52c6c522（SLOT-COLOR-EV）ReadSession＝idle（06:44 后无活动）＝已收班接棒零冲突；本地列表另见同批 LIST-PUMP2-EV（sess_5b7c64bc）。
- git fetch 后 HEAD＝66b1984c；5c9fc1ff 为祖先可见。盘面 M 件（battle/worldrender 台账·e0223/e0317/e0333/tr-battle/session_hud.rs/windowed.rs/stations.rs/battle_hud_e0333.rs）＋未跟踪 game-client-resource-frames＝他窗在途，零触碰零卷入。
- 班中 HEAD 前移两次（75072712 game_client fix／0f3fee38 EDGE-PUMP2-EV battle R390）＝零交集；落库前以落位前一刻 HEAD blob 重造共享档＋显式 --base。
- 基准哈希动前核验：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a` 双符。

## 证据 ID 与查库

- 查库命中引用（不重证）：e0287 增补 F 事实㉘–㉛（R402 色域链/REBUILD/FUN_6f286d70/派色体）、e0223 EV99 事实①（FUN_6f1ca1e0 双段/16 槽容器/DAT_6fbe4238）、e0223 事实⑥（+0x29c=CModelFrame UV 域＝域外排除）、E-0109（GS ctor 字段面/9B 表/FUN_6f281ec0 转录）、E-0250 增补二十七/二十八（FUN_6f1ca1e0 1265B/callers/FUN_6f23dd90/FUN_6f1c1020 死壳族/FUN_6f280340）、E-0266（FUN_6f282510 apply）、e0321②（9B 记录 setter/显隐矩阵）、e0321 消费注记六七（R397 换队链/R402 派色体）、e0287 事实㉓（行创建色 FUN_6f0a9390）。
- 空洞（本窗零桥补齐）：三单例分立归属、GS+0x28 写站族与位源布线、+0x29c 写站、计数域 16/24、Open 行显示域、FUN_6f2833f0 真体与请求链 caller 谱。

## 语料/REA 依赖

- REA：零 job（桥冷＝零桥 capstone 通道）；普查复用 `probe_e0250e_bodies.py --fieldscan/--dump`（R401 权威口径）＋自写字节级 E8/E9/dword 普查（并入探针）。
- 语料：零（本窗纯引擎静态面）。

## 定谳（详见 docs/evidence/e0287.md 增补 G 事实㉜–㊱／docs/evidence/e0321.md 消费注记八）

1. **事实㉜ 三单例分立**：[0x6fbe4238]=CGameWar3 大对象；[0x6fbe4fe0]=CNetGlueGameSetup（0xB4·RTTI `.?AVCNetGlueGameSetup@@`·ctor FUN_6f27ed60·装载器 FUN_6f281460·REBUILD this＝9B 表/+0x28 旗/中继 +0x44/反查 +0x74 宿主）；[0x6fbe4fe4]=TEAMGAMESETUP（0x58·ctor FUN_6f27ee20·装载器 FUN_6f281520·+0x54 槽计数）。R402「GS/CGameState」混名勘正候选（VA 事实维持）。
2. **事实㉝ 面②**：GS+0x28 写站族＝REBUILD 三站（清零＋or 位0/位1/位2）＋FUN_6f281ec0 word 两站（GS+0x28←param+0x10／GS+0x29←param+0x11）＋FUN_6f282510 word 站 0x6f2827d1；位源链＝FUN_6f1c60a0 站 0x6f1c61ec `[session+0x38] |= ((w3i_flags&0x20)<<2|&0x40)<<14` → FUN_6f281be0(&0x100000)/FUN_6f281c00(&0x200000) → **位0=w3i 旗 0x40／位1=w3i 旗 0x20／位2=REBUILD arg2**（R402 沿留② 假设坐实·R397 沿留① 分立建模解锁）。
3. **事实㉞ 面③**：[CGameWar3+0x54] 唯一写站＝ctor 0x6f1bac63=0x10（全 .text 零 0x18 写站）；「24」＝CNetGlueGameSetup ctor 24×0xc 填充（+0x44..+0xA3＝中继 12+反查 12 合域·e0109 值对合·偏移基勘正候选）；容量门 [CGameWar3+0x44]=0xc（ctor 0x6f1bac42；重置清零→REBUILD 收集门之间重建站未定位＝沿留微项）；TGS+0x54 装载站＝FUN_6f282330←FUN_6f281520；CGameWar3+0x48＝FUN_6f282fc0←req[0x9c]。
4. **事实㉟ 面①**：+0x29c 唯一活写站＝FUN_6f2387b0 0x6f2389ba（E8 callers 恰＝e0223 两构造点）；+0x264/+0x278/+0x25c 写方域谱齐；死码五件三通道零（6f1cd4e0/6f1cd500/6f1c8690/6f286fc0/6f1cc050）；FUN_6f1cc390 唯一 caller 0x6f1c813b∈FUN_6f1c7fe0；装载链闭合（'ylp+' 哈希查 [0x6fbb82bc]→FUN_6f24d110 [player+0x30]=bl→+0x264=i→team map→type0..7→handicap 回调 *(player+0x298)）；CPlayerWar3 vftable slot15=FUN_6f249400／slot30=FUN_6f2491f0。
5. **事实㊱ 面⑤**：FUN_6f2833f0＝尾跳 thunk→0x6f842600 验证体（req+0x9c∈[1,16] 门→out+0xb0/+0xb4）；FUN_6f283540＝0xa4 请求记录装配器（+0x9c=[ebp+0x14]·0x10|0x400000 旗时覆写 0xc 观察者哨兵）；FUN_6f283320＝入口薄壳 22 站 14 容器；FUN_6f283540 三 caller＝FUN_6f281330（开局面主链八连）/FUN_6f283320/FUN_6f2c3160。
6. **面④（e0321 消费注记八）**：FUN_6f29cfe0＝行名＋五控件显隐门（show_all=[GS+0x28]&2∨[GS+0xc]；槽型∈[2,4]∪{−1} 才显）＋**体零专属色写**＝Open 槽行无色显示（rec[5]≥0xc Color setter 跳过·行文本色＝行创建缺省 e0287 事实㉓）；槽型映射 FUN_6f28d390={0 Open/1 Closed/2..4 电脑/−1 人类}；产品 Open 行若绘色块＝确定性差异（消费窗检查项）。
7. R392 沿留①（报障①确切点击序列＝运行期面）与沿留④（三支→串绑定转录读法）照录核＝登记维持零改。

## 未决项（沿留移交 R404 起）

①CGameWar3+0x44 容量门 0xc 重建站（reset 清零→REBUILD 收集门之间静态未见）②FUN_6f282510 word 站 0x6f2827d1 的 [ebp−0xc4] 值源③FUN_6f283320 22 站逐容器游戏类型名④FUN_6f1c7fe0 业务名⑤e0109 GS ctor 偏移基勘正笔回写（归其域窗）⑥R392 沿留①④原样照录。

## 实现范围

纯取证零行为码：探针一件入仓（evidence/parsers/probe_slotload_ev.py）＋摘要一件（evidence/summaries/slotload-ev.txt）＋四共享档增量（e0287 增补 G／e0321 消费注记八／menu 台账 R403 节／tr-glue 前沿行 R403）＋本任务记录。取证工作件（fieldscan 三普查＋dump 16 件）留盘 .local/slotload-ev/ 不入仓。

## 验证结果

- 探针 `probe_slotload_ev.py`：首跑 34/60；自检红 26 笔全自身钉值缺陷（disp8/disp32 编码形混钉／jmp rel32 手算／站址差一／读长含 ret／「死码」预判被 E8 普查推翻＝FUN_6f1cc390 转 live），修正后 **57/57 PASS**；`--write` 后 `--check` 双跑同哈希 sha256 `c61317e6af156bf9cb4d4f2f9cbaa034f2e7b3bdf4cbc91203ee9995ab69b128`。
- 基准哈希：War3.exe/Game.dll 动前核验双符。
- 纯取证零 crates（cargo 门不适用）；全量未跑〔多窗口令〕。
