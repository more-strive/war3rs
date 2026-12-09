# 菜单线｜屏 11 ChatTextArea 行布局沿留定谳（CHAT-LAYOUT-EV2 纯取证，2026-12-09）

## 目标

清账 `docs/evidence/e0325.md` 增补三（CHATROOM-TEXTAREA-EV，R150）沿留清单前四项，零产品代码改动：

1. **行预算除数槽与行框尺寸字段归属**：`FUN_6f0b5c90` 的 `[ebp-8]`（`e2−e0`）与 `FUN_6f0bd7c0→+0x5c`／
   `FUN_6f0bd960→+0x58` 的宽高归属——交执行台：ctor＋apply＋`FUN_6f0b5c90` 直读 `[+0x200]` 与行框矩形，
   机械裁定（字面 40 行／语义 4 行两读）。
2. `FUN_6f0a9390` 第 3/4 参 `0.001f／−0.001f` 语义（文字偏移或阴影）。
3. `FUN_6f0bd7c0`／`FUN_6f0bd960` 落盘后 `FUN_6f0bd630` 重算链（`+0x58/+0x5c` 如何合成 `+0x44` 矩形）。
4. 接收追加（W3GS `0x0F`／聊天广播）的入参构造站逐句取证。

## 开工核

- HEAD（开工实读）`50d1b728`＝`origin/main`（代理路 `git fetch` TLS 断，按记忆改直连 `ls-remote` 核）；`git status` 干净。
- 目标身份：`War3.exe` `487622df…5e0f2`、`Game.dll` `e04d1716…0c3a`（`sha256sum` 核符；探针首项断言复核）。
- 台账号位：开工时菜单台账末节＝第 150 轮；派工取号 **R153**。班中他窗落 `2d851152`（MENU-CHAT-HIST-W 取 R151）、
  `1b9a9202`（MENU-E8-W 取 R152）、`b2c393d7`（MENU-E0287-EV2 取 R154，跳过 153）、`9935e632`（MENU-E0287B-W 取 R155）；
  登记时重读 HEAD 台账核定 R153 未被认领，本窗节按号位插于第 152 与第 154 轮之间（先落保号，无需让号）。
- 行尾实况（`git ls-files --eol`）：`docs/EVIDENCE.md`／`docs/TRACKS.md` 索引与工作区均 CRLF；
  `docs/evidence/e0325.md` 索引 LF／工作区 CRLF 检出形；`.zcode/plans/menu-parity-ledger.md` 两端 LF。

## 证据 ID 与依赖

- 承接：E-0325 增补三（R150）沿留 1–4、未决 6；E-0325 ⑤（`case 5` 回显）；E-0325 增补一（W3GS `0x0F` 封包体）。不占新 E-ID（增补落 E-0325 增补四）。
- 查库复引（命中即引用，不重证）：
  - 布局与求值：E-0169／E-0331 C2′、E-0140、E-0143、E-0222、E-0297；
  - 阴影：E-0275 事实④／⑥、E-0224 消费注记、E-0220 事实③、E-0217、E-0334 C、E-0317 增补 Q7；
  - 接收：E-0125、E-0158／E-0064、E-0111、E-0236／E-0294／E-0331／E-0334（`FUN_6f0cf4f0`／`FUN_6f2a2300`）、E-0266／E-0321、E-0231／E-0287／E-0319、E-0219；
  - 滚动条与 FDF：E-0069、E-0054／E-0053／E-0065、E-0027／E-0050／E-0063、E-0016／E-0052／E-0225、E-0168／E-0209／E-0111、E-0315、E-0173。
- 语料：`testdata/WarcraftIIIFrozenThrone/Game.dll`（执行台与零桥只读盘面）；`War3Patch.mpq`／`War3xLocal.mpq`（`War3xLocal.mpq` 的 `GameChatroom.fdf`、`StandardTemplates.fdf`，E-0130 覆盖序）。
- 零 REA job：四项均由在库证据＋零桥 capstone＋执行台闭合，无空洞需投共享桥。

## 定谳摘要（详见 `docs/evidence/e0325.md` 增补四）

- ① `[ebp-8]＝(e2−e0)−2×内缩`＝内高，行预算＝`floor(内高÷(行距+行高))`；`[ebp-0x40]＝(e3−e1)−滚动条宽−2×内缩−0.0165`＝行框宽；矩形四分量序 `{c0 末行边, c1 左, c2 首行边, c3 右}`。屏 11＝**8 行**、行框宽＝断行宽＝**0.428875**（滚动条宽取模板 `Width 0.0165`；R150 的「40 行／4 行」「文本宽 0.461875／可用高 0.047875」系矩形宽高分量对调后的读数）。
- ② `FUN_6f0a9390(帧, 影色, &位移对)`＝影色站＋阴影拷贝位移：`trunc(±0.001×视口∓0.5)`，800×600 处 (+1,−1)（右 1 px、下 1 px）。
- ③ 宽高 setter 只写因子并入失效环；矩形在消费点拉取或环泵 `FUN_6f0bd6b0` 才重算；帧更新体按 `+0x224/+0x228/+0x220` 驱动行构建→行解析→滚到底/填行。
- ④ case 9＝`snprintf(0x14f, "|CFFFED312%s:|R %s", 名 or "?", 规整消息)`→`FUN_6f0b5a40`（规整剥 `|c…/|r/|n`、截 254 字节）；W3GS `0x0F` 客机收包链逐站至观察者集合 `+0x664`。订阅读方未定位（带界沿留）。
- 顺带：增补三未决 6 闭（`+0x21c`＝自动跟随开关、`+0x22c`＝追加所置视区保持标、滚到底/填行四支、环下标映射）；滚动条子定义绑定趟（apply[24] 首站 `FUN_6f08cff0`）；清空体 `FUN_6f0b5b10`＝纯清空、MaxLines 落地即清历史；断行宽＝行框宽同式。

## 未决项（沿留，带界）

1. **订阅读方**：屏 11 聊天事件 `{+8=9, +0x15=pid, +0x18=消息}` 的生产方未定位。在档带界：追加器 20 直调站；胶合屏带／网络带／调度带内 `mov byte [reg+0x15], r8` 字节型站恰 2 且皆非该事件生产方。界外未扫：`+0x15` 其他写形、带外代码、经虚表派发的观察者实现。再入场：对观察者集合 `+0x664` 的注册方与屏 11 事件构造带投 job。
2. **断行引擎与行串成串体**：`FUN_6f17fc20` 本体、`FUN_6f0ceea0`／`FUN_6f120634`／`FUN_6f0cef10` 组合与单行上限 `0x200` 截断语义未上执行台（消费注记三洞④②沿留；其勘误候选①「测宽 vs `|c` 末色探针」本窗不裁）。本窗只定断行输入宽度。
3. **替身边界外的链段**：FDF 文本解析入口、INHERITS 分发入口（`FUN_6f07aae0`→表 `0x6fb66028`）、帧名注册（`FUN_6f0a1380` 全局帧名表单例）、屏 11 `slot55` 建帧序未上执行台。
4. **增补三未决 5 维持**：`ChatScrollBar` 子帧（Backdrop／增减钮／滑块）施加与滑块定位体 `FUN_6f0ab550` 的绘制面未取证。
5. **三标全镜像写方普查**：`+0x224/+0x228/+0x220` 本窗只钉六处写站；窗口尺寸变化是否触发重断行未证（尺度 setter 只清 `+0x54`、不置三标）。
6. **运行期一致性**：零 `War3.exe`，屏上像素一致性未验收。

## 实现范围

仅证据与文档，零 `crates/` 触碰：

- `evidence/parsers/probe_e0325f_chat_layout_ev2.py`（主探针：静态节 A／D-static／E-static／F-static／G-static／I-static＋语料节 H＋`main`）；
- `evidence/parsers/e0325f_chat_layout_rig.py`（执行台装配）；
- `evidence/parsers/e0325f_chat_layout_sections.py`（执行台节 B–G、I）；
- `evidence/summaries/e0325f-chat-layout-ev2.txt`（`--write`／`--check` 双跑同哈希）；
- `docs/evidence/e0325.md` 增补四（勘误表＋事实①–⑦＋契约 C-HIST2-1..7＋验收对表 V-H2-1..8＋沿留＋勘误候选＋验证）；
- `docs/EVIDENCE.md` E-0325 行开发/增补 token；`docs/TRACKS.md` 台账末节索引菜单行（153）；
- `.zcode/plans/menu-parity-ledger.md` R153 节（按号位插于 R152 与 R154 之间）；本记录。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

- 探针：`python -I evidence/parsers/probe_e0325f_chat_layout_ev2.py testdata/WarcraftIIIFrozenThrone/Game.dll --mpq testdata/WarcraftIIIFrozenThrone/War3Patch.mpq --mpq2 testdata/WarcraftIIIFrozenThrone/War3xLocal.mpq`
  → **PASS=259 FAIL=0 SKIP=0**；摘要 `evidence/summaries/e0325f-chat-layout-ev2.txt`（42,863 B，纯 LF 298 行）
  sha256 `85e3936a7c7ada731975f2da783d8ac26996d1610f2bc0e62c8dd9ed6915c985`。
- 确定性：`--write` 后 `--check` 三跑均 `CHECK OK`（EXIT 0，逐字节同）。
- 变异自证六项（I／I-static 节；临时副本上变异，原文件 sha256 前后一致）：行宽期望改 0.415375→1 红；子定义型 id 改 14→7 红；Width 施加叶 setter 目标钉改→1 红；型门中性化→2 红；模板 Width 叶喂 ctor 宽→5 红；INHERITS 委派目标钉改→1 红。
- `cargo test -p war3 --test evidence_index_format`（主目录；本窗四件共享档增量落盘面后）＝**5 passed; 0 failed**（0.01s）EXIT=0。
- 全量未跑（多窗口令 2026-12-05）；零 `War3.exe` 启动/attach、零运行期探针、零视觉判读/OCR。

## 收班口径

- 共享档四件（`docs/evidence/e0325.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、菜单台账）全自提交时 HEAD 字节构造增量 blob
  （EVIDENCE／TRACKS CRLF 守恒且各恰 1 行变更；e0325.md／台账 LF 零 CR、纯增量），走 `window_stage.py commit` 的 `路径=blob文件` 通道；
  提交前 `sentinel --fix`、重读 HEAD 台账核定 R153、核父；提交后 `git show --stat` 核清单与推送结果见收尾报告。
- scratch（`.local/chat-layout-ev2/`）仅本窗可再生中间件，收尾清理。
