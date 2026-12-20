# BATTLE-DEATHGRD-W 任务记录（battle 台账 R618·2026-12-20）

## 目标
tr-battle 可写刀⑭「死亡守卫体 0x6f65c480 门序模型＋0x6f6ba9a0 +0x40 转发垫」（KNIFEPACK R611 挂刀）消费落码＝消费 E-0335 增补 TAILJUMP-EV（R608），守卫体门序三支站序模型＋+0x40 偏移转发垫转产品模型层；death.rs 已 callee 级消费死亡链七步（E-0264 面⑤单源）＝增量面＝守卫体门序模型，callee 链不重写。closure 三快照（转尸体 206B/60·守卫再检体 136B/58·死亡链 callee 37B/17）只钉 extent 与门站不逐句转录。

## 证据 ID 与依赖（查库先行·零新 REA job·零 War3.exe 启动/attach·零运行期探针）
- **E-0335 增补 TAILJUMP-EV（R608）**＝权威面（docs/evidence/e0335.md；验收入口 evidence/summaries/e0335-tailjump-ev.txt sha256 38dbb314…27e1 3610B 纯 LF＋evidence/parsers/probe_e0335_tailjump_ev.py sha256 a64a013d…0344 27896B）。开工档完整性核＝探针 --check **45/45 SELF-CHECK ALL PASS**（实跑记录；摘要档尾「44/44」为落库时旧计数，证据档正文记 45/45＝以实跑为准）。
- **R609 AFB0-EV 销案裁定**（同档）＝守卫站 0x6f65c4dd 定性 SetLife(0.0) 定谳（值源 *(0x6fbb81d4)=0.0f 零填充双通道＋节点 [esi+0x98] 与 CUnit vt+0x124 SetLife 槽体 FUN_6f67b310 体内调站同址三重机读）；e0213:71「定时器族移除」＝其自站域级读法（异站同构·原文不回改）。
- join 单源既档（引用零重证）：e0247:186/189/190/247/248＋e0250:679＋e0213:540＋e0336:191/193＋e0328:90＋e0264:51＋death.rs `death_process` 七步（E-0264 面⑤）＋`death_process_with_death_transition` 转移站 0x6f65c51a 既记＋attack_chain.rs `chain_va::FN_LIFE_ZERO`/`rd::gates::FLAG_DEAD`/`chain_gates::DEATH_FLAG_0X20` 单源。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S01）。

## 实现范围（模型层·纯核显式输入承载）
- **新件 crates/war3/src/world_runtime/attack_chain/death_guard.rs**＋attack_chain.rs 两行注册（mod＋pub use；death.rs 零改动）：
  ①体界身份锚两靶：GUARD_BODY [0x6f65c480,0x6f65c554) 212B/57 sha 8fc4b173… jmp+cc(12)＋PAD [0x6f6ba9a0,0x6f6ba9a8) 8B/2 sha 7cbb1d00… jmp+cc(8)；closure 三快照 ClosurePin 三行（CORPSE_TAIL_BODY/DEATH_CHAIN_CALLEE/GUARD_RECHECK_BODY——只钉 extent/boundary/census）。
  ②GUARD_STATIONS 57 行全 SEQ 零改动转录（文本＝探针机读形）＋门序三支常量：①bit8 已死门站 0x6f65c483→早退臂 0x6f65c4b0；②守卫再检 call 0x6f470310 站 0x6f65c48c→放行臂 0x6f65c4b2·阻死支清 0x2000（and 0xffffdfff）＋缺省对 {+0x254,+0x250} 双 −1 **机读序先 0x254 后 0x250**；③死亡主路 15 站 journal（0x6f671540→or 0x100 站 0x6f65c4b9→vt+0xa0(0)→or 0x20→0x6f03ed90→SetLife 站 0x6f65c4dd〔R609 裁定承档〕→0x6f676670→0x6f6338e0(-1,-1)→0x6f633650→节流撤销站 0x6f65c508→0x6f655ee0→死亡转移 (1,1) 站 0x6f65c51a→三投 0xd0153/0xd0178/0xd0144 经 0x6f6747f0→0x6f675070(4)→尾跳 jmp 0x6f6607d0 ecx=this 直传）。
  ③门序纯核 `death_guard_run`＝GuardRun{branch,steps,flags_5c} 三支向量（显式输入 flags_5c/pair_254/pair_250/recheck_nonzero——守卫再检体返回值不冒充）；旗域写面 {0x100,0x20}＝DEATH_WRITE_FACE_5C 子集一致（0x200 腐化就绪位＝七步⑤写面不在守卫体）。
  ④`pad_forward(this)=this+0x40`＋PAD_TARGET＝DEATH_CHAIN_CALLEE 起点 join＋census 封口（守卫 E8 恰 4/E9 恰 2/imm32·dword 恰 0；垫 E8=0/E9=1 站 0x6f50a8ec/dword=1＝PAD_DATA_STATION 0x6f9e8214＝vtable 0x6f9e81e0 slot13 偏移 0x34＋RTTI 四元组 CEffectProcedural＝双源合流）＋stub 带（D019F 臂 0x6f672f83/f85·全域 0x6f672e41..0x6f673050·跳转表岛 0x6f672fe8 首 dword 0x6f672f52）＋宿主通道 R607 committed PIN join（HERO_S340 65B/21·+0x44 直调站 0x6f50a8e4＋+0x40 经垫站 0x6f50a8ec；SACRIFICE_S344 132B/44·直入守卫站 0x6f4e934f）。
- **语义不发明**：守卫三投 0xd0153/0xd0178/0xd0144＝守卫体自身消息族，与七步⑦三键 0x80214/0x80235/0x80259 **异族不合并**；+0x254/+0x250 复合缺省对＝EV25 形 join 域语义沿留；八 callee own-body 未取证＝站序承载不冒充；运行期接线不落。

## 验证结果（实际输出）
- 新套件 crates/war3/tests/battle_deathgrd_e0335 **5/5**（g0 摘要/探针身份钉＋关键行复读/g1 身份钉＋closure/结构 join/g2 全 SEQ 57 行对拍＋census＋stub 带/g3 三支行为向量/g4 垫双源＋RTTI＋宿主）＝`test result: ok. 5 passed; 0 failed`。
- 同域回归四套 **62/62 零回归**：attack_chain_e0257_e0247 47/47·battle_attrpub_e0264 5/5·death_source_e0263 6/6·dota_deathflag_e0318 4/4。
- lib 单测 **1313 passed**（含本刀内联 stations_self_check）。
- cargo check -p war3 --lib EXIT 0（既有命名警告 2 条他面非本刀）。
- rustfmt 三件幂等 CLEAN（attack_chain.rs/death_guard.rs 首过 CLEAN；套件首过有 diff→rustfmt 后三件 CLEAN）。
- evidence_index_format **6 passed 0 failed**（跑前跑后 docs/EVIDENCE.md sha256 对拍 IDENTICAL 305a9a0f…）。
- 生成期检查侧红三笔全测试侧（站行索引错位三处 26/36/42→25/35/41＋位测向量 0x2310 含 bit8 改 0x2210＋GUARD_EMISSIONS_OK 误引清除）＝产品 PIN 零改动。
- **全量未跑（多窗口令）**。

## 对账
- 开工 fetch HEAD==origin/main==838b763d9（调度基点 2a3e4b8ba·姊妹窗 BATTLE-HOTKEYCVT-W 在途已核避让）。
- **班中基点前移四笔** {d54608c95（AUDIO-FWDPAD-W 第 2 刀 audio 轮 113·零档案交集）→1876eb024（AUDIO-HOSTBAND-W 对账改收·零行为）→40363401a（RENDER-2F80-EV render R271·零档案交集）→2f730e8fb（BATTLE-HOTKEYCVT-W battle R616 先落库＝占 R616＋消费注记九＋E-0335 行 dev 列 HOTKEYCVT token＋tr-battle 前沿 R616/刀行⑩翻面＝与本面同档异节/异刀行级不相交）}＝共享档 blob 自落位前一刻 HEAD blob（2f730e8fb）现读重建·显式 --base〔形态⑰⑱〕。
- **让号**：台账末节现读 R616＝R617 被 R616 节沿留移交指针「R617 起」预占＝按 R613 让号先例避让取 **R618**＝「## R618」台账/tr-battle 前沿行/证据档消费注记号/git log 四处零占用；「消费注记十」节头零占用（注记九已被 HOTKEYCVT 占＝顺延；档内 line261/268 两处「消费注记十」＝e0313 档注记的正文引用非节头）。件名谱 death_guard/deathgrd 零占用。
- sentinel clean（两次：落库前与 EVIDENCE 编辑后）＝盘面他窗在途件（sdbhost20 系 M·audio-hitcc M·q2sub 残留）零触碰零卷入＝crates 其余零触碰（death.rs 零改动）。

## 账目
- crates/war3/src/world_runtime/attack_chain/death_guard.rs（新）＋crates/war3/src/world_runtime/attack_chain.rs（两行注册）＋crates/war3/tests/battle_deathgrd_e0335.rs（新·工作树形）
- docs/evidence/e0335.md（消费注记十·LF 尾追加 +6231B·显式 --base）
- .zcode/plans/battle-parity-ledger.md（R618 节 +7003B·同款）
- docs/tracks/tr-battle.md（前沿 R618 置顶·R616 行 1:1 前插·刀行⑭头段翻面「已落码 R618」＝⑩先例形·未触区字节恒等断言内置）
- docs/EVIDENCE.md（E-0335 行开发列＝合并瘦身两笔＋尾 token「；DEATHGRD 消费=守卫门序＋0x40 垫（注记十）」＝格 95→97≤100〔脚本实测回填〕·段全≤45〔4/28/32/28〕·行级字节替换·CRLF 保留·CR 守恒 397·恰一行差断言）
- 任务记录本档（工作树形）；工作件留 .local/deathgrd-w-r618/（脚本族·ev_blob·消息·日志）不入仓。

## 未决项/沿留（R619 起·按需域窗）
①0x6f49ae4b E9 站宿主归容（R608 沿留①·域窗）②closure 三体 own-body 逐句（0x6f470310＝e0247 未决⑧/0x6f3c64c0 死亡链域/0x6f6607d0 宿主谱 33 直调＋18 尾跳＝R608 沿留③④⑤）③CEffectProcedural vtable 0x6f9e81e0 全表归属与 slot13 语义（R608 沿留⑦）④守卫八 callee own-body（站序承载已落·体未取证）⑤运行期接线（守卫触发序/vtable 表驱动派发·他机）⑥0x6f4e2900 own-body（e0333 slot41 域）⑦R609 清单承原样。
