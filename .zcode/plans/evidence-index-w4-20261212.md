# EVIDENCE-INDEX-W4 任务记录（2026-12-12）

## 目标

EVIDENCE 索引欠行补登（续 INDEX-W3 `c4c38fca` 基线）＋docs/TRACKS.md 总览指针行同步。纯登记面：零 REA job、零新 E-ID 取证（E-0340 行登记＝对已落库详情档建索引行，非新取证）、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 开工对账（现读为准）

- 基准哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；哨兵 clean（开工 HEAD `5d4257d8`）。
- 规则文档全读：AGENTS.md／docs/EVIDENCE.md（登记格式节＋索引全表）／docs/CONVENTIONS.md／docs/TRACKS.md／回归锁 `crates/war3/tests/evidence_index_format.rs`（split_top_segments 与格上限算法同源复刻进补丁脚本）。
- 欠行判定链（W1 acc0b428/W2 6d962076/W3 c4c38fca 配方）：`git diff --stat c4c38fca..HEAD -- docs/evidence/` 穷尽＝e0231(+24)/e0250(+7)/e0279(+88) 三档；索引行窗口码 grep（WSIM-EV11/AUDIO-EV7/AUDIO-W7）全零命中。
- 简报所列「E-0287 消费注记四／E-0240 勘误登记二／E-0247 对拍注记一」盘面核验＝INDEX-W3 已补齐零余量（E-0287 行 PREFS-BAND-W token 在、E-0240 行 PROBE-E0247-W 勘误登记二在、E-0247 行 WSIM-W7 勘误注记一＋PROBE-E0247-W 对拍注记一均在）。
- 班中无详情档写入的窗口零欠行：02eeb989（PAUSE-PLAY-FIX-W 测试基线同步）/db44bfd5（STYLE-FIX-W）/44ba07d0（RUSTFMT-RESTORE-W）三窗 docs/evidence 零触及＝无 token 可引不登。

## 欠行清单与补登内容

### 基线内欠行（c4c38fca 后本班前已落库，第一批补丁 patch_index_w4.py）

1. E-0231 增补列＋`WSIM-EV11 WS31＝沿留全谱清账·双阈值源定谳（12-12）`（e0231.md 增补 WS31 节，f22ffcbd）。整格 149→133：旧段裸 token 压缩（WSIM-W7 勘误注记一／WSIM-W8 勘误注记二去日期去空格、WSIM-EV10 WS30 收关键词为裸 token，日期与事实正文在 e0231.md 各节头）。
2. E-0250 增补列＋`WSIM-EV11 对账注记（12-12）`（e0250.md ε 槽读法对账节，f22ffcbd）。整格 156→135：最旧两段裸 token 化（增补六=B5（…）→增补六=B5；消费七=B6写码刀（…）→消费七=B6）。
3. E-0279 开发列＋`AUDIO-W7消费注记八`（e0279.md 消费注记八节，5d4257d8）。整格 99→93：TEAMCOLOR-W/AUDIO-W4 两段收关键词保日期（w44㉕ 保）。
4. E-0279 增补列＋`AUDIO-EV7增补⑲①-⑤SM原语X槽`（e0279.md 增补⑲①-⑤ 五节，147ee883）。整格 132→154，零压缩直加。

### 班中收班窗增量欠行（W3 配方①转补登，第二批补丁 patch_index_w4b.py）

收班前 git log 前移复核命中：HEAD `5d4257d8`→`34723405`（BATTLE-NATIVE-EV）→`02699635`（AUDIO-EV8），两窗均零 EVIDENCE.md 触及：

5. **E-0340 新登记行**（34723405 新建 docs/evidence/e0340.md 91 行，索引零触及）：按 ID 升序插表尾（E-0339 后），索引头计数 337→338。行文＝`| E-0340 | 攻击基 [unit+0x248]/[+0x24c] 写站 152 站全表噪声裁决 | 契约闭合 | 未开发（0xa9/0xaa 命名面待消费；详见档） | 2026-12-12 |  | [e0340.md](evidence/e0340.md) |`。**详情档拟登记行三处违例按登记格式修正**（裁定依据＝EVIDENCE.md「登记格式」节文本）：状态「证据面」非枚举→`契约闭合`（详情档头自证「契约闭合，2026-12-12 BATTLE-NATIVE-EV 纯取证窗」）；开发列「待消费」非枚举→`未开发（0xa9/0xaa 命名面待消费；详见档）`（未开发为五枚举之一，待消费语义入括注）；详情链接 `[e0340](e0340.md)` 缺 `.md` 名且路径缺 `evidence/` 前缀→`[e0340.md](evidence/e0340.md)`（回归锁 链接_格式与详情档在档 硬约束）。标题取详情档头冒号前主名（40 字≤56）。
6. E-0279 增补列＋`AUDIO-EV8增补⑳①-⑥X值语义`（02699635 e0279.md +53＝增补⑳①-⑥ 六节）。整格 154→155：EV4/EV5 两旧段裸 token 化（AUDIO-EV4增补⑯沿留清账+E-0129②收口→AUDIO-EV4增补⑯；AUDIO-EV5增补⑰扩容/衰减→AUDIO-EV5增补⑰；沿留清账/E-0129 指针/扩容衰减关键词正文在 e0279.md 增补⑯⑰节）。

### docs/TRACKS.md 指针同步（台账真身现读为准）

7. 台账末节索引·对局行：R245（WSIM-W8）→R246（WSIM-EV11）一行现状重写（R245 消费随注）；班中增量后再前进→R247（BATTLE-NATIVE-EV，E-0340 面摘要＋R246 取证随注）。
8. 台账末节索引·音频行：轮 21（AUDIO-W6）→轮 22（AUDIO-EV7＋同轮消费记录 AUDIO-W7）一行现状重写；班中增量后再前进→轮 23（AUDIO-EV8，轮 22 取证/消费随注）。
9. TR-BATTLE 总览行前沿括注：`（前沿行待对局窗按台账 R216 重写，见待核清单 8）`→`（前沿行已按台账 R246 重写＝WSIM-EV11，12-12）`（tr-battle.md 前沿行已由对局窗 f22ffcbd 按 R246 重写，盘面核验在档）。
10. 待核清单行 8 消行（裁决依据＝TRACKS.md 维护纪律「前沿行以台账末节为准；对局窗收刀时按台账重写前沿行」——f22ffcbd 已执行）：整行删除＋导语段尾追加消行注记（2026-12-12 EVIDENCE-INDEX-W4 已消现行行 8…；该行所记「总览行轮流水末轮＝R216」为拆分迁入存档段〔新轮不写此处〕非活矛盾）。
11. 菜单行 R200／世界渲染行 w44 第73轮 核验＝台账真身同节，零改动。

## 未决项／沿留

- 在途窗未收班零预登：工作树现 M 件 e0231/e0250（WSIM-EV12 ws19 系）、e0279＋audio 台账＋tr-audio（AUDIO-EV8 后续/他窗）、battle 台账（他窗在途写权）＝零触碰零卷入；其落库后欠行归下一补登/收班窗。
- MENU-EV21（menu-ev21a..g job 未跟踪）未收班＝e0287/e0277 面零预登。
- E-0279 增补列现 155/160、E-0340 开发格 26/100：后续该两行再增补须先按瘦身纪律迁段（详情档「索引行迁移」节归归属窗，本窗域不含详情档未迁）。

## 实现范围

纯文档四件：docs/EVIDENCE.md（三行格手术＋E-0340 行插入＋计数 338）／docs/TRACKS.md（两台账指针行＋总览括注＋待核清单消行注记）／.zcode/plans/ 本记录（新件）／.local/evidence-index-w4-20261212/ 补丁脚本两件（外部工作区不入仓提交面）。补丁方式＝python 断言式脚本（旧串唯一命中→写前同源算法核单段/整格上限→CRLF 计数守恒→回读比对），先例 W1/W2/W3。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `cargo test -p war3 --test evidence_index_format --no-run` EXIT=0；exe 拷用户 Temp 子目录（`%TEMP%\evidence-index-w4\`）执行 cwd=项目根：**第一批补丁后 6/6 全绿；第二批补丁（E-0340 行＋计数 338）后复跑 6/6 全绿**（表结构/行序/标题状态日期/单段/整格/链接六测 0 failed；exe 未重链系 docs 不入 cargo 指纹、测试运行时读档＝现盘读数有效）。
- 行尾守恒双查：docs/EVIDENCE.md 与 docs/TRACKS.md 全程 bare_LF=0（LF 总数==CRLF 总数）；EVIDENCE.md 行数不变→+1（E-0340 行）；TRACKS.md 行数恰 -1（删行 8）；两补丁脚本各自断言 CRLF 前读==后读。
- token 落位核验（UTF-8 通道）：EVIDENCE.md 新 token 四+一处处恰 1（WSIM-EV11 WS31／WSIM-EV11 对账注记／AUDIO-EV7增补⑲①-⑤SM原语X槽／AUDIO-W7消费注记八／AUDIO-EV8增补⑳①-⑥X值语义）；TRACKS.md R247/轮23/消行注记各恰 1、被替换旧串 0 残留。
- 基准哈希动前实跑一致（见开工对账）；收班未再动二进制。

## 账目（提交面四件）

docs/EVIDENCE.md（6 行改动＋1 行插入＋计数行＝netstat 见 git show --stat）＋docs/TRACKS.md（对局/音频两指针行＋总览括注＋待核清单删行＋导语注记）＋.zcode/plans/evidence-index-w4-20261212.md（本记录，新件 LF）＋提交信息。EVIDENCE.md/TRACKS.md 纯 CRLF blob 守恒走 window_stage 守卫⑤直通保形（在档记忆：blob=纯 CRLF 异类，勿转 LF）。他窗在途件（e0231/e0250/e0279/两台账/tr-audio/tr-battle M 件＋menu-ev21/ws19 系未跟踪 job＋render walk·mod／tick_exec state.rs M 件＋plan-sess_30216a08 会话件）零触碰零卷入。
