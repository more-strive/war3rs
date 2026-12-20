# AUDIO-NOTIFCHAIN2-EV 任务记录（audio 台账轮 107·纯取证零码·2026-12-20）

## 目标

audio 台账轮 106 节沿留移交①（e0291.md 取证注记四十三沿留①）「通知链下游孪生体 0x6f0f3220 own-body」体级取证：extent/签名/全 73 条 SEQ 逐句/机械解/跳表机验/caller census/对偶壳落档（落档不落码）。零桥 capstone＋PE 直读，零新 REA job。续棒令受理（取证窗身份·同会话续棒，前身＝本会话 AUDIO-NOTIFCHAIN-EV 轮 106 已落库 3ab792484 收班）。

## 证据 ID 与资源依赖

- 承接：docs/evidence/e0291.md 取证注记四十三（轮 106 AUDIO-NOTIFCHAIN-EV）沿留移交①；轮 99/102/103/105/106 PIN 链（probe_audio_notifchain_ev←shorttag←poolget←pooldeep←regchain2）。
- 既档 join（查库先行·骨架引用即闭）：docs/evidence/e0278.md C-B30（孪生体 [0x6f0f3220,0x6f0f32e0) 73 条·跳表 0x6f0f32e0 case2 直跳 0x6f0f32c1·[def+0x58] 链·尾调 FUN_6f0f3510(this,0)）＋G1（event_walk_6f0f2e50 六臂五件 53/60/24/14/13 条·entry {+0xc idx,+0x10,+0x14}·stride 0x2c）＋G3（0x6f0f2f00 壳 11 条 ret 8·E8 恰 1 站 0x6f0f336a）＋e0231.md:1289（六路事件遍历 stride 0x2c）。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致·探针 S0 断言）。
- 查库先行：孪生体 e0278 C-B30 站级在档（extent＋跳表＋尾调＋版本过滤）＝空洞＝体级 SEQ 逐句（73 条全转录）＋对偶壳 0x6f0f2f00 own-body（extent/shape 零在档）＋尾调靶 extent（零在档）＝本窗补洞。

## 实现范围（落档面）

- 探针 evidence/parsers/probe_audio_notifchain2_ev.py（S0 基线＋PIN 链 import／S1 twin extent PIN＋e0278 C-B30 双恒等 join／S2 全 73 条 SEQ 机读落档／S3 机械解 73 站逐位（序言/arg 承载/count 门/主环/五 case 臂/合流/推进/尾调/ret）／S4 跳表数据岛机验（6 dword 全落体界内＋岛尾 cc）／S5 census 三通道封口／S6 轮 106 caller 形 live join／S7 尾调靶 extent 新钉／S8 五臂 live extent 对拍 e0278 G1／S9 对偶壳 0x6f0f2f00＋event_walk 跳表机读）＝**113/113 SELF-CHECK ALL PASS**。
- 摘要 evidence/summaries/e0291-notifchain2-ev.txt（8527B 纯 LF·探针 sha256 8c89d4026b7cf46411622e46f218603985da5fc2c03ea916b74497ff88cfc99c 21037B）。
- 登记：docs/evidence/e0291.md 取证注记四十五（**注记号让号取四十五〔RENDER-HOST640-EV R262 四十四先落库保号〕**）；.zcode/plans/audio-asset-ledger.md 轮 107 节；docs/tracks/tr-audio.md 前沿行 1:1 替换；docs/EVIDENCE.md E-0291 行增补列合并瘦身两笔（『pooldeep/poolget 三站谱（轮 99/102）』→『pooldeep/poolget（轮 99/102）』＋『宿主/通知链/上游（R261/106/262）』→『宿主/通知链/孪生（R261/106/262/107）』＝格 158→158≤160·段 max 44≤50·CR 397 守恒）。
- builder：.local/audio-notifchain-ev-r106/（recon3/recon4→facts3.json/facts4.json→gen_probe2→blob_build2）自 Game.dll 机械读数注入零手抄；crates/ 零触碰。

## 定谳要点

- 孪生体 extent [0x6f0f3220,0x6f0f32e0) 192B/73 ret_true_pad pre_cc12 sha b7edf13c…ec209＝e0278 C-B30 双恒等 join；尾 ret 零垫直连跳表数据岛＝真界自证（无缝合假界）。
- 机械解＝增量更新条目遍历体 (ecx=实例, [esp+8]=子树基, [esp+0xc]=版本)·ret 8：count 门 [ebx+0x1c]→主环 entry=[ebx+0xc]+off·stride 0x2C（体 B 同构）→kind=[entry+8] cmp 5→跳表 0x6f0f32e0 六路（case2 直跳 skip＝e0278 逐位 join）→五实臂 {0x6f0f2630/0x6f0f2500/0x6f0f27d0/0x6f0f2900/0x6f0f2880}＝e0278 G1 event_walk 臂复用（live extents 53/60/24/14/13 五对拍全等·this 位=实例·case0 第三参恒 0 形差异如实）→各臂版本门 {[entry+0x20]/[entry+0]} vs [ebp+0xc] jb skip＝**按版本过滤增量遍历**→尾调 call 0x6f0f3510(实例,0)。
- 尾调靶 FUN_6f0f3510 [0x6f0f3510,0x6f0f3557) 71B/22 ret_cc9 pre_cc9 extent 新钉。
- census：孪生体 E8 0/**E9 恰 1 站 0x6f0f3313＝shell 0x6f0f3300 尾跳缝**/dw 0＝唯一进入通道＝**C→shell→twin 全链封口**。
- 对偶壳 0x6f0f2f00 [0x6f0f2f00,0x6f0f2f1c) 28B/11 ret_cc4＝0x6f0f3300 逐位孪生形（＋0x108→E9→0x6f0f2e50 event_walk 无版本过滤·跳表 0x6f0f2ee8 六路 live 机读·live 59 条参考形＝e0278 G1 60 条既档承原样·差 1 条如实注记不勘正）＝双壳分派两路遍历·五臂复用·census 恰 1 站 0x6f0f336a＝e0278 G3 join。

## 未决项（沿留移交，轮 107 起）

①尾调靶 FUN_6f0f3510 own-body 逐句（extent 本窗已钉·域窗按需）；②孪生体 entry 条目装载链/写方（{+8 kind,+0xc/+0x10/+0x14,+0x20 版本} 域·注册域窗）；③case 臂深体语义（e0278 深体沿留承原样）；④0x6f0f2e50 event_walk 60/59 条计数差注记（既档承原样）；⑤轮 106 沿留③④⑤＋各轮承原样＋运行期件他机承原样。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_audio_notifchain2_ev.py`：**TOTAL 113 PASS 113 FAIL 0**（首跑 112/113＝S4 跳表对拍切片 6/8 项检查侧笔误·机器读数为准修正零 PIN 值改动·复跑全绿）。
- `--write` 双跑：WRITE-NEW → REWRITE-SAME 同哈希 sha256 47dfd50f6dff54a1777f7c6ccbc1c0efe982e96cedce52341ec036c2179d3559；`--check`：MATCH 同哈希。摘要 8527B 纯 LF（CR 0·LF 85）。
- evidence_index_format（EVIDENCE.md 触及）：`cargo test --workspace --test evidence_index_format` 实跑 **6 passed 0 failed** exit 0（日志 .local/audio-notifchain-ev-r106/index_format2.log·工作树含本窗 E-0291 行两笔合并瘦身态）。
- 全量未跑〔多窗口令〕＝纯取证零码刀无 cargo 行为面；对账与避让：开工 fetch HEAD==origin/main==5112331a2；**班中基点前移两笔** {5112331a2（RENDER-HOST640-EV render R262·注记四十四先落库保号＝本窗让号取四十五）→b576e47f（BATTLE-TAKERPROT-W 对账核转笔·纯任务记录零共享档零占号）}＝与本面零行为交集；盘面他窗在途件（sdbhost20 系 M/audio-hitcc M/render-sdbhost20 M/q2sub 残留）零触碰零卷入；Game.dll sha256 动前一致；sentinel clean。

## 班中事故与配方复用

- gen 期 S4 跳表对拍 6/8 项切片笔误＝facts3 jumptable 含岛尾 2 dword cc·探针取前 6 项对拍＝机器读数为准修正。
- E-0291 行格长手估两次偏差（162/161）＝改 python 机械量字符差后定形『宿主/通知链/孪生（R261/106/262/107）』＝格长断言脚本内置（158≤160·段≤50）。
- 注记号撞号：RENDER-HOST640-EV R262 先落库占四十四＝按先落库保号纪律让号取四十五（新基重核零占用后取号）。
