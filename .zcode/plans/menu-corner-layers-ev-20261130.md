# 菜单取证窗 M7（2026-11-30）：角层面板缺口——胶合词表／三层序列核／主菜单进场请求（E-0306）——任务记录

日期：2026-11-30。窗口：菜单像素面取证窗（纯取证：零 `crates/` 行为码、零 REA job、零 War3.exe 启动／attach、零视觉判读；用户原版截图只做确定性分类统计）。用户报「按钮的背景色不连贯，然后还有一些黑框也不对」＋原版主菜单截图。

## 开工核对

- HEAD：`a4c05fab`（合并提交：远端四笔 `c45b49c4..44e1cd38`＋本地三笔 `a8cd68c2..d6eb8410`），工作树干净。fetch 后 origin/main＝`44e1cd38`（本地领先 4 笔；用户称已推送，远端未到——已报）。
- 目标身份：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针逐跑断言）。语料：`TopLeftPanel-Expansion.mdx`（War3x.mpq，sha256 `b028fb84…2f0e4`）、`TopRightPanel-Expansion.mdx`（War3Patch.mpq，`cc779477…44fa6`）、`MainMenu.fdf`（war3.mpq，`6142ee8f6a106fca…`）。
- 工具：本机 Python 3.12＋capstone 5.0.7（无 unicorn；`D:\tools` 无 rea-snapshots）⇒ 零桥直读，不走 REA job。

## 方法

分类图（截图与产品稳态帧各按相对格取众数类）→ 产品链审计（SPRITE-LAYER／MODEL3D／CORNER-ORTHO 结构化行）→ 文件域（产品 `model::parse` 直读两面板模型：序列表、区间内采样可见性、绑定姿态界）→ 引擎写方（Game.dll 字节扫描＋线性反汇编：词串表、登记体、请求体直调站全集、三层核、主菜单 helper 及其虚表引用）。

## 证据 ID

E-0306（新登记：事实①–⑪、与在库证据的相抵与勘误候选、消费契约草案、未决①–⑤）。复用 E-0233、E-0302、E-0304 增补六、E-0216④、E-0297、E-0177。

## 产物

- `evidence/parsers/probe_e0306_layer_seq_ev.py` v1（sha256 `56b76f2f4b1272246aa186049a2da5cb3b285980ac2c75ecd74cb7b34e8f5b43`）→ `evidence/summaries/e0306-layer-seq-ev.txt`（sha256 `65954b32fda2b993a0b2769e90b25553f44b7ca340f61b3a9678b73a540c4084`，断言 74/74，双跑同哈希）。
- `crates/war3/tests/menu_corner_layers_e0306.rs`（语料测试 3/3）。
- `docs/evidence/e0306.md`；`docs/EVIDENCE.md`（305 条；E-0306 行＋E-0304／E-0233／E-0302 行 token）；尾注 `e0304.md`／`e0233.md`／`e0302.md`；`docs/TRACKS.md`；菜单台账第 74 节。
- 本机草稿（不入库）：`.local/menu-r72-20261130/{cmp74.py,cmp74b.py,panel-dump.log,panel_parse.py,xref74*.py,dis74.py,callers74.py,sites74.py,fs74b.py,fam74.py}`。

## 验证结果

- 探针 74/74；语料测试 3/3；`evidence_index_format` 结果见收班。零行为代码 ⇒ 不跑全量。

## 未决与下一入口

E-0306 未决①–⑤。下一入口＝取证续窗（他机 unicorn：三层装载的词表实参、请求体语义）或用户批准的一次运行期只读读数（主菜单稳态下两角层内容精灵的序列字）→ 写码窗。
