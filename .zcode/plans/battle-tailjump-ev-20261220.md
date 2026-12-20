# BATTLE-TAILJUMP-EV 任务记录（battle 台账 R608·2026-12-20 取证窗）

## 目标

R607 节沿留移交②兑现＝尾跳靶 0x6f65c480/0x6f6ba9a0 两体体级逐句（e0335 增补节 TAILJUMP-EV·取证窗·纯取证零码）。调度基点 HEAD=79d75b038。

## 对账与取号

- 开工 fetch HEAD==origin/main==79d75b038（调度基点一致）；班中基点前移一笔 4f04618f（RENDER-TWINPAIR-EV render R263·EVIDENCE.md E-0291 行与本面 E-0335 行异行零冲突）。
- R608 四处占用核查：台账档 `## R608` 零占用／tr-battle 前沿行仅 R607 节沿留文本「R608 起」非节头／e0335 增补节头零占用／git log 唯一 R608 命中＝R607 提交沿留文本非节头占用（甄别如实登记）。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致；sentinel clean。
- 任务面未被消费（0x6f6ba9a0 全库零 own-body＝空洞成立；0x6f65c480 既档骨架引用级·own-body 全 SEQ 空洞成立）。

## 证据 ID 与查库

- E-0335（本刀增补节 TAILJUMP-EV 挂靠）＋R601 9ae284a73（OVERRIDECENSUS·491 strict vtable／69 长体 PIN join 基）＋R607 5c4ffdbb9（OVR340-EV·尾形态 jmp 记录与宿主 owners join 基）。
- 既档 join 面：e0247:186（事实三 extent [0x6f65c480,0x6f65c554) 212B＋尾跳 0x6f6607d0）/e0247:247（0x6f65c51a 中段帧块站）/e0247:248（跳转表 0x6f672fe8）/e0247 L189（守卫再检体 0x6f470310）/e0336:191（stub D019F 臂 0x6f672f85）/e0336:193（2 E8 方 FUN_6f57dac0/FUN_6f5b6ac0）/e0336:168（中段帧块「已取证未消费」登记项·本窗逐句闭合）/e0213:540（0x6f65c508 节流撤销站＋FUN_6f03afb0(0x6fbb81d4) 定时器族移除定性）/e0250:679（0x6f65c4b9 死亡域置旗站）/e0318:256（bit16 读方＝清理链门）/e0333:1438（0x6f4e2900 slot41 直调 12 站谱成员）/e0264:51（0x6f3c64c0/6f3c64f0 对＝死亡七步 callee）/e0328:90（0x6f6607d0 转尸体语义）/e0340:951（0x6f6607d0 订单收尾投递）。
- 零新 REA job（零桥 capstone＋PE 直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台。

## 实现范围（取证面）

1. **0x6f65c480 own-body 全 SEQ**：[0x6f65c480,0x6f65c554) 212B/57 条 jmp+cc(12) sha 8fc4b173…＝e0247:186 extent/尾跳逐位 join；门序三路逐位（bit8 门→守卫再检→阻死支 and 0xffffdfff＋双 −1／死亡主路 17 call 序）＋e0213/e0250/e0247:247 三站逐位 join＋or 0x20 站（e0247 骨架叙事未列·本窗机读补全）。
2. **0x6f65c480 census 封口**：E8 恰 4 站（0x6f4e29fa∈FUN_6f4e2900／0x6f57dc50∈FUN_6f57dac0／0x6f5b6b05∈FUN_6f5b6ac0／0x6f672f85∈stub D019F 臂）＋E9 恰 2 站（0x6f4e934f∈0x6f4e92d0／0x6f49ae4b 归容沿留）＋.text imm32 恰 0＋全文件 dword 恰 0（数据通道经 stub 带间接）＋stub 带 join＋0x6f672fe8 跳转表数据岛。
3. **0x6f6ba9a0 own-body 新钉**：[0x6f6ba9a0,0x6f6ba9a8) 8B/2 条 jmp+cc(8) sha 7cbb1d00…＝`add ecx,0x40; jmp 0x6f3c64c0` 偏移转发垫；census E8 0/E9 恰 1（0x6f50a8ec）/dw 恰 1∈.rdata 0x6f9e8214＝vtable 0x6f9e81e0 slot13（0x34）＝RTTI .?AVCEffectProcedural@@＝双源合流（CAbilityHero 尾跳通道＋CEffectProcedural 表驱动通道）。
4. **宿主通道 join**：0x6f50a8b0（CAbilityHero s340·65B/21 条·R607 committed PIN 全量 join）＝同 callee 双子对象偏移各调一次（+0x44 直调＋+0x40 经垫）；0x6f4e92d0（CAbilitySacrifice s344·尾 8 条·ecx=edi 直入守卫）。
5. **closure 三快照**：0x6f6607d0 转尸体 206B/60（E8=33/E9=18）／0x6f3c64c0 37B/17（E8=30）／0x6f470310 守卫再检体 136B/58（E8 恰 1·extent 封口·逐句承 e0247 未决⑧沿留）。
6. 勘正候选（原文不回改·归属窗复核）：0x6f03afb0 在 0x6f65c4dd 站窗＝e0213 L71 定时器族移除 join vs e0247 L190 SetLife(0.0) 定性张力。

## 未决项（沿留移交 R609 起·按需域窗）

①0x6f49ae4b E9 站宿主归容（16KB 深扫无覆盖 prologue 墙）②0x6f03afb0 own-body（定性张力复核）③0x6f470310 守卫再检体逐句（e0247 未决⑧承原样）④0x6f3c64c0 own-body 逐句 ⑤0x6f6607d0 转尸体体逐句＋宿主谱 ⑥0x6f4e2900 own-body（e0333 slot41 域）⑦CEffectProcedural vtable 0x6f9e81e0 全表归属与 slot13 语义 ⑧R607 沿留①③④⑤承原样。

## 验证结果（定向套件；全量未跑〔多窗口令〕）

- 探针 evidence/parsers/probe_e0335_tailjump_ev.py **45/45 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希（摘要 evidence/summaries/e0335-tailjump-ev.txt 纯 LF sha256 38dbb3145202f2555c2e6d543c4b5b5ad09358661ce3dd8b08eda362a99227e1；探针 sha256 a64a013dea1a72f768f1eb89daee2d977dac531eafdc1b7e213bd8b787270344 27896B）。PIN=builder .local/battle-tailjump-ev-r608/（recon1/2/3/4/5→gen_probe）自 Game.dll 机械读数注入零手抄；生成期检查侧红三笔（PIN seq 键注入缺漏两笔／S40 stub 带窗口下限 0x6f672f70→e0336:191 全域 0x6f672e41 机读校正）＝零 PIN 值改动。
- evidence_index_format（cargo test --workspace --test evidence_index_format）**6 passed 0 failed** exit 0（blob 回灌工作树后跑）；测试前后零改动封闭证明＝worktree(now)==blob 三档 True＋pre_test==HEAD blob 三档 True。
- crates/ 零触碰；盘面他窗在途件（sdbhost20 系 M／audio-hitcc M／render-sdbhost20 M／q2sub 残留／twinpair 系已落库）零触碰零卷入。

## 账目

docs/evidence/e0335.md（增补 TAILJUMP-EV 节·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R608 节·同款）＋docs/tracks/tr-battle.md（前沿 R608 置顶·动态锚第一条前沿行〔R607 行〕1:1 前插·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0335 行增补列尾 token「；TAILJUMP（R608）」＝格 136→150≤160·段全≤50·行级字节替换·CR 总数守恒 397·恰一行差恰一格差断言）＋evidence/parsers/probe_e0335_tailjump_ev.py＋evidence/summaries/e0335-tailjump-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）。工作件留 .local/battle-tailjump-ev-r608/ 不入仓。
