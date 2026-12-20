# AUDIO-NOTIFCHAIN-EV 任务记录（audio 台账轮 106·纯取证零码·2026-12-20）

## 目标

audio 台账轮 105 节沿留移交①（e0291.md 取证注记三十九沿留①）「通知链三体 0x6f038a60/0x6f035cc0/0x6f0f3320 own-body」体级取证：三体 extent/签名/全 SEQ 逐句/机械解/caller census/通知链全链模型落档（落档不落码）。零桥 capstone＋PE 直读，零新 REA job。

## 证据 ID 与资源依赖

- 承接：docs/evidence/e0291.md 取证注记三十九（轮 105 AUDIO-SHORTTAG-EV）沿留移交①；轮 99/102/103 PIN 链（probe_audio_pooldeep/poolget/regchain2_ev）；docs/evidence/e0239.md（AGILE_TYPE_DATA 节点布局/raw-b 读法/raw-c g 创建体/boot 'aga+'）；docs/evidence/e0211.md（L1294 表布局/L737 join）；docs/evidence/e0319.md（C29 FUN_6f038b20 96B/26 借出链 join）；docs/evidence/e0310.md:603（0x6f02fbf0 引用）；docs/evidence/e0278.md C-B30（孪生体 0x6f0f3220 [0x6f0f3220,0x6f0f32e0) 73 条·[def+0x58] 链·尾调 0x6f0f3510）；evidence/summaries/e0231-timerev2-static.txt:1192（0x6f035d0c 站）；evidence/summaries/objdata-ev-reconcile-20261214.txt:53（FUN_6f038b20 sha 35e96c08…141a）。
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致·探针 S0 断言）。
- 查库先行（grep docs/evidence/＋evidence/summaries/）：三体均语义级/调用方级在档（e0239/e0319/e0278/e0231），own-body extent/SEQ 全零在档＝空洞成立；本窗补洞。

## 实现范围（落档面）

- 探针 evidence/parsers/probe_audio_notifchain_ev.py（S0 基线＋PIN 链 import／S1 三体 body facts PIN／S2 三体全 SEQ 111 条机读落档／S3 体 A 机械解 21 站＋edx 死参机验＋边界自证／S4 体 B 机械解 27 站＋IAT memmove＋e0231 站 join／S5 体 C 机械解＋shell 0x6f0f3300 全 11 条＋E9 缝→孪生体 join／S6 caller census 三通道＋FUN_6f038b20 extent/sha 双 join／S7 短标签 caller 形 live join／S8 IAT 名面）＝**124/124 SELF-CHECK ALL PASS**。
- 摘要 evidence/summaries/e0291-notifchain-ev.txt（10235B 纯 LF·探针 sha256 287dbc5ca969392dac8c113035de6a48274f127f0fc52d41a757906732e1c388 24709B）。
- 登记：docs/evidence/e0291.md 取证注记四十三（**注记号让号取四十三〔RENDER-OCC390-EV 四十二先落库保号〕**）；.zcode/plans/audio-asset-ledger.md 轮 106 节；docs/tracks/tr-audio.md 前沿行 1:1 替换；docs/EVIDENCE.md E-0291 行增补列尾 token「；通知链三体（轮 106）」（格 145→158≤160·段 max 44≤50·CR 397 守恒）。
- builder：.local/audio-notifchain-ev-r106/（recon1/recon2→facts.json/facts2.json→gen_probe→blob_build）自 Game.dll 机械读数注入零手抄；crates/ 零触碰。

## 定谳要点

- 三体 extent：A [0x6f038a60,0x6f038acd) 109B/47 ret_cc3 pre_cc1；B [0x6f035cc0,0x6f035d1b) 91B/42 ret_cc5 pre_cc4；C [0x6f0f3320,0x6f0f3349) 41B/22 ret_cc7 pre_cc4（e0278『尾 0x6f0f3510』＝尾调站非 extent 终点）。
- 体 A＝节点→[+0x6c] 惰性类型数据对象原语（ecx=tag 唯一消费参·**edx 输入死参机验**）；体 B＝数组段删除原语（元素 0x2C·基 [+sub+0xc]·计数 [+sub+0x1c]·IAT 0x6f94e46c＝MSVCR120.dll!memmove 机读·e0231 站 join）；体 C＝活实例链遍历通知体（[this+0x58] 链·逐实例 call shell 0x6f0f3300→eax+=0x108 子树改写→E9 0x6f0f3313→0x6f0f3220 孪生体·版本过滤 [ebp+0xc]=[mgr+4]）。
- caller census：A E8 恰 2（0x6f030a53 短标签 join·0x6f038b30∈FUN_6f038b20）；B E8 恰 4；**C E8 恰 1＝短标签通知链独占**；shell/0x6f038e50 各恰 1 独占；五目标 E9/dw 全零＝纯直调封口。
- 全链模型：gen slot7 返值→A（冲突旗死参）→[td+0x124]≠0 →B 剪除子树首段→gen slot8→冲突旗≠0 →C 逐活实例通知→gen slot1；冲突旗三早退 idx152/156/165 机读。

## 未决项（沿留移交，轮 106 起）

①孪生体 0x6f0f3220 own-body 逐句（e0278 C-B30 站级在档·体级 SEQ 空洞·域窗按需）；②0x6f0f3510 own-body（孪生尾调）；③体 B 非短标签 caller 三站 {0x6f035d50/0x6f0362e3/0x6f0f246c} 宿主归容；④[td+0x124] 待删数域写方（注册域窗）；⑤[mgr+4] 版本域写方/语义（AGILE 管理器运行期面·他机承原样）；⑥轮 105 沿留②④＋各轮承原样。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_audio_notifchain_ev.py`：**TOTAL 124 PASS 124 FAIL 0**（首跑即绿·此前 9 红全检查侧＝pS 变量名硬编码·生成期 gen assert 另拦 shell 索引错位/裸 % 转义三笔/区间判断笔误·机器读数为准零 PIN 值改动）。
- `--write` 双跑：WRITE-NEW → REWRITE-SAME 同哈希 sha256 cc813dc7cb5c181d65311119d0bca86227808739fdf15a0ebcb2a3e2af3ffaf0；`--check`：MATCH 同哈希。摘要 10235B 纯 LF（CR 0·LF 124）。
- evidence_index_format（EVIDENCE.md 触及）：`cargo test --workspace --test evidence_index_format` 实跑 **6 passed 0 failed** exit 0（日志 .local/audio-notifchain-ev-r106/index_format.log·工作树含本窗 E-0291 行编辑态）。
- 全量未跑〔多窗口令〕＝纯取证零码刀无 cargo 行为面；对账与避让：班中基点前移四笔 {f6e481e84→c7ec9ea69→b18f8e562→63ba6b59e}＝与本面零行为交集；盘面他窗在途件（sdbhost20 系 M/audio-hitcc M/render-sdbhost20 M/q2sub 残留/takerprot-w ??）零触碰零卷入；Game.dll sha256 动前一致；sentinel clean。

## 班中事故与配方复用

- Git Bash heredoc 吞反斜杠（已知记忆坑）再现行：python 补丁含 "\n" 字面量经 stdin heredoc 失真两次——补丁一律改走 Write 落脚本文件或 Edit 工具（既有配方）。
- gen 期 assert 拦截（机器读数为准）：shell SEQ 索引手钉错位（idx7 pop/jmp8/pop9/ret10）＝机器读数修正。
- 注记号撞号：c7ec9ea69 先落库占四十二＝按先落库保号纪律让号取四十三（核对零占用后取号）。
