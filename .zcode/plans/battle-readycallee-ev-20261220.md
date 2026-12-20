# 任务记录：BATTLE-READYCALLEE-EV（battle 台账 R600·纯取证零码）

## 目标

battle 台账 R597 节沿留移交③兑现（R598 起·按需域窗）：FUN_6f2847f0（就绪门开篇体·退出通道·161B/43 ret+cc(12) sha 4539f892…·e0229 §⑥/E-0147 既档）就绪族 callees {0x6f281680/0x6f2816b0} 体级取证。接替前身窗 sess_194d6430（BATTLE-PANELDEEP-EV）面板域；其 R598② 2856d0 逐句面已由 R599 BATTLE-STARTORCH-EV 续棒（25c4c3e0c）闭合＝本窗避让死窗面取③。

## 证据 ID 与资源依赖

- 证据档：docs/evidence/e0335.md（E-0335 域·本刀增补 READCALLEE-EV 节）
- 既档引用（查库先行·零新 REA job）：e0147:71/72（2847f0 叙事＋自体内引用句）、e0266:96/165（2847f0/284f90 重录叙事）、e0229 §⑥/K-1（注册面板＋284f90 handler）、e0287:621/O1/805（GS getter DAT_6fbe4fe0/CSaveGame 核 O1 普查/开局面主链八连）、e0212:41（2848d0 失败面/成功尾 2816b0 三站）、e0063:150（284ff1 站表）、e0109 伪码（0x6f2816b0 11 行）、e0286:106（Skirmish Cancel）、menu-ev20 站窗（C6 Play 面）、e0125-joinchat（Join 组合链）、e0145:16（GS/TGS 槽）
- 源数据：Game.dll sha256 e04d1716…0c3a 静态（动前实跑一致）；零 War3.exe 启动、零 attach、零运行期探针、零视觉判读、零 unicorn/执行台
- 工作件：.local/battle-readycallee-ev-r600/（recon1-6·facts1-4·gen_probe·probe_template·e0335_append·ledger_append·frontline·build_blob·blob×4·日志）不入仓

## 实现范围（落档不落码）

1. **FUN_6f281680＝GS 单例销毁体 own-body**：[0x6f281680,0x6f2816ad) 45B/13 ret+cc(3) sha 4550aabe… 全 SEQ 13 条机读钉＝槽取 [0x6fbe4fe0]→判空早退→call 0x6f2877f0（新 callee·extent 143B/44·键 0x4009007c 通道前置通知面）→dec [ecx+4] 引用计数门→归零才 vt slot0(0) 析构→槽清零站 0x6f2816a2
2. **FUN_6f2816b0＝CSaveGame 核懒单例销毁体 own-body**：[0x6f2816b0,0x6f2816cc) 28B/8 ret+cc(4) sha 11d8d6a0… 全 SEQ 8 条＝e0109 伪码 11 行逐句 join＋e0287 O1 清零站 0x6f2816c1 join＝无计数门 vt slot4(1) 直调
3. **宿主 2847f0 全 SEQ 语境**：开篇两连新钉（站 0x6f2847f3 call 281680／0x6f2847f8 call 2816b0＝序言后前两站＝双单例销毁重置面·R597 needles 未含本窗钉）＋站 0x6f284812 `mov edx,0x6f2847f0` imm32 operand 裁定（e0147:72「自体内引用」机读归位·键 81 self 面板 edx 装载站·非 E8）＋0x6f1c1cb0 实参机读形 (ecx=1,edx=1,0,0)（e0147:71「(0,0)」为栈参选列注记不判勘误）＋尾段三站补钉（0x6f284881 mov ecx,1→0x6f284886 call 0x6f155850→0x6f28488b mov eax,1）
4. **E8 census 全宿主裁定**：0x6f281680 恰 7 站 {0x6f28141f∈FUN_6f281330（extent 295B/93 机械核·e0287:805 八连尾段逐站 join）/0x6f283310∈thunk 块/0x6f2847f3∈2847f0/0x6f2848ee∈2848d0（e0271 面³ join）/0x6f284ff1∈284f90（e0063:150 join）/0x6f2c32a0∈FUN_6f2c3160（extent 662B/181·menu-ev20 C6 Play 十站逐位 join）/0x6f2c8ceb∈FUN_6f2c8cd0（e0286 join）}；0x6f2816b0 恰 8 站 {0x6f2847f8∈2847f0/0x6f284a3a·79·b4∈2848d0 三站（e0212:41）/0x6f2871de∈FUN_6f287160（extent 149B/49·e0287 O1）/0x6f2d4844∈0x6f2d4740（1635B/515）/0x6f2d6511∈0x6f2d6403（576B/149）/0x6f2d69b0∈0x6f2d68b0（456B/115）＝三 backscan 宿主＝e0125 Join 组合链宿主族三 extent 新钉（{283400→287160→2821f0→2816b0} 四连三宿主共用·e0287 O1 getter caller 五站域内互证）}
5. **纯直调收口**：0x6f2847f0 E8 census 恰 0＝零直调纯键 0x40090081 注册驱动（R597① 284f90 机理同谱面成立）＋0x6f2847f0 imm32 census 恰 2 站（自引 0x6f284813∈insn 0x6f284812／注册 0x6f2857d8∈insn 0x6f2857d7·R599 join）＋0x6f284f90 imm32 恰 3 站＝R597 hits 全量复现＋两销毁体 imm32 双零＝纯直调无注册值形态
6. **thunk 块 0x6f283310**：{call 281680/call 2816d0/jmp 2816b0}+cc＝GS→TGS→核 三单例销毁编排（块级钉·e0287「2833f0 尾跳 thunk」同谱）；顺带钉 FUN_6f2816d0＝TGS 销毁体孪生 [0x6f2816d0,0x6f2816fd) 45B/13（槽 0x6fbe4fe4＝e0145:16 join·E8 census 恰 2 {0x6f283315∈thunk/0x6f285613 宿主未知}）
7. **勘误候选（原文不回改·归属窗复核）**：e0286:106「FUN_6f2c8cd0，249B」extent 记法 vs 机读 walk 55B/17 ret+cc(9)（站级叙事全序前 55B 全 join·ret+cc(9) 后 9B cc＋次函数 0x6f2c8d10 真边界＝extent 差异候选·站级 join 全成立）

## 未决项（沿留移交 R601 起·按需域窗）

①0x6f2877f0 own-body（GS 销毁前置通道通知·键 0x4009007c·143B/44）②0x6f287880 own-body（TGS 孪生前置 callee）③0x6f285613∈2816d0 第二 caller 宿主（前扫无序言宿主＝未定义区候选·e0147 未决⑤同谱）④thunk 0x6f283310 上游 caller（ret 8 调用面·0x6f2832xx 域）⑤R593/R597/R598/R599 各沿留承原样

## 验证结果

- 探针 evidence/parsers/probe_e0335_readycallee_ev.py **23/23 SELF-CHECK ALL PASS**；`--write` 双跑＋`--check` 复跑同哈希：摘要 evidence/summaries/e0335-readycallee-ev.txt sha256 71387f364680ce88e8bd12e3d10be3d4254d41bc6006a870cb37c4288ef14e1e（纯 LF 6855B）；探针 sha256 dbc10e48930d98bd2ecb325be91dc0d453a4a3892a3e96b2e040e8ac7469d2ac（31881B）
- PIN=builder（gen_probe.py→probe_template PIN 机械注入）自 Game.dll 机械读数，零手抄；生成期自检红两笔全检查侧（hosts 表漏 0x6f283310/0x6f2847f3/0x6f2c8ceb 三站条目＝G4 det4 缺项补齐＋TGS n7b 站址手抄两笔跑红机械校正 0x6f2816e9/0x6f2816f2）＝机器读数零 PIN 值改动
- 触及 docs/EVIDENCE.md：evidence_index_format 复跑（读数见下）＝全量未跑〔多窗口令〕
- blob 断言：四共享档 blob 自新基现读重建全断言过（e0335 尾追加/台账尾追加/tr-battle 动态锚前插未触区恒等/EVIDENCE 行级替换 CR 397 守恒恰一行差恰一格差 cell5 155→145）

## 对账

- 调度派工令受理；开工 fetch HEAD==origin/main==6fffac293（调度基点一致）
- 台账末节现读 R599＝取 R600（「## R600」全库零占用）；件名谱 readycallee 零占用
- 班中基点前移两笔 {8b09ebdaa MENU-FRONTGATE-EV 续跑令核转笔／a5adf7261 RENDER-CX6B0-EV 续跑令核转笔}＝均纯任务记录续笔（零共享档零行为）＝与本面共享档四件零交集＝blob 自新基现读重建·落库显式 --base〔形态⑰〕
- 盘面他窗在途件（sdbhost20 两 M／audio-hitcc M／render-sdbhost20 M／q2sub 残留）零触碰零卷入；crates/ 零触碰
- sentinel clean；Game.dll sha256 动前实跑一致

## 落库件

docs/evidence/e0335.md（READCALLEE-EV 节·BLOBFILE）＋.zcode/plans/battle-parity-ledger.md（R600 节·BLOBFILE）＋docs/tracks/tr-battle.md（前沿 R600 置顶·BLOBFILE）＋docs/EVIDENCE.md（E-0335 行 cell5 瘦身＋尾 token·BLOBFILE）＋evidence/parsers/probe_e0335_readycallee_ev.py（PATH=blobfile）＋evidence/summaries/e0335-readycallee-ev.txt（PATH=blobfile）＋本任务记录（工作树形）

**R597 节沿留移交③就此闭合（落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕
