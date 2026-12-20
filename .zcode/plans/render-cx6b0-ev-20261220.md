# RENDER-CX6B0-EV 任务记录（2026-12-20）

- **窗口身份**：war3rs render 线取证窗（ZCode 派工·GLM-5.3-Flash），render 台账 R258＝R257 节沿留移交③兑现。前身窗 sess_4af68b6c（LOCKVT 世系三棒 R255 对账核转 61073e85b＋R256 壳上游谱 aaf3b8ef3＋R257 虚表槽证伪 2ea72b82a）已落库收班且续棒满 3 次，本窗＝调度派工新窗接替锁域面；其留盘件零触碰零继承。
- **目标**：cx_6b0 0x6f1576b0 own-body 逐句语义（R257 新钉孤置根第六件·shape 带界→本窗读法落档）。取证窗只铺本面，零行为代码。
- **证据 ID / 依赖**：E-0291 域；R257/R248/R249 三 committed 探针 PIN（probe_render_lockvt_ev.py／probe_render_leasedeep_ev.py／probe_render_leasedeep2_ev.py）ast 直读为 join 基准＝零手抄；e0291 取证注记十四（R243）/十五（R244）/十七（R245）/二十一（R248）/二十二（R249）/三十四（R257）既档节；源＝Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（testdata\WarcraftIIIFrozenThrone\，动前实跑一致，探针 S0 断言）。零新 REA job（查库先行：六出向 callee own-body 全既档＝引用即闭；空洞＝读法面，本窗钉出）。
- **实现范围**（落档不落码）：①cx_6b0 全 24 条逐句语义＝A 单元「entry 写入→放全局 CS→拿对象 CS→高位旗置位」直连编排层（零 jcc 全线性·ret 8）＋五 E8 站逐句归容（站∈init块A/h850/Leave 尾块/s_77e0/f70 各自既档 census，PIN 逐位 join）；②h850 传参映射机读闭合（edx=tid→[ebp-4]→entry[+4]·栈参 1→neg/sbb→bit30 打包·arg1 raw→entry[+0xc]·arg2&0x3fffffff→entry[+0x10]·entry[+0]=tick·自由链推进·返 eax=idx·旗A==0 支 trace+过期扫描返 0）；③R248 B① 位形打包站读法精化勘正（站 0x6f15789b=raw arg1·打包站 0x6f15785b→[+0x10]·历史节原文不回改）；④差分 orb_7e0（R249 既档）前段逐位同构（esi/edi 镜像）·后段分叉（7e0=0x6f158910 域外转发＋败支回退／6b0=EnterCS 直连零分支）＝R257 沿留②引用即闭核就此闭合；⑤沿留移交（R259 起）＝惰建门 0x6f157790 own-body／node 链×旗A 自由链交织全模型／0x6f174d40 域外转发语义／cx_6b0 孤置运行期可达性／R257 沿留④⑤承原样。
- **未决项**：①惰建门 0x6f157790 体级（Enter 形推断＝m1/装配体/垫对域级配对形既档·本体未档＝沿留①锁域窗）；②h850 内 [node+0] 链与 entry[+8]/旗A 链交织的数据结构全模型（站级机读在档·链结构域窗＝沿留②）；③0x6f174d40 语义（域外·R249 沿留承原样）；④cx_6b0 入向零的运行期可达性（死代码候选·承运行期他机·R257 沿留①承原样）；⑤arg1/arg2 来源不可知（入向零＝孤置根边界 UNPROVEN）。
- **验证结果（实际输出）**：
  - `python -I evidence/parsers/probe_render_cx6b0_ev.py`（首跑）→ 生成期检查侧红 6 笔全索引笔误（E8 站数漏 0x2f／mnemonic-op 索引错位×4／i_ed0 头索引错位）＝修检查侧零钉值改动（机读为准）。
  - 修复后 `--write` 双跑 → 两跑同输出 `115/115 SELF-CHECK ALL PASS`＋`write: …render-cx6b0-ev.txt sha256=b96a542244d44139a12909b5080060830beaf2bf1a03528813bde217b0cc93ba (5694 B)`；`--check` 复跑 → `check: SAME sha256=b96a542244d44139`＋`115/115 SELF-CHECK ALL PASS`。
  - 探针自身 sha256＝d555c3ce60e5e09ffd4e1941090316618ccfb159f33f2e319f7f6f65423eb17e（23008B）。
  - R257 既档探针活读复核：`python -I evidence/parsers/probe_render_lockvt_ev.py --check` → `check: SAME`＋`69/69 SELF-CHECK ALL PASS`（cx_6b0 本体 SEQ/shape 本窗会话内二次机械复核）。
  - 共享档 blob 构造：`.local/cx6b0-ev-r258/build_blobs.py` ALL BLOBS OK（e0291 尾追加 delta 8509B 纯 LF；台账 R258 节 delta 6663B；tr-render 前沿 R258 前插 delta 2460B·未触区恒等；EVIDENCE.md E-0291 行增补列格 157→148≤160·段全≤50·CR 397 守恒·恰一行差恰一格差·管道数守恒）。
  - evidence_index_format：见下节实际输出（EVIDENCE.md 触及必跑）。
  - **全量未跑〔多窗口令〕**；本刀纯取证零 crates，无 cargo 面（仅 evidence_index_format 定向）。
- **对账**：调度基点 172d50ef9 一致；台账末节现读 R257 取 R258（「第258轮」零占用）；「取证注记三十五」零占用；件名谱 cx6b0 ls-files 零占用。班中基点前移两笔 {25c4c3e0c＝BATTLE-STARTORCH-EV battle 台账 R599·E-0335 行；6c43c630d＝MENU-FRONTGATE-EV menu 台账 R531·本地未推叠顶·E-0271 行瘦身}＝两笔与本面零交集（E-0291 行行级不相交）＝共享档 blob 自本地 HEAD 现读重建·显式 --base·未推提交随带无害〔形态⑰⑱ 先例〕。盘面他窗在途件（sdbhost20 两 M·audio-hitcc M·q2sub ??）零触碰零卷入；crates/ 零触碰；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台。
- **账目**：docs/evidence/e0291.md（取证注记三十五）＋.zcode/plans/worldrender-parity-ledger.md（R258 节）＋docs/tracks/tr-render.md（前沿 R258 置顶）＋docs/EVIDENCE.md（E-0291 行增补列四 token 日期瘦身「12-20 R243/R244/R245/256→R243/R244/R245/256」＝承载=台账 R243/R244/R245/R256 节头（2026-12-20）在档机械核＋尾 token「；CX6B0 逐句（R258）」）＋evidence/parsers/probe_render_cx6b0_ev.py＋evidence/summaries/render-cx6b0-ev.txt（两新件 PATH=blobfile 等号形）＋本任务记录（工作树形）＝工作件留 .local/cx6b0-ev-r258/（build_blobs.py·blob×4·msg·iso 隔离树·日志）不入仓。
- **收尾**：提交用 window_stage（sentinel --fix 先行·等号形·显式 --base）；push 后 origin==HEAD 复核；本刀落库即收班不自任接续〔落库即补位制〕。调度检索锚：本提交哈希或台账 R258 节「cx_6b0 逐句」句核落库。

## 续跑令核转笔（2026-12-20·同日）

- 调度续跑令「本窗已停轮，任务面未见落库提交」对账＝**调度快照陈旧**（同 AUDIO-REGCHAIN2 d7958d1d7／S55RETRIG 4c27bf96d／FLAPMODEL 88d42a67e／BATTLE-PANELDEEP-EV 51af2b34c 先例形）＝fetch 后本地 origin/main==6fffac293 包含本刀提交 b995594f4（`git merge-base --is-ancestor` 实证 **ANCESTOR_YES**）＝本窗任务面（R257 节沿留③＝cx_6b0 0x6f1576b0 own-body 逐句语义·render 台账 R258）已完整落库推远。
- 核验读数七面（origin/main blob 机械核）＝①render 台账「## w44 第258轮（2026-12-20）：RENDER-CX6B0-EV」节头＋检索句「R257 沿留③就此闭合」在档·「第259轮」零占用＝②探针/摘要 origin/main 哈希 SAME {probe d555c3ce60e5e09f…／summary b96a542244d44139…}＝③e0291.md 取证注记三十五节头在档（注记三十六未被取）＝④EVIDENCE.md E-0291 行「；CX6B0 逐句（R258）」token 在档＝⑤tr-render.md 前沿 R258 行在档＝⑥本刀之后唯一新笔 6fffac293（AUDIO-SILENCECAS-W audio 轮 100·music_cascade.rs 落码）与本面零回滚实证：其对 E-0291 行只动**开发列**（消 R243 旧段＋尾加「静音级联模型落码（12-20 轮 100）」）·本窗**增补列逐字保留**；e0291.md +44 行＝audio 域尾追加不动注记三十五；台账/tr-render/探针/摘要四件 diff 零触碰＝⑦盘面残留（sdbhost20 两 M／audio-hitcc M／q2sub ??）全为他窗在途件零触碰零卷入＝本窗零残留。
- 班中环境注记＝fetch TLS transient 三度（同 [[war3rs-git-proxy-tls-direct-push]] 瞬态形态；本地 origin/main ref 由同机他窗 fetch 更新·ANCESTOR 判定与 blob 核验不受影响；push 走重试环）。
- **任务面完整闭合·零可做零行为收班**＝沿留移交（R259 起·按需域窗）五件承台账 R258 节移交行原样＝全量未跑〔多窗口令〕＝账目＝本任务记录续笔 .zcode/plans/render-cx6b0-ev-20261220.md（工作树形·唯一落库件·本窗独占）＝检索锚：本笔按提交哈希（本提交）或任务记录「续跑令核转笔」节核落库＝提交后收班。

## 第二道同文案续跑令对账注记（2026-12-20·同日·续跑到限 ×2）

- 调度第二道同文案续跑令（同引陈旧基点）自查＝机械核符三件全符＝①主刀 b995594f4 与核转笔 a5adf7261 双双 `merge-base --is-ancestor` 实证 ANCESTOR_YES（origin/main==8b09ebdaa 现 读）＝②面完整性 origin/main blob 复核全绿 {render 台账 R258 节头＋检索句「R257 沿留③就此闭合」／e0291 注记三十五／E-0291 行「；CX6B0 逐句（R258）」token／tr-render 前沿 R258 行／探针 probe_render_cx6b0_ev.py 与摘要 render-cx6b0-ev.txt 哈希 SAME d555c3ce…·b96a5422…}＝③刀后新笔 8b09ebdaa（MENU-FRONTGATE-EV 续跑令核转笔）对本窗六面件 diff 零触碰（空 diff 实证）＝盘面 cx6b0 谱残留零。
- 班中基点前移两笔注记＝8b09ebdaa（FRONTGATE 核转笔·origin 已推）＋e7bd7ebb7（BATTLE-READYCALLEE-EV battle 台账 R600·本地未推叠顶·battle 域文件与本面零交集＝随带无害〔形态⑰⑱ 先例〕）＝本笔提交按本地 HEAD 现读收班。
- **停发判据（调度侧）＝render 台账末节现读 R258 ≥ 本任务书基点 R257 且「cx_6b0 逐句」检索句在档＝本面已闭，同文案续跑令可停发**；若调度仍见「无落库」，按 [[war3rs-git-proxy-tls-direct-push]] 假象形核 push 日志行与 origin/main 跟踪引用。
- 零可做零行为收班＝本注记为本笔唯一落库件（一档多笔形·工作树形）＝世系 b995594f4（主刀）→a5adf7261（核转笔一）→本笔（对账注记二）＝检索锚：本提交哈希或任务记录「第二道同文案续跑令对账注记」节核落库＝提交后收班。
