# AUDIO-TAIL79-EV 任务记录（audio 台账轮 79·2026-12-17·续棒窗）

## 目标
消费轮 78 沿留①余量＝FUN_6f181ae0/0x6f180cb0 两 caller 宿主体级销案（CSpriteUber_ 方法族部分查库发现＝render 域在办面核转勿取）。纯取证零码·零桥 capstone＋PE 直读。

## 对账
- 调度基点 c0f0e588 现读＝开工 fetch HEAD=8215683f（班中五笔 menu/battle/render 先落）→落位前 e7df781f（MENU-MEASURE R452）→blob 构造时再前移 94393a2b（RENDER-MTX17 R147＋BATTLE-MMMOD R458·均零交集）＝audio 台账 blob 全程未变·末节仍轮 78＝取号轮 79 维持零撞号。
- **落位基点勘正（收班补）**＝实际落位基＝**354b212c**（MENU-R453-EV 先落·menu 域零交集）＝首提交 CAS 拒（--base 94393a2b）后按纪律换基 354b212c 重建重试成功＝台账 blob 登记行已如实（354b212c＋换基注记）；本记录对账行与提交消息内「落位基点 94393a2b／e7df781f」系串失真以本段为准＝三共享档 blob 与构造 blob 字节级全等零回滚（amend 一度改写提交消息后因远端已收 dd58e036 而 reset 弃用·tree 不变零丢失）。
- 任务面零被消费；CSpriteUber_ 方法族＝render 域在办面（e0302/e0295/e0332/e0304/e0231 既档在案）＝核转勿取（调度令 render E-0302）。

## 证据 ID 与资源/REA 依赖
- 消费既档：E-0281 轮 78 事实 57（caller census/181e50 deleting dtor/RTTI 绝对 VA 配方）＝零重证；零新 REA job／零新 raw／零新 E-ID（e0281 增补节内新事实编号 59）。
- 桥未用＝全程零桥 capstone＋PE 直读·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台。

## 定谳（e0281.md 增补节·事实 59）
1. **FUN_6f181ae0 [0x6f181ae0,0x6f181b0b) 43B 18 条＝`TAllocatedHandleObjectLeaf<CSpriteUber_>$0IA@@` 类（vt 0x6f96485c）的 scalar deleting dtor**（vt+0 槽在役·dword 恰 1 站＝纯虚分派）＝与 FUN_6f181e50（CSpriteUber_ vt+0·轮 78）逐条同构＝**call 共用 base dtor FUN_6f1811e0＝两 deleting dtor 对称调 base＝析构链闭**＝CSpriteUber_ 的分配句柄叶包装模板类（TAllocatedHandle 系＝轮 61 勘误候选接转语境 join 线索·模型域归属）。
2. **0x6f180cb0＝5B 裸尾跳跳板**（jmp 0x6f1811e0·int3 垫隔离·同族 0x6f180ca0→jmp 0x6f181170）＝引用面 E8/E9/dword 全零＝**增量链接残留跳板孤件**（非宿主体＝沿留「0x6f180cb0 宿主体级」销案＝轮 68 转发桩同口径·运行期间接面归他机）。
3. caller 链闭复核＝6f1811e0 E8 恰 2 {0x6f181ae6·0x6f181e56}＋E9 恰 1 {0x6f180cb0 跳板}＋dword 0＝轮 78 复钉零漂移。
4. 核转＝CSpriteUber_ 方法族（vt+3..+11）＝render 域在办面（E-0302）＝轮 78 沿留①的族部分核转闭。

## 实现范围
evidence/parsers/probe_audio_tail79_ev.py＋evidence/summaries/audio-tail79-ev.txt 两新件＋docs/evidence/e0281.md 增补节（BLOBFILE 自 HEAD blob 94393a2b 纯 LF 尾追加·显式 --base）＋台账轮 79 节（同口径）＋docs/tracks/tr-audio.md 前沿行 1:1 锚替换（11 行守恒）＋本任务记录新件；EVIDENCE.md/TRACKS.md 索引 token 零触碰；evidence_index_format 未跑＝索引表零触碰；crates/ 零触碰；工作件留 .local/audio-tail76-ev/（recon10–11/build_blobs79/增量文本）不入仓。

## 验证结果（定向；全量未跑〔多窗口令〕；纯取证零 crates 无 cargo 门）
探针 18/18〔首跑 3 红全自身钉值抄错＝call rel32 浮动段/两跳板串对调·机器读数为准逐笔修正〕＝--write 双跑同哈希 sha256 `a7a1da00e9c9ba75aeb0453e1ecb00b72de0a5f5356a10330111c27cd132c9db`＋--check 复跑 19/19（含 summary_hash）；摘要 11 行纯 LF；S0 sha 门＝基准哈希核符。

## 未决项（沿留移交·轮 80 起）
①CSpriteUber_ 方法族＝render 域在办面（E-0302·核转勿取）；②uc sim1 干净复跑＝内存富余窗；③轮 69/70 沿留接转（FUN_6f13c6f5＝模型域／FUN_6f133580＝枚举域／轮 61 勘误候选三件＝e0336·e0250 归属窗）；④孤体子图运行期判别＝运行期他机；⑤TAllocatedHandleObjectLeaf 模板族全谱＝模型域按需。

## 适用范围
Game.dll e04d1716…0c3a 静态字节。
