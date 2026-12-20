# AUDIO-NOTIF9-EV 任务记录（audio 台账轮 115·2026-12-20）

## 身份
- 窗：AUDIO-NOTIF9-EV 取证窗（audio 线·调度派工新窗·GLM-5.3-Flash）
- 调度基点：7ad216e9d（开工 fetch HEAD==origin/main 一致）；班中基点前移四笔 fb626a8cc→82993a2a7→ea6dde866→b32073235（RENDER-PADBAND-EV render R275＝注记六十二被其占＝让号三改六十三＋E-0291 行被其改写＝迁移锚现读重做），与本面零行为交集；落位基点 b32073235（共享档 blob 构建基·显式 --base）
- 任务面：轮 111 节沿留⑨「0x6f0f33c0/0x6f0f38f0/0x6f109f60/0x6f0f3180/0x6f105f10 own-body＝按需域窗」＝e0291 增补注记五十四；五件 own-body 逐件 extent＋全 SEQ＋census 三通道＋机械解落档（0x6f105f10 边界收敛裁定成立＝不硬拆条款未触发）

## 证据 ID 与依赖
- join 基准（查库先行·零新 REA job）：e0291 注记五十四（轮 111 AUDIO-2D30-EV·da74b93ef）OUT_B/OUT_D/OUT_E 三出站 callee 形机锚＋B33C0 双站 PIN＋ANCHORPIN 交错对 2（0x6f960f54→0x6f105f10）既钉；注记五十一（轮 110）CALLEES['6f109f90'] 形机锚；轮 108 [0x6fbc5fb0] mgr 单例既钉；轮 106 B 0x6f035cc0 段删除原语同族参照
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致）
- 新取证产出（本窗·落 docs/evidence/e0291.md 取证注记六十二）：五体 own-body 100 条 SEQ＋census×5＋CPrRelation vt 0x6f9527c8 走链解码（COL 0x6fa6c42c/TD 0x6fb7ad88）＋IAT memmove/Storm!#403 两机读＋11 宿主谱＋孪生体恒等对拍＋新登记 callee extent {0x6f1a76f0 153B/63·0x6f1205ce 408B/70·0x6f1a6fd0 22B/7 全 SEQ}

## 实现范围（纯取证零码）
- 零 crates·零 War3.exe 启动/attach/运行期探针·零视觉判读·零 unicorn/执行台·零新 REA job
- 落档：docs/evidence/e0291.md 注记六十二＋.zcode/plans/audio-asset-ledger.md 轮 115 节＋docs/tracks/tr-audio.md（前沿 115 置顶·轮 114 行保留次位＋可写刀⑨挂载）＋docs/EVIDENCE.md（E-0291 行增补列＝索引行迁移一笔〔前三段迁 e0291 注记六十三「索引行迁移」节·承载＝注记四十二/四十四/四十七/四十八/五十/五十二/五十五/五十三/五十六/五十七/五十八/五十九十二节头＋audio 轮 106–109 四节头在档机械核·格内「余见档（迁档 12-20 轮 115 注记六十三节）」＝E-0008 先例形〕＋尾段「NEIGH7/BAND12/PADBAND/NOTIF9（轮 114/115·R272/275）」＝格 157→71≤160 实测回填）
- 五体机械解：①0x6f0f33c0＝数组段删除/收缩原语（IAT MSVCR120!memmove·上游双通道 {体 B 出口＋0x6f0f3420 薄壳清空包装}）②0x6f0f38f0＝通知广播遍历形（slot4 逐结点虚调＋0x40 节流 call [arg+0x24]·唯一 caller 0x6f0f2454）③0x6f109f60＝会话收尾三域重置（CPrRelation vt slot3 虚方法·E8 恰 11 站谱）④0x6f0f3180＝双链头插形（E8 恰 2·第二站宿主 0x6f0f2b80 同编排形·次体 +0x50 转发垫）⑤0x6f105f10＝CDynTable<CSiRequest> 元素删除形（'delete' 四参＋Storm!#403 包装·dw 恰 1＝0x6f960f54 既钉零漂移 join·孪生体 0x6f105f40 18 条 SEQ 恒等）

## 验证结果
- 探针 evidence/parsers/probe_audio_notif9_ev.py：**109/109 SELF-CHECK ALL PASS**；--write（WRITE-NEW→REWRITE-SAME）＋--check MATCH 三跑同哈希 sha256 c079ac36e17d0d55f2c25d539eb0127e97f81ec792934a24fa6b92cd9687d49e；摘要 evidence/summaries/e0291-notif9-ev.txt 13420B 纯 LF；探针 43360B sha256 ec10774f92becfb326f3b509d4c2ff4f2aed06d4548069bffe7d9aa38e540bd9
- 期望值独立转录自 facts.json/facts2.json 机械读数（recon×4→gen_probe＋template 自 Game.dll 注入零手抄）；生成期检查侧红六笔全 builder 侧，机器读数零改动
- evidence_index_format 实跑（新 blob 回灌工作树后·跑前跑后 EVIDENCE.md sha256 对拍）
- **全量未跑（多窗口令）**：纯取证零码，无 cargo 行为面

## 未决项／沿留移交（轮 116 起·按需域窗）
1. 0x6f1a76f0 own-body 逐句（E 体前置 153B/63·本窗 extent 新登记）
2. 0x6f1205ce own-body 逐句（G 体删除原语 408B/70 Storm!#403 包装·head ff25 机读既钉）
3. 0x6f1a72f0 own-body（G 析构链桩 callee）
4. 0x6f0f3160 own-body（+0x50 垫靶）
5. 0x6f0f2b80/0x6f0f3420 两新站宿主 own-body 逐句（extent＋站对齐本窗已钉）
6. [arg+0x24] 节流回调载体域语义＋[0x6fbb81d4] 全域读值语义＝注册域窗沿留
7. 体 B 元素类运行期归属＝他机承原样
8. 11 宿主 own-body 逐句（0x6f10b/d 段九宿主＋0x6f11dcb0）＝按需域窗
9. 0x6f109f90 own-body（轮 113 清单③承原样·slot4 形机锚既档 join）
10. 运行期虚调分发通道＝他机承原样

## 对账与红线复核
- 对账：五体命中集新旧 blob 逐点恒等（4/4/4/4/2 处全引用级）＝任务面未被消费实锤；姊妹窗轮 114/注记五十九/六十/六十一同班三窗先落库＝让号互认（台账轮 115＋注记六十二零占用四处核·worldrender R115 异台账甄别）
- 盘面他窗在途件（sdbhost20 系 M/audio-hitcc M/ability_override 系 M+??/q2sub 残留）零触碰零卷入
- sentinel：clean；零 git add -A/裸 commit；共享档 BLOBFILE 显式 --base
- 工作件留 .local/notif9-ev-r115/（recon×4·facts×2·gen_probe·template·fix_dw·sec4·patch_texts·build_blobs·blob×4·日志）不入仓
