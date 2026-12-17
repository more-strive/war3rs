# BATTLE-SETTLEDEEP-EV 任务记录（battle 台账 R454，2026-12-17）

## 目标

续棒令（R452 落库 0b0732df 后接棒）：battle 台账末节沿留未闭件顺延，E-0318 结算域优先＝**R452 沿留② OPO 深支取证**（TOI 免赏金分支/ES1 物品折扣/ABO 复活时链/gamecache 连杀面）。纯取证零码零 REA job（零桥·纯语料机械钉值＋在档 join，零引擎字节取证——七 natives 全在档引用不重证）。

## 对账与取号

- fetch 后 HEAD=origin/main=1bb01deb（CAM-KEYSCROLL-EV R453 班中先落·零交集）＝台账真身末节现读 R453＝**取号 R454 零撞号**。
- R453 沿留①＝写码窗（取证窗不自取）；②④运行期不取；本窗按调度令面路由取 R452 沿留②。
- 查库对账：TOI/ES1/I1O/OIO/I9O/IUO/IRO/IVO/INO/IMO 十函数与复活时链/连杀面 docs/evidence＋summaries 全零在档＝空洞成立；natives 七名全在档（UnitItemInSlot 0x6f1faf50 体级 E-0309/GetItemTypeId/GetItemCharges E-0309/LoadUnitHandle/SaveStr E-0319/GroupEnumUnitsInRange/ForGroup E-0211）＝引用不重证。

## 证据 ID 与查库引用

E-0309（UnitItemInSlot 体级/物品域）｜E-0319（gamecache 族/SaveStr）｜E-0211（GroupEnumUnitsInRange/ForGroup 注册表）｜E-0245 §6（SetPlayerState 写侧链）｜E-0253 §4（GetPlayerState 读侧）｜e0211-natives.txt（注册表）｜本档增补四（R452 赏金链基座——本刀收窄其「唯一落账站」定谳）。

## 定谳要点（详 docs/evidence/e0318.md 增补五节）

1. **OIO [L13035,L13038]＝第二资源写站**＝复活扣金方向 SetPlayerState 读-改-写（负号）——R452「AA1 全链唯一落账站」收窄＝AA1 赏金方向唯一/OIO 扣金方向；OPO 内 call OIO 恰 1 站（L13519）。伴生 I9O [L12776,L12781]＝LY 788→787 复活金记账扣（IMaxBJ 钳零）。
2. **复活时链 [L13504,L13521]**＝IAO=等级×30 基值→血晶石折扣（ES1(AD1,FR0[WM0]) 充能 c：A9O=-4c 罚分＋IAO=IMaxBJ(R2I(IAO-25c),0)）→AEO 钳防穿底（AEO=R452 L13260 金差）→IVO/INO/IMO 三范围枚举（1625/1425/1625）→I4O 门→G[pid]+=IAO＋OIO＋I9O。
3. **连杀面 [L13525,L13548]**＝Q[pid(AB1)] 计数（三哨兵门 BO[0]/CO[0]/DO）档位 2→Z+1·3/4/>4→V+1×IUO 四档延迟播报（1.5s 触发器＋SaveStr LY 90/SaveInteger 89）；死者 P 清零＋P[0]/P[6] 哨兵清。
4. **阵营对偶与找物**：TOI [L3126,L3146]＝CO[0..5] 六比（TII 对偶·O4O 免赏金门 TOI 臂闭合）；ES1 [L6556,L6571]＝六槽按类型找物；I1O [L12685,L12697]＝替身 W31（LY 699）FR0[VL0]+充能门（O3O L13060 承载体）。
5. **物品表机制**＝GO0 游标（L1178 DECL·431 递增站）×七并行数组（FT0/FR0/FP0/FQ0/**G00=string array**/GI0/FU0）；FR0[WM0]=1227899467 'I0C2'（血晶石·折扣门物品）/FR0[VL0]=1227899223 'I0AW'（I1O 充能门物品）/FQ0[WM0]='I0C3'。
6. **资源写站谱**＝SetPlayerState 前缀口径 178 站/子串 186＋AdjustPlayerState 子串 11（前缀 0）——OPO 主链可达仅 AA1/OIO 两站，其余＝商店/购买/选模式/作弊面。

## 消费契约（交写码窗）

R452 沿留①结算域写码窗消费面扩展：复活扣金链第二写站（OIO 负方向＋I9O LY 787/788 记账扣）与血晶石折扣门（ES1+FR0[WM0]='I0C2'）可随赏金链一并接入验收位。

## 未决项

见 e0318 增补五沿留：IVO/INO/IMO 条件回调体（IHO/IZO/ILO/IGO/NTI/NSI）＝播报域按需；物品表七并行数组语义精名＝商店域按需；连杀播报 IPO 条件体＝按需；R453 沿留②③原样。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_settledeep_ev.py、evidence/summaries/battle-settledeep-ev.txt、.zcode/plans/battle-settledeep-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob 1bb01deb 纯 LF·显式 --base）：docs/evidence/e0318.md（增补五·+13 行）、.zcode/plans/battle-parity-ledger.md（R454 节·+8 行）、docs/tracks/tr-battle.md（R454 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/（add5/ledger_r454/trbattle_r454/build_blobs2）不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_settledeep_ev.py` → **TOTAL 40 checks: 40 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `3b32593b61672d5b4502879a13d558e7764693f91975a540dce3bad8f5cd9ee5`（3,103B 纯 LF）。
- 自检红一轮 4 笔全自身检查式缺陷（G00=string array 非 integer/fourCC 手算两笔＝机器读数 I0BK·I0AW/AdjustPlayerState 口径前缀 0 子串 11）逐笔修正，机器读数为准，钉值零改动。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（+13/+8/+1），UTF-8 合法＋尾字节完整，显式 --base，提交前重 fetch。
