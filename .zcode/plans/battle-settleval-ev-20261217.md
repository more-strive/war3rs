# BATTLE-SETTLEVAL-EV 任务记录（battle 台账 R452，2026-12-17）

## 目标

E-0318 R449 沿留移交（R450 起）第①件取证：**击杀结算脚本值面**——UP1 计分数组 C[]、OPO 赏金资源链（O0O/UT1 玩家资源写方）＝脚本变量读出面与深 handler 走查定谳（DotA 样本语料锚：UP1 计分臂 L12565、OPO 结算读入 L13231–13233）。纯取证零码零 REA job（桥冷走零桥 capstone＋PE 直读＋DotA 语料 Arch 通道，探针落 evidence/parsers/、摘要落 evidence/summaries/）。不取：死亡旗标写方接线（承伤/世界态域窗）、killer=None deeper 分支（按需）、tag 高位路径运行期（他机）、menu_lan_ingame_e0325 破面（菜单域窗）。

## 对账与取号

- 调度基点 1be26bf2；班中 fetch 三度前移：76772419（MENU-R444-EV）→c5da420a（RENDER-MTX16-EV＋HUD 选中态）→d3748142（DOTA-PURCHASE-W）。SPEICEFF8-W 落 R450、PURCHASE-W 落 R451，均零触碰 e0318 面——按「先落库保号」**本窗让号取 R452**。
- 台账真身（HEAD blob d3748142）末节现读 R451＝任务面零被消费。
- ListSessions 避让核：本批 RENDER-MTX16-EV/AUDIO-TAIL75-EV 与本窗零台账交集；battle 面在途窗（盘面 M 件＝PURCHASE/HUD 写码窗）与本窗零文件交集。
- 基准哈希核符：Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针 S0 断言）。
- REA 桥自核＝驱动未运行（桥冷）→零桥通道全程。

## 证据 ID 与查库引用（命中即引，零重证）

E-0245 §6（SetPlayerState 0x6f1f6320 assembly/×10/钳 10⁷）｜E-0253 §4（GetPlayerState 读侧 ÷10/值域门/GetPlayerId/GetOwningPlayer/GetLocalPlayer）｜E-0255 §2+增补（读侧体级/FUN_6f039860·FUN_6f039900 asm/子格偏移普查 +0x50 gold/+0x60 lumber）｜e0279 增补㉘（FUN_6f1cbea0 字节钉 add ecx,4;shl ecx,4＝CPlayerWar3+(state+4)*0x10）｜E-0211 §224（VM opcode 表/Instance+0x285c ScriptDataTable）＋增补O（数组族 0x10/0x12/FUN_6f7ed050/6f7ec6e0/6f7f1470）＋Z-3/C14（0x12 写监视臂站址）｜e0211-natives.txt（注册表）｜E-0313 Q4（texttag 族）｜E-0319（gamecache CACHE 45）｜E-0308（GetHeroLevel）｜E-0328（R2I/I2S）｜E-0323（DotA 样本身份）。

## 资源依赖

- testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 核符）。
- testdata/DotA v6.83d.w3x（sha256 f7bbaad8…；成员 scripts\war3map.j 经 probe_e0130_mpq_effective.Arch 提取，sha256 2419cc4a…/98426 行——与窗内 .local 抽出份同哈希双源同字节）。
- evidence/parsers/probe_e0324_doodad_audio_static.py（load_pe/va2off 复用）。

## 定谳（详 docs/evidence/e0318.md 增补四节）

1. **语料值面**：UP1 [L12560,L12640]＝A/B/C 三计分数组**唯一写方**（全谱 set C[=1/B[=12/A[=12 站全落 UP1；12 id 分支 fourCC ugho/unec/esen/edry/u001/u002/e00V/e00W/ebal/e026/umtw/u00R；UR1 空体）。OPO [L13229,L13611] 383 行＝读金 L13259 GetPlayerState(I6O,GOLD)＋EL0 差值 L13260＋连杀八档＋公式 L13460 `AC1+=100+GetHeroLevel(AD1)*9+100`＋分派 O0O（阵营分摊 AC1/VW1，VW1=T8I force 活跃计数）/UT1（助攻分摊 R2I(ROI/NPI)，US1 填 EP0）＋直发 L13493-13496＋gamecache 矩阵 L13522-13523。AA1 [L5018,L5039]＝**L5021 SetPlayerState(AB1,GOLD,GetPlayerState(AB1,GOLD)+AC1)＝全链唯一资源落账站**（读-改-写 native）＋GetLocalPlayer 本地门＋GoldCredit.mdl＋生命门。挂接＝DG L93496-93500（UP1·ULI 恒真）＋OPO 触发器 L93505-93509（UMI 16 玩家环＋O3O HERO 门）。
2. **引擎字节复钉**：GetPlayerState（null 门/值域门/**子格寻址 lea ecx,[esi+4];shl ecx,4 读侧**/÷10 折算形）；SetPlayerState 83B 全形（双门/×10 序/else 直通/双支同 call bea0/int3 垫）；FUN_6f1cbea0 77B（×10/钳 0x989680/子格 (state+4)*0x10→state1=+0x50/state2=+0x60）；原语对 15B/35B（+0x78 值槽/旧值释放）。资源写闭环＝脚本加减与引擎 ×10 编码域可逆对。
3. **脚本变量读出面**：FUN_6f7ed050 27B（容量界内取）＋FUN_6f7ec6e0 69B（==0xc 串门/inst+0x48 旗标门/惰性生长/写入）＋FUN_6f7f1470 体头＋解释器四锚站（0x6f7f1e6d/1ecf/1f63/1d9d）＋native site 三站 join——E-0211 增补O/Z-3 字节对合。

## 消费契约（交写码窗）

产品读面已在档（E-0211 增补O 消费落码）：`TickExecDomain::global(name)`→VarCell.array＋`player_state(slot,1)`（×10 域）/`try_call("GetPlayerState")`（÷10）。UP1 计分读出＝`global("C").array[pid]`；赏金落账读出＝`player_state(slot,1)` 增量。R449 沿留②「需脚本变量读出面」据此解除；剩 VM 真跑验收位归结算域写码窗。

## 未决项

见 e0318 增补四沿留移交：OPO 深支（TOI 免赏金分支/ES1 物品折扣/ABO 复活时链/gamecache 连杀面）＝结算域窗按需；US1 的 UZ1 助攻谓词体＝按需；gamecache LY 键布局＝E-0319 域窗按需；死亡旗标写方接线＝承伤/世界态域窗；tag 高位路径＝他机。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰。新增件：evidence/parsers/probe_battle_settleval_ev.py、evidence/summaries/battle-settleval-ev.txt、.zcode/plans/battle-settleval-ev-20261217.md（本件）。共享档增量（BLOBFILE 自 HEAD blob d3748142 纯 LF·显式 --base）：docs/evidence/e0318.md（增补四·+11 行）、.zcode/plans/battle-parity-ledger.md（R452 节·+8 行）、docs/tracks/tr-battle.md（R452 前沿行置顶·+1 行）。工作件留 .local/battle-settleval-ev/（recon1-4/scan_corpus/三段文本/build_blobs）不入仓。

## 验证结果（实际输出）

- 探针：`python -I evidence/parsers/probe_battle_settleval_ev.py` → **TOTAL 53 checks: 53 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `625cc4383ce91c85e5627ba893fd2b4e440864fcc2ce15702e4323553b566d4a`（4,623B 纯 LF）。
- 自检红三轮 11 笔全自身检查式缺陷（字节窗截断×3/垫切片越界/条数-字节混淆×2/grow 索引错位×2/op_str 方向×2/列表含 int3）逐笔修正，机器读数为准，钉值零改动。
- cargo 面不适用（纯取证零 crates）；全量未跑（多窗口令）。
- 行尾守恒：三共享档 BLOBFILE 纯 LF 增量（e0318 +11/台账 +8/tr-battle +1），UTF-8 合法＋尾字节完整校验过，显式 --base，提交前重 fetch。
