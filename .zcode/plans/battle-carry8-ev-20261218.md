# BATTLE-CARRY8-EV 任务记录（2026-12-18，battle 台账 R541）

## 目标

消费 battle 台账 R534 节（BATTLE-CARRY4-EV 落库 589bb3da）沿留移交②「FUN_6f8a4580 体级」＋③「FUN_6f675d20 体级」（R533②③承转·e0278 增补注记沿留链）。任务书面＝纯取证零码，零桥 capstone＋PE 直读；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 对账与取号

- 开工 fetch：origin/main == 本地 HEAD == 14534736（零前移；fetch 首次 TLS 瞬态，重试成功）。
- 台账真身末节现读 R540（BATTLE-FLAG1-EV 续棒·面＝R539①旗语义·与本面零交集自核）。
- 空洞核验＝两体 R535–R540 五笔全「承转/承原样」零实际闭合；全库检索两体＝站级/名级在档（carrychk3 普查＋raw dump 站 0x6f8a1d4b/0x6f8a1d69＋e0211:1298 boolexpr receiver 站＋e0330:304/e0250:1689 收尾 join），own-body 零在档＝真空洞成立，不触发 R529③④ 兜底分支。
- 取号 R541（提交前再 fetch 复核占号：R541 零占成立）。
- 班中基点前移 14534736→6a322831（四笔：fe000eec TEAMHDR 文档笔/ad15bd01 RENDER-SDBHOST3 R203/386e14de MENU-SCRIPT2 R480/6a322831 回填笔——menu/render 域·与本窗三共享档零交集；构造基 blob 与新 HEAD blob 逐字节核等后按零交集形态直提）。

## 证据 ID 与依赖

- 基准哈希：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 动前实跑一致。
- 既档 join（引用不重证）：e0278（§Q6 第二注册 0x6f8aa520/R533 链/R534 GroupTimedLife bit8）、e0211（借出核形：FUN_6f0219f0 ECX 传 tag→AGILE_TYPE_DATA 注册节点→[节点+0x70] 域对象→FUN_6f038b20 +agl 栈上下文→FUN_6f1012b0 借出→[+0x54]=实例→vt+0x1c tag getter→FUN_6f02fbf0 类型门→INC [实例+4]；boolexpr receiver 站 0x6f8a4654）、e0239（槽7 tag getter 机制＋类型校验门）、e0258:433（tag getter member 0x6f6673d0='tskA'）、e0330/e0256（FUN_6f044150 句柄对解析）、e0250（FUN_6f673200 池化事件构造·订单 id 域 0xd0005/0xd0016）、e0264/e0310（FUN_6f675d60 下单链）、e0261（FUN_6f8a9960 编队变化支）、e0313（FUN_6f046430 setter）、e0099（cookie 0x6f771125）、e0168（cookie 全局 0x6fb6a774）、R540（'lga+' magic 0x2b61676c·通知 thunk +0x164 域）、e0333（宿主 6f8981d0/6f899c20/6f8aa730 生命比例宿主名级）、e0223ev86（宿主 6f89c310 名级）、R529/531 教训（FUN_6f89ec60 rets 恰三）。

## 实现范围（定谳五面）

1. FUN_6f8a4580 own-body 全转录 [0x6f8a4580,0x6f8a4796) 534B/176 条＝AI 对象借用施加核（四相位：注册／'uref' AGILE 借出核／'lga+' 记录对双通道／施加链含 [ai+0x6c] bit8 GroupTimedLife 开关）。
2. FUN_6f675d20 own-body 全转录 [0x6f675d20,0x6f675d43) 35B/13 条＝unit thiscall 收尾原语（vt slot59→0x6f673200(0xd0006)→0x6f675d60）；邻接微体 0x6f675d50 12B 新登记（callee 0x6f40ebd0 零在档）。
3. 'uref' tag getter 族普查 [0x6f667330,0x6f667706) 62 member（6B b8+c3·0x10 步进·e0258 member join）。
4. caller/dword 全谱：6f8a4580 E8 恰 8 全 AI 带/E9 0/dword 0＋宿主五件回扫归属；6f675d20 E8 恰 71（带内 24）/E9 恰 4/dword 0·75 站起点核验全过（carrychk3 普查既档复钉全对合）。
5. 勘正候选：FUN_6f8aa730 真界 [0x6f8aa730,0x6f8aab71) 1089B/384 条（第一 ret 假界＝标准走查截 0x6f8aa980 592B/203 条·cc-only 真界）＋FUN_6f89ec60 rets 恰三既档复钉；extent 新钉族 {0x6f8a2c10 262B/0x6f8a4b00 570B/0x6f8a5550 641B/0x6f045ec0 54B/0x6f673200 281B/0x6f675d60 293B}。

## 未决项（沿留移交 R542 起）

- [ai+0x6c] 宿主类归属（AI 域窗·R535 带）；0xd0006 订单 id 业务名（订单域窗）；FUN_6f8a4b00/FUN_6f8a2c10/FUN_6f675d60/FUN_6f40ebd0 own-body；SEH handler 0x6f941e10/0x6f941ec8 own-body；FUN_6f8aa730 own-body（真界已钉）；R534 沿留④⑤⑥⑦⑧承原样（链关支 ai=0 禁自取）。

## 验证结果

- evidence/parsers/probe_battle_carry8_ev.py：232/232 SELF-CHECK ALL PASS（首跑零自检红）。
- --write 双跑＋--check 复跑同哈希：摘要 evidence/summaries/battle-carry8-ev.txt 17645B 纯 LF，sha256 5b253dd35409fe764c0bc752020bbd88a8a7a974f0612f1dd7fd32a6336c2582 三跑恒等。
- 纯取证零码：crates/ 零触碰，cargo 门不适用（EVIDENCE.md/TRACKS.md 索引 token 零触碰＝evidence_index_format 不适用）；全量未跑（多窗口令）。
- 账目：docs/evidence/e0278.md 注记（BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋台账 R541 节（同款 BLOBFILE）＋docs/tracks/tr-battle.md 前沿行 R541 置顶（BLOBFILE 动态锚 1:1 前插）＋探针/摘要/任务记录三新件。
