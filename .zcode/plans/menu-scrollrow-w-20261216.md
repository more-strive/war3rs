# MENU-SCROLLROW-W 任务记录（菜单台账 R432·2026-12-16）

## 目标
消费 R431 台账沿留移交①：`glue::listscroll::first_visible_row` 遗留模型（E-0277④ 正向钳制形）与 E-0322④ 定谳反向式不符＝非现役路径——签名改造＋连带 menu_de_consume_e0277 钉值改写＋定向套件绿。写码窗纯消费，零 REA job。取号 R432（台账末节现读 R431 后顺延）。

## 证据 ID
- **E-0322④**（docs/evidence/e0322.md）：FUN_6f291b10 反向式定谳（Unicorn Q4-E2..E5 对拍）——滚动条缺席或 `([sb+0xb0]&3)!=0` 返 0→si=(int)cur（ftol 向零）→si≥total 归 0→si>(int)max 钳至 (int)max→返 (int)max−si（顶 cur==max→first=0，底 cur==0→first=max=total−visible）。
- **E-0277④**（docs/evidence/e0277.md）：泵链静态面（槽71/72/74＋槽82/83/84＋事件发射对＋滚动泵链全序）维持不翻；首行算式子句（正向钳制形）由 E-0322④ 承继撤销——本窗在 e0277.md 登记消费注记二。
- **现役承载对合**：crates/war3/src/glue/scroll.rs `ListScrollState::first_visible`（同序同义；套件 menu_campaign_scroll_e0322 T4 Unicorn 向量在库）——独立函数改造后与状态机零漂移。

## 资源/REA 依赖
零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台。基准哈希开工核符（sha256sum 实跑）：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。

## 实现范围
- **glue/listscroll.rs**：
  - `first_visible_row` 签名 `(scrollbar_enabled, scroll_pos, row_count) -> usize`→`(scrollbar_active, cur, max, total_rows) -> usize`，实现逐支=E-0322④ 定谳序（与 ListScrollState::first_visible 同形）。
  - `scroll_pump_seq` 同步四参；步 3 标签 `scrollbar-pos=`→`scrollbar-cur=…(reverse:top=max)`。
  - 模块头注记：首行算式勘正承继（E-0322④ 定谳·E-0277④ 正向形撤销），泵链静态面引用维持。
  - lib 单测：`first_row_gates`→`first_row_reverse_form`（向量钉：total=25/visible=15→max=10；顶 cur=10→0／cur=7→3／cur=8→2／底 cur=0→10／ftol 7.9→si=7→3／越界 99≥total 归 0→10／门关=0）；`pump_seq_shape` 钉值随改（cur=2.5/max=4/total=8→first=2）。
- **tests/menu_de_consume_e0277.rs**：`listscroll_anchors` 首行钉值改写（正向钉 `9.9→9` 撤，改反向三钉）＋档头契约行补 E-0322④ 承继注记。
- **不做**（R431 沿留原样）：②`ListScrollState::sync_window` 两附加门登记不落码（归 glue/scroll 域消费窗）／③slot-71 转换帧文本截断稳态等价登记／④[+0x218] 写站谱＝MENUSLOT218-EV 取证窗在做零触碰／⑤World 域 27 站照录维持。

## 未决项
- 本刀无新沿留：first_visible_row 遗留正向形就此清账。
- R431 沿留②③④⑤ 原样移交（R433 起），见台账 R432 节沿留行。

## 验证结果（实际输出）
- `cargo check -p war3`：rc=0，零警告。
- `cargo test --workspace --lib --test menu_de_consume_e0277 --test menu_campaign_scroll_e0322 --test list_layout_e0169`（rustfmt 前轮）：lib **1185 passed 0 failed**；list_layout_e0169 **6/6**；menu_campaign_scroll_e0322 **5/5**；menu_de_consume_e0277 **6/6**。
- rustfmt --edition 2021 两触面应用后 `--check` rc=0；post-fmt 复跑（`--lib`＋e0277＋e0322）：lib **1185/0**＋e0322 **5/5**＋e0277 **6/6**。
- workspace --lib 三条 unused 警告全在 menuflow/mouse/focus4b_tests.rs（R181 历史遗留，非本窗触面，不代修）。
- 全量未跑（多窗口令）。

## 账目与行尾
- 码面两件（glue/listscroll.rs＋tests/menu_de_consume_e0277.rs）＋docs/evidence/e0277.md 消费注记二＋台账 R432 节＋docs/tracks/tr-glue.md 前沿行 R432（三共享档 BLOBFILE·blob 纯 LF·增量自落位前一刻 git show HEAD 出发·显式 --base＝提交一刻现读 HEAD）＋任务记录本件＋项目记忆一件＋INDEX-menu 指针行。
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；MENUSLOT218-EV 文件面（e0169/e0322）零触碰；用户手开窗选集面两笔（2eba7bed/84722c83）已由班中 22283b09 push 连带推齐 origin（共享主目录惯例·零本窗动作）。
- 对账：开工 HEAD 84722c83（任务书基点 8ddfbf57 后两笔先落·选集域零交集）；班中共享树推进一笔 22283b09（AUDIO-OECAL2-EV 核转收班·audio 台账·与本窗触面 diff 零漂移·台账末节重读仍 R431 无撞号）；任务面零被消费（36h git log＋git grep first_visible_row 零消费刀）。
