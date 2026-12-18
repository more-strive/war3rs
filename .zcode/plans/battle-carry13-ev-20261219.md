# BATTLE-CARRY13-EV 任务记录（2026-12-19·battle 台账 R550·死窗接替消化窗）

## 世系注记（节头）

- 本窗＝接棒消化窗（BATTLE-CARRY13-EV·GLM-5.3-Flash·调度派工）。前身窗＝sess_8e4a4826-307f-4277-9a7f-dd35ab30c63f（BATTLE-CARRY12-EV 续棒一）＝任务书判死（停滞 ~15 分·R550 未落库），本窗开工 ReadSession 现态＝**needs_attention·runtime_command_160 待批卡挂起**（追加⑦形态·非卸出；未 InterruptSession 不代批）＝其留盘稿按死窗留盘件消化规程收编（核验三件全过后落库），落库后 SendToSession 核转通知（零触碰收班令·挂起窗可消化回执·追加⑨先例）。
- 前身窗世系＝开工基点 75604c3f8→R549 落库 39f921a8e（05:33 msg.txt/build_blobs12.py 在档）→续棒一稿 05:56-05:57（probe/summary/b-blob 三组落盘未提交）→挂起待批·稿由本窗消化。件名沿用死窗 carry12b 谱（probe_battle_carry12b_ev.py/battle-carry12b-ev.txt），台账 R550 节尾追加消化注记行注明口径。

## 目标与身份

- 任务书面＝battle 台账 R549 节沿留移交（R550 起）②③主面：②新登记宿主 own-body 三件（FUN_6f4763f0 344B/126／FUN_6f480c70 364B/143／FUN_6f480a00 624B/194·体级全转录＋COL→RTTI 类归属）＋③H2 [0x6fbf185c] 计数器槽域语义＋imm 场 0x6f89138a 宿主指令语境（AI 域·机器钉）。①H1 census callee 族余力按需。
- 本窗＝纯取证零码；接替消化＝死窗稿已完成本任务面（含超出任务书的 COL 路径关闭与 e0330:110 IsTowered 语义机制 join）＝按完成稿消化收编，未重做未重证。

## 开工对账与取号

- fetch 后 origin/main==HEAD==802aad909（调度基点同值·零前移）＝台账末节现读 R549 零占取 R550（沿死窗稿取号）＝R550 撞号 pickaxe（git log --all -S '## R550' 台账）全库零命中。
- 死窗留盘件归属判定：probe_battle_carry12b_ev.py（557 行）/battle-carry12b-ev.txt（3862B）/三 b-blob（ledgerb/e0278b/trbattleb·05:57 落盘）＝死窗 R550 完成稿；盘面三共享档 M 态＝**死窗 BLOBFILE 陈旧基伪影**（工作树归一后对 75604c3f8 blob 逐字节恒等实证＝非 R550 在途内容）＝落库后 checkout restore 归位。
- 他窗在途件（probe_render_sdbhost12_ev.py/render-sdbhost12-ev.txt·render 域）零触碰零卷入。
- Game.dll sha256 e04d1716…0c3a（探针 P0 断言动前实跑一致）。

## 核验三件（消化闸门·全过）

1. probe_battle_carry12b_ev.py --check 复跑＝54/54 SELF-CHECK ALL PASS EXIT=0；--write 双跑同哈希 sha256 6379eb1010c6f63b33747a1a45edcfc5afe9700c31f7618b40723c6b225215bc（摘要确定性重生成·与盘面件逐字节恒等·3862B 纯 LF）。
2. 三共享档 b-blob 对接棒窗开工基点 HEAD=802aad909 逐件核验＝ledgerb/e0278b **纯前缀追加**（4822B/7207B）＋trbattleb **前沿行 R550 置顶 1:1 前插**（355→356 行·未触区字节恒等〔builder 断言内置〕）＝b-blob 构建基 a6d8bb207→现 HEAD 间两笔（3ca2cbb84 menu/a6d8bb207 render）对 battle 域三档零触碰＝纯前缀关系仍成立。
3. 台账面零冲突＝R549 现顶零占·builder 撞号拒绝/CR 守恒/重复追加拒绝断言全内置。
- 查库复核（本窗独立跑）＝K1/K2 两址全库检索（docs/evidence/＋evidence/summaries/）空洞成立（仅 e0340 R549 谱系语境行）＋K3 0x6f480a00＝e0340 L635 逐句既档在档（624B/35blk＋尾链 {6f47e510,6f480c70,6f65daa0,6f476cc0}）＝引用即闭不重证成立。

## 证据 ID 与资源/REA 依赖

- 消费既档：e0278（R545..R549 全谱）＋e0340 L635（K3 逐句＋尾链＋[+0x24c] 攻击记录域）/增补十五①（0x6f47/0x6f48 attack 订单域）＋e0330:110（IsTowered 1200.0 计数>=2 业务语义）＋e0330-ai-natives-static A079 行（IsTowered (Hunit;)B reg=0x6f8933e7 fn=0x6f8912e0）＋e0223ev86（FUN_6f475eb0 fp=0x194 域既档函数）＋e0211/e0221（注册 worker 三参形）＋e0278:1551（[0x6fbf1854] AI VM 当前线程槽邻域）＋ev26（K3 extent 尾端同域 join）。
- 零 REA job；零桥 capstone＋PE 直读（probe_battle_carry12b_ev.py 557 行·builder build_probe12b.py 自 recon2/recon3_out.txt 机械产出）。

## 实现范围（收编定谳摘要·零行为代码）

- **②K1 FUN_6f4763f0 own-body [0x6f4763f0,0x6f476548) 344B/126 条**（rets {0x6f476545 ret 8}·尾 cc×8·census E8 恰 2 {0x6f47655c∈FUN_6f476550 40B/18 新登记宿主·0x6f4765c4∈FUN_6f476580 98B/41 新登记宿主}·dword 0＝非虚槽）＋**K2 FUN_6f480c70 own-body [0x6f480c70,0x6f480ddc) 364B/143 条**（rets 四站 ret 4·calls {0x6f47ff50×2＝H1/0x6f667470 目标类型核/0x6f206680×2 选择锚绑定 既档 join}·census E8 恰 2 {0x6f47639f∈FUN_6f475eb0 1340B e0223 既档函数/0x6f480c26∈K3}·∈e0340 L635 攻击订单尾链机器坐实）＋**K3 FUN_6f480a00＝e0340 L635 逐句既档引用即闭复钉**（extent 尾端 0x6f480c70 seamless＝ev26 同域 join·census E8 恰 1 {0x6f47d062}）。
- **COL→RTTI 类归属走查路径关闭＝K1/K2/K3/H1 四址全节 dword 全零＝非虚槽函数**（域语境命名维持 0x6f47/0x6f48 attack 订单域·攻击记录域『类未定谳维持』）。
- **③0x6fbf185c 槽域语义定谳＝IsTowered 塔计数槽**＝全节 dword 恰 3＝三站全谱 {inc@0x6f88dc3a（H2 回调命中臂·R549 既钉）/mov 0@0x6f891365（IsTowered 求值前复位）/cmp 2@0x6f89139a＋setge bl@0x6f89139f（≥2 阈返值）}＝写-判-清生命周期机器闭环＝**e0330:110 IsTowered『扫描 1200.0 内可攻击建筑计数>=2』语义机制钉**；IsTowered 求值形＝push 0x1f＋lea eax,[esi+0x164]（单位句柄对扫描装配·A13/A14 既档形）＋push [0x6fbb828c]（半径槽 1200.0 既档 join）＋mov ecx,esi/push 8/call [eax+0xec]（vt+0xec 虚调）；邻域带读数登记（0x6fbf1854 hits 123＝AI VM 当前线程既档槽/0x1858-6c 槽带族）。
- **③imm 场 0x6f89138a 宿主指令语境**＝0x6f89138a＝IsTowered（FUN_6f8912e0）体内 push 0x6f88dc20 的 imm 场＝H2 全节唯一引用＝**订单发送核回调实参形**（IsTowered 调用形 0x6f661060(0x6f88dc20,&[ebp+8],2,0x17,owner)＝H2＝IsTowered 专属订单回调·0x17 号·e0340 订单发送核既档 callee join）＝R549『dword 1＝指针注册形』读法精化（历史节原文不回改·本节正引）；FUN_6f8912e0 自身注册语境＝A079 组∈FUN_6f892dc0 [0x6f892dc0,0x6f893771) 2481B/497 条＝AI VM 真运行注册器（名串/签名机器读＝e0330-ai-natives A079 行零漂移 join·A080 DisablePathing ()V 对照）＝FUN_6f8912e0 extent/sha 复钉零漂移（[0x6f8912e0,0x6f8913cc) 236B/82 条·sha dc07186f…eeb0）。

## 未决项（沿留移交·R551 起·按需域窗·承死窗稿）

1. K1/K2 census 新见 callee own-body 族（K1: 0x6f4782c0/0x6f67ef60/0x6f3d3e40/0x6f03e260/0x6f03dfe0×2；K2: 0x6f667470/0x6f206680/0x6f03dfe0/0x6f03b720·6f667470/6f206680 既档 callee 引用即闭语境·查库后按需）。
2. K1 caller 宿主 own-body（FUN_6f476550 40B/18＋FUN_6f476580 98B/41·extent 本窗新钉·按需）。
3. IsTowered 扫描链 callee（call [eax+0xec] vt+0xec 虚调目标）＋[0x6fbb828c] 半径槽域语义（0x6fbb82xx 带·按需）。
4. 0x17 号订单业务语义＋0x6f661060 (2,0x17) 调用形与 e0340 (rec,0x11) 形参数位差精化（订单号域窗）。
5. 邻域带槽族语义（0x6fbf1858/60/64/68/6c·AI VM 域窗）。
6. K3 [+0x24c] 攻击记录域语义（e0340:648 既档·域语义沿留维持）。
7. 承原样＝R549① H1 census 新见 callee 族 23 件＋R549⑤ C5 callee 族 9 件＋R545③。

## 验证结果（实际输出）

- probe_battle_carry12b_ev.py --check 复跑：**checks=54 fail=0·SELF-CHECK ALL PASS·EXIT=0**。
- --write 双跑同哈希 sha256 6379eb1010c6f63b33747a1a45edcfc5afe9700c31f7618b40723c6b225215bc（battle-carry12b-ev.txt 3862B 纯 LF·SEQ 2 体 269 条全元组对拍＋K3 复钉＋slot 三站全谱＋A079 注册组四元组＋caller 宿主 containment 五件断言）。
- 纯取证零码：crates/ 零触碰·零 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台·cargo 门不适用·**全量未跑（多窗口令）**。
- 台账/tr-battle/记录 blob 由 builder（build_blobs13.py）机械构建：撞号拒绝/CR 守恒/纯前缀断言全过（ledger13.blob 2610198→2611641·carry12rec.blob 7812→8606）。

## 账目

- docs/evidence/e0278.md（注记增补·死窗 e0278b.blob 原样收编·BLOBFILE·显式 --base 802aad909）＋台账 R550 节（死窗 ledgerb.blob＋本窗消化注记行·同款）＋docs/tracks/tr-battle.md（前沿 R550 置顶·R549 降次位·死窗 trbattleb.blob 原样收编）＋evidence/parsers/probe_battle_carry12b_ev.py＋evidence/summaries/battle-carry12b-ev.txt 两新件（死窗稿原样）＋本任务记录新件＋battle-carry12-ev-20261219.md 消化续笔（BLOBFILE）＝crates/ 零触碰＝他窗在途件（render sdbhost12 两件）零触碰零卷入＝工作件留 .local/battle-carry12-ev/＋.local/battle-carry13-ev/ 不入仓＝盘面三共享档陈旧基 M 伪影落库后 restore 归位。
