# BATTLE-DOMHOST4-EV 任务记录（battle 台账 R625·纯取证零码）

- **窗口**：war3rs battle 线取证窗（调度派工·GLM-5.3-Flash）·2026-12-20 开工·12-21 收班落库。班中停轮约 39 分钟后接调度续跑令复活续做。
- **目标**：R623 节沿留移交③兑现＝新归容宿主四件 own-body 逐句（DOMAINW fc8297169 extent 级既钉 0x6f656da4/0x6f677ef4/0x6f470e40/0x6f471690 → 逐句展开·零桥 capstone＋PE 直读·零新 REA job·零 crates）。
- **证据 ID**：e0335 取证注记十六（DOMHOST4-EV）；锚＝取证注记十四（DOMAINW-EV·fc8297169）＋增补 NEWHOST9-EV（a9e308d14/b96839bfe·R624）＋增补 HOST40-EV（0e2bb8687·R626）＋增补 CALLEE72-EV（bae809cc8·R627）＋R623 面一/面四 PIN。
- **资源/REA 依赖**：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（动前实跑一致）；零桥 capstone＋PE 直读；join 常量自 DOMAINW/R623 PIN＋NEWHOST9 落档宿主清单 ast/grep 提取。零新 REA job（查库先行，空洞＝四体逐句/census/宿主谱/嵌套对全库零在档）。
- **实现范围**（落档不落码）：
  - 面A 四体 extent 复钉：DOMAINW 子界 join 零漂移（0x6f656da4 585B/184·0x6f677ef4 594B/188）；**勘正真头两件**＝0x6f656da0 589B/187 ret+cc(3) pre_cc 15 E8=3／0x6f677ef0 598B/191 ret+cc(10) pre_cc 8 E8=7（子界三通道全零＝53 8b d9 内点假头形＝R281 ba50/bae0 同谱反向；DOMAINW 原文不回改）；e40/690 既钉 join 零漂移。
  - 面B census 三通道＋jcc/rel 第二通道：da0 E8=3/ef0 E8=7/e40 E8=1/b690 E9=1；宿主归容 10 站最外覆盖语义（嵌套对第三/第四例 0x6f67ead0/0x6f3e4a20 真头 census 直引定谳）；新宿主 7 件 extent 级＋既档宿主四件 join（0x6f3dac10/0x6f3f0360/0x6f3e4a20＝R624 落档·0x6f4f1140＝R623 面一）。
  - 面B2 孤儿块 0x6f67e780 44B/16 jmp+cc(4)＝无静态入口块（前墙 12cc＋入跳三通道全零＋尾跳 0x6f65ddf0 e0256 既档）。
  - 面C wrapper 对 0x6f1fb050/0x6f1fb270 guard 形＋resolver 0x6f1d1550（e0310/e0309 既档 join）。
  - 面D 四体逐句 SEQ 机械解（187/191/101/95 条·站对/虚调谱/位域双臂/浮点站/RAII 对偶/SEH 帧对·域词不猜）。
  - 面E 站窗机读 16 站（4 既档＋12 caller·prev_insn 宿主线性 SEQ 前驱）。
  - 面F 出站 callee 52 枚＝既档 36＋新登记面 16 枚 extent 级登记不展开（与 R626/R627 零交集机械核）。
- **未决项/沿留**（R627 起按需域窗）：新登记 16 callee own-body 逐句；新宿主 7 件 own-body 逐句；嵌套对真头 0x6f67ead0 own-body 逐句（0x6f3e4a20 段级已由 HOST40 R626 join）；体①②域词面；孤儿块运行期入口通道他机承原样；R624②③④＋R623①②④承原样。
- **验证结果**：探针 evidence/parsers/probe_e0335_domhost4_ev.py **62/62 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希（摘要 sha256 5119987ba14fbb0ac9f9e2cba2986c879cd42bbde9e05cc9fafc519eadf1991e 14593B 纯 LF；探针 sha256 b4693a1e600126da4d61d03c677dd4d03139072f79cafd199eb5d7dbdbfe992b 45039B）。生成期检查侧红四笔（A 定义冲突/S3 S4 tuple-vs-list 三红/站计数 14→16）全检查侧修正＋体尾界手抄错两笔（0x6f656fea→fed/0x6f678143→146）自地址校验器机械对拍抓出预落库修正，零机器读数改动。三文本件全地址 token 机械对拍全过（PIN＋docs 全集＋短形唯一解析）。evidence_index_format 隔离树实测 **6 passed 0 failed**〔选路径 archive＋本窗四 blob overlay＋callee72 温 target 复用·落库后终版 blob（基 eb604785df）复跑同读数〕。全量未跑〔多窗口令〕。
- **对账**：调度令受理＝开工 fetch HEAD==origin/main==641709c4e（基点一致）；班中基点连环前移七笔 {4a3aec380/a9e308d14/b96839bfe/509eb2815/ae72010f4/0e2bb8687/bae809cc8} 与本面零行为交集（HOST40 提交消息注明 R625 让予本窗＝让号回执；注记号十六现读零占用核）；台账末节现读 R627；件名谱 domhost4 零占用；sentinel clean；盘面他窗在途件零触碰零卷入；crates 零触碰。
- **账目**：docs/evidence/e0335.md（注记十六·BLOBFILE 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R625 节·同款）＋docs/tracks/tr-battle.md（前沿 R625 置顶·动态锚第一条前沿行〔R627 行〕1:1 前插）＋docs/EVIDENCE.md（E-0335 行增补列尾加「；DOMHOST4（R625）」＝格 144→158≤160·段全≤50·CR 守恒）＋evidence/parsers/probe_e0335_domhost4_ev.py＋evidence/summaries/e0335-domhost4-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）。工作件留 .local/domhost4-ev-r625/（recon1–4/facts1–4/tmpl/gen_probe/pin/note16/ledger625/front625/check_index/verify_addr/build_blobs/blob×4/日志）不入仓。
