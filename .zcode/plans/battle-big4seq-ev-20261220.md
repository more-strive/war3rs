# 任务记录：BATTLE-BIG4SEQ-EV（battle 台账 R622·纯取证零码）

## 目标
battle 台账 R621 节沿留移交②兑现＝四大体 own-body 逐句取证（0x6f568130／0x6f5871d0／0x6f3e0540／0x6f408360＝R607③→R620②→R621② 承原样链兑现）。零桥 capstone＋PE 直读，零新 REA job，零 crates 行为码。

## 证据 ID 与资源/REA 依赖
- 既档引用（零新 REA job·查库先行全命中）：
  - e0335 消费注记十一（R620 OVR340-W 落码窗·e7e089793）＝census::LONG_BODIES 69 行既钉（四大体 extent/insns/boundary/sha 全 PIN）＋BodyOwners 四行＋caller census 面四（0x6f408360 E8×7/E9×7·0x6f568130 E8×1·0x6f5871d0 E8×1·0x6f3e0540 零代码引用 61 成员）
  - e0335 OVR340-EV（R607·取证注记内）＝面一 69 长体全 SEQ PIN／面四 caller census／沿留③「四大体逐句深面」本窗兑现源
  - e0335 取证注记十二（R621 SLOT5REG·37876ec96）＝面一 wrapper 叙事（0x6f4e92d0 尾段 0x6f568130／0x6f4ff8e0 直调恰 1＝0x6f5871d0）＋面三 0x6f668890/0x6f662960/0x6f037350/0x6f46f440/0x6f3e4860 既档 own-body join＋面四 tag BE 读形＋沿留①清单（0x6f650cb0/0x6f46f180/0x6f6776c0 成员）
  - e0335 TAILJUMP-EV（R608）＝0x6fbb81d4 BSS 零槽既档（0.0f）／0x6f6bb960 e0247 join
  - e0134＝0x6f053b90 弱引用写核既档；crates ability_button.rs:18/132＝FN_REFRESH_TAIL/FN_DEFAULT_UNIT_FETCH 单源（只读引用）
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致）

## 实现范围（落档不落码）
- docs/evidence/e0335.md 取证注记十三（BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base·七面：extent 复钉 join／体①~④逐句机械解／caller census live join＋dword 通道／出站 callee 归容 48 枚＝既档 39＋新登记面 9／验证／沿留移交 R623 起）
- .zcode/plans/battle-parity-ledger.md R622 节（BLOBFILE 同款·R621 节在基零触碰）
- docs/tracks/tr-battle.md 前沿 R622 置顶（动态锚第一条前沿行〔R621 行〕1:1 前插·未触区字节恒等断言内置）
- docs/EVIDENCE.md E-0335 行增补列＝瘦身「ABILACT-EV/2：9d8c＋判零（12-20）」→「ABILACT×2（12-20）」（承载＝e0335 ABILACT-EV/ABILACT-EV2 两节头在档机械核）＋尾 token「；BIG4SEQ（R622）」＝格 157→160≤160 顶格·段全≤50·CR 守恒 397·恰一行差恰一格差
- evidence/parsers/probe_battle_big4seq_ev.py＋evidence/summaries/battle-big4seq-ev.txt 两新件（PATH=blobfile 等号形）

## 未决项（沿留移交 R623 起·域窗）
①新登记面 9 枚 own-body 逐句（0x6f247c30/0x6f358c90/0x6f3dcbd0/0x6f3e9a00/0x6f3fc700/0x6f4053a0/0x6f40bfe0/0x6f41d620/0x6f46f270）
②体④岛后小体 0x6f408580 own-body 定谳＋缺省尾跳靶 0x6f6bb960 own-body（e0247 既档 join 承）
③四大体虚调站 22 站宿主 vtable 全表归属（slot208/209 槽值 9 类既钉承载）
④体②'Amic' tag 业务名＋体③ 0x2b0 界域语义＝域词窗沿留（姊妹窗 DOMAINW 面·禁自取）
⑤R607④⑤＋R601/R621 沿留清单余项承原样

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_battle_big4seq_ev.py **113/113 SELF-CHECK ALL PASS**（--write 双跑同哈希 sha256 280bece426214adfcf576389b546f68c9a40c4ba5ed770cf6355a38262052623 61728B；--check 复跑 114/114 含摘要哈希对拍 PASS）
- 摘要 evidence/summaries/battle-big4seq-ev.txt 9981B 纯 LF sha256 303a85c2110937c9b86f0fc91cd953adcd713324b3bfce7e1c91a5b480eb6cc4
- PIN 全量自 Game.dll 机械读数注入（builder .local/battle-big4seq-ev-r622/gen_probe.py·零手抄）＝extent/sha/条数/boundary/head8×4＋全 SEQ 699 条＋caller census 4 靶 E8/E9 站集合＋dw 通道＋跳转表/索引表机读＋站锚 45＋新登记面 docs 零命中复核
- 生成期检查侧红三笔（secs 解包形×2／facts new_registry 注入顺序 1）全 builder 侧修正，机器读数零改动
- evidence_index_format：**隔离树实测 6 passed 0 failed**（git archive HEAD 30967a996 隔离树＋本窗四 blob overlay·独立 target CARGO_TARGET_DIR=.local/battle-big4seq-ev-r622/isotarget）
- 全量未跑（多窗口令）

## 对账
- 开工 fetch：代理 TLS 瞬态两败后代理恢复成功；HEAD==origin/main==9db186888＝调度基点一致
- 班中基点前移一笔 30967a996（AUDIO-FINAL7790-EV·audio 域零交集）＝四共享档 blob 自落位前一刻 HEAD blob（30967a996）现读重建·显式 --base
- 台账末节现读 R621＝取 R622；「## R622」台账/tr-battle 前沿行/证据档注记号十三/git log 四处零占用；件名谱 big4seq 零占用
- 盘面他窗在途件（sdbhost20 系 M/audio-hitcc M/q2sub 残留/audio-notifband11 系 ??/e0335_domainw 探针 ??＝姊妹窗 DOMAINW 在途/render-bandhost 系 ??）零触碰零卷入
- sentinel：提交前现读（见收班笔）
