# AUDIO-NOTIFCHAIN3-EV 任务记录（audio 台账轮 108·纯取证零码·2026-12-20）

## 目标

audio 台账轮 107 节沿留移交①（e0291.md 取证注记四十五沿留①）「尾调靶 FUN_6f0f3510 own-body」体级取证：extent 四重恒等/签名/全 22 条 SEQ 逐句/机械解/转发垫 0x6f107f80 新钉/caller census/族形 census 落档（落档不落码）。零桥 capstone＋PE 直读，零新 REA job。续棒令受理（取证窗身份·同会话续棒第 2 次满 2，前身＝本会话 AUDIO-NOTIFCHAIN2-EV 轮 107 已落库 f4b86aa61 收班）。

## 证据 ID 与资源依赖

- 承接：docs/evidence/e0291.md 取证注记四十五（轮 107 AUDIO-NOTIFCHAIN2-EV）沿留移交①；轮 99/102/103/105/106/107 PIN 链（probe_audio_notifchain2_ev←notifchain←shorttag←poolget←pooldeep←regchain2）。
- 既档 join（查库先行·骨架引用即闭）：docs/evidence/e0278.md:1315/1435/1415（尾调 FUN_6f0f3510(this,0)／『增量尾处理体』域词／Ipse 归属承原样）＋:299（双掩码对空哨兵同形）；e0269.md:65（RNG 单例＝*0x6fbc5fb0＝JASS 会话管理器对象首域）；e0211.md:481/852/972（[0x6fbc5fb0] 既档钉＋+0x254=0x6f0307e0 Z7 覆写域）。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致·探针 S0 断言）。
- 查库先行：0x6f0f3510 全库仅引用级＝own-body extent/SEQ 空洞成立；转发垫 0x6f107f80 零在档＝本窗新钉。

## 实现范围（落档面）

- 探针 evidence/parsers/probe_audio_notifchain3_ev.py（S0 基线＋PIN 链 import／S1 extent 四重恒等 join＋边界／S2 全 22 条 SEQ 机读落档／S3 机械解逐位钉／S4 转发垫 0x6f107f80 新钉＋census 五站／S5 census 封口＋轮 107 live join／S6 族形 census 四联同构体）＝**52/52 SELF-CHECK ALL PASS**。
- 摘要 evidence/summaries/e0291-notifchain3-ev.txt（4348B 纯 LF·探针 sha256 ad271dc77f1d68f4c3e45be3bd2d32152d77a1a1cc7ebc1ce152c45adc91ab33 13253B）。
- 登记：docs/evidence/e0291.md 取证注记四十六（占用核零后取号）；.zcode/plans/audio-asset-ledger.md 轮 108 节；docs/tracks/tr-audio.md 前沿行 1:1 替换；docs/EVIDENCE.md E-0291 行增补列合并瘦身一笔（『宿主/通知链/孪生（R261/106/262/107）』→『宿主/通知链纵深（R261–262/106–108）』＝格 158→157≤160·段 max 44≤50·CR 397 守恒）。
- builder：.local/audio-notifchain-ev-r106/（recon5→facts5/facts6→gen_probe3→blob_build3）自 Game.dll 机械读数注入零手抄；crates/ 零触碰。

## 定谳要点

- 尾调靶 extent [0x6f0f3510,0x6f0f3557) 71B/22 ret_cc9 pre_cc9 sha 7e3124b6…e75c＝轮 107 extent PIN 四重恒等 join。
- 机械解＝**增量尾处理派发体**（e0278 域词承原样·Ipse 归属承原样）：(ecx=实例, [esp+4]=尾调实参恒 0)·ret 4＝空门→实例 {+0x14,+0x18} 双域装载栈 8B 对／空→**双 −1 哨兵**（e0278:299 同形 join）→**ecx=[0x6fbc5fb0]＝JASS 会话管理器对象指针**（e0269:65/e0211 既档钉·引用即闭）→call 0x6f107f80(3,&对,实参)。
- **转发垫 0x6f107f80 新钉**：28B/11 ret_cc4＝eax=[ecx+0x254] 槽读（e0211:972 既档 join＝+0x254=0x6f0307e0 Z7 覆写域）→空槽 ret 0xc＝fastcall→thiscall 转发＝派发至 [[JASS 会话单例+0x254]]＝census E8 恰 5 站。
- census 封口：尾调靶 E8 恰 1 站 0x6f0f32d3＝**孪生体尾调独占**（轮 107 live join·idx67 站逐位）·E9/dw 0＝**twin→尾调靶单通道封口**；链全模型＝孪生版本过滤遍历毕→逐实例尾调→域对/哨兵→转发垫→**通知链下游终端＝JASS 会话管理器派发站**。
- 族形 census＝**0x6f0f34 系四联同构派发体族** {0x6f0f3470/0x6f0f34c0/0x6f0f3510/0x6f0f3560} 各 71B/22 ret_cc9·间隔 0x50·常量变体（push 2/push 3 机读）＝wrapper 五站四站落族体＋0x6f10ab5c 站沿留。

## 未决项（沿留移交，轮 108 起）

①0x6f107f80 转发垫五站宿主归容（0x6f10ab5c 站·域窗按需）；②0x6f0f34 系族四体常量差异逐句（族域窗按需）；③[[JASS 会话单例+0x254]] 派发靶 0x6f0307e0 own-body（e0211:972 既档·Ipse/事件总线归属窗承原样）；④实例 {+0x14,+0x18} 域写方（注册域窗）；⑤轮 107 沿留②③④＋各轮承原样＋运行期件他机承原样。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_audio_notifchain3_ev.py`：**TOTAL 52 PASS 52 FAIL 0**（gen 期检查侧四笔全 builder 侧＝裸 % 转义三笔/pW 变量名/S1 cc 墙 18B 手误改 9B＝机器读数为准零 PIN 值改动）。
- `--write` 双跑：WRITE-NEW → REWRITE-SAME 同哈希 sha256 7e4a479b2a02f3857d5c4e2d501d5b40a666d50804c034594915f686c62caead；`--check`：MATCH 同哈希。摘要 4348B 纯 LF（CR 0·LF 31）。
- evidence_index_format（EVIDENCE.md 触及）：`cargo test --workspace --test evidence_index_format` 实跑 **6 passed 0 failed** exit 0（日志 .local/audio-notifchain-ev-r106/index_format3.log·工作树含本窗 E-0291 行合并瘦身态）。
- 全量未跑〔多窗口令〕＝纯取证零码刀无 cargo 行为面；对账与避让：开工 fetch HEAD==origin/main==5c4ffdbb9；**班中基点前移三笔** {f4b86aa61→5c4ffdbb9（BATTLE-OVR340-EV battle R607·E-0335 行异行零冲突）→7edbb14cf（MENU-FRONTGATE6-EV glue R536·E-0271 行异行零交集）→3e8089f1b（FRONTGATE3 续棒纯任务记录笔·零共享档零占号）}＝与本面零行为交集；盘面他窗在途件（sdbhost20 系 M/audio-hitcc M/render-sdbhost20 M/q2sub 残留/frontgate5 系 ??）零触碰零卷入；Game.dll sha256 动前一致；sentinel clean。

## 班中事故与配方复用

- gen 期裸 % 转义三笔＋pW 变量名硬编码（pS 坑同族）＝既有配方（pinlines var 参数）复用修正。
- S1 cc 墙 18B 手误（实为 cc9 后接 0x6f0f3560 序言）＝机器读数为准修正。
- E-0291 格长手估两次偏差（165/161）＝python 机械量字符差定形『宿主/通知链纵深（R261–262/106–108）』＝格长断言脚本内置（157≤160）。
- heredoc 吞反斜杠/引号坑再现＝补丁一律 Write 落脚本文件（既有配方）。
