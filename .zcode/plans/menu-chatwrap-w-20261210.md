# MENU-CHATWRAP-W：屏 11 聊天行串成串体消费窗（2026-12-10）

## 目标

消费 E-0325 增补五（CHATWRAP-EV，R158）事实⑫（断行包装与行串成串体闭合）与事实⑭
（窗口尺寸变化不触发重断行复核维持），把 `append → frame_update → parse_lines` 生产
路径的行串生成从「重建前缀一行流＋超帽只标记」升级为原版行环成串体（首段 strncpy／
续行 `|C` 携色／0x200 暂存帽截断／末色探针携色／ring 落槽）。菜单台账 R163。

## 证据 ID 与依赖（纯消费，零新 REA job）

- E-0325 增补五事实⑫⑭（`docs/evidence/e0325.md`；摘要
  `evidence/summaries/e0325g-chatwrap-ev.txt` 97/97、sha256 `bd94f5b6…0d783`；
  探针 `evidence/parsers/probe_e0325g_chatwrap_ev.py`）。
- 查库交叉命中（引用不重证）：E-0168②／E-0188③（`FUN_6f0cef10`＝末色探针、解析层
  alpha 恒 0xff）；E-0334⑦ F9（consumed 自串首起算含行首色 token）；E-0224④（断点
  偏好/吞除面）；E-0111（解析返码五类）；e0319②（`FUN_6f120688`＝Storm!#507 行号
  读法）；E-0325 增补三/四（CTextArea 模型与行布局既档）；`font::markup` 单源
  （`markup_walk`/`MarkupParser`，本窗零触碰）。

## 证据契约（C-HIST3-1..3）

- C-HIST3-1 行串成串体：首段支 Storm!#501 cap=min(消费+1, 0x200)；续行支 `|C`＋
  四字节 `%2.2x`（fmt `0x6f95d510`，解析层 alpha=0xff）＋Storm!#503 cap=min(10+消费+1,
  0x200)——0x200 硬帽截断语义落码；末色探针作用于截断后行缓冲、携色跨宽度断行与
  显式断行统一；环落槽＝Storm!#507 全量（无二次截断）。
- C-HIST3-2 CJK 硬切无专码：零新增分支（词首站恒缺→现站硬切）。
- C-HIST3-3 resize 不触发重断行：三标驱动维持，几何走发射侧消费点拉取。

## 实现范围

- `crates/war3/src/glue/textarea/rows.rs`（新）：`RowSegment`/`StagedRow`/
  `stage_row_strings`（成串体）/`markup_last_color`（探针复刻）/
  `trim_zone_to_row_bytes`（行界延伸带裁断）/`ROW_STAGING_MAX_BYTES`。
- `crates/war3/src/glue/textarea.rs`：模块挂接＋档头翻面（未决 1/4 闭合）＋
  `parse_lines`/`frame_update` 段源签名 `Vec<RowSegment>`＋`ParseTrace.over_cap_lines`
  改记截断行数。
- `crates/war3/src/glue/textarea/anchors.rs`：增补五锚 17 件。
- `crates/war3/src/menuflow/lan/chat_area.rs`：段闭包换 `markup_walk` 延伸带定界
  （`markup_row_sources` 出 ChatTextArea 路径——渲染面单源本体零触碰）。
- `crates/war3/src/menuflow/lan.rs`／`crates/war3/tests/menu_lan_e0325.rs`：段闭包
  随承载。
- `crates/war3/tests/menu_chat_hist_e0325.rs`：T4 帽翻面／T5 增补五锚／T6·T7 行串
  期望／新 T12（V-H3-1..8）。

## 关键裁定（窗内）

1. **段承载＝行界延伸带**：consumed 自行首起算含行首色 token（F9 向量）；重建侧
   段 0＝缓存原始字节（行首色码在字节内）、续段＝行界延伸带（`trim_zone_to_row_bytes`：
   最后行断 token 截断＋尾随空白裁）——行尾色 token 随带归本段（探针忠实＝闭合色
   不携）、下行行首色码归下一段由 `lead` 前缀补显（金名随行保留）。
2. **前缀源＝lead 优先、探针链兜底**：显式断行回基色面 lead 缺席→事实⑫ 探针携色
   （跨宽度断行/显式断行统一）。
3. **落槽「cap 0x186/0x199」勘误候选**：与增补三「行号 0x186」/e0319「(0xacf)」
   行号读法相抵——按调试分配行号承载（全量拷贝）。

## 未决（登记移交，不写猜测）

1. 行界字节归属（consumed 是否含吞除空白/断行 token/行尾色 token）未逐句——延伸带
   定界按显示等价＋探针忠实承载。
2. `FUN_6f0cef10` 双槽管线（[-0x214] 色/[-0x218] 旗）寄存器级未逐句——模型
   `Option<u32>` 旗色同体。
3. `|n` 断行 token 非空白＝不随尾裁（字节面沿留）；截断边缘（色码恰被切）原版探针
   失携、重建侧 lead 保留（显示面取 lead）。
4. 增补五沿留维持：屏 11 聊天事件生产方；`FUN_6f0b6430` 次级臂/静态死体运行期裁决。

## 验证（定向；全量未跑〔多窗口令 2026-12-05〕）

- `menu_chat_hist_e0325`：默认档 **12 passed; 0 failed**（3.4s）；fontraster
  **13 passed; 0 failed**（4.6s）。
- `menu_lan_e0325` **8 passed; 0 failed**；`font_markup_e0111` **12 passed; 0 failed**。
- lib 过滤（fontraster）：`textarea` 8/8、`menuflow::lan::` 23/23、`lansession` 7/7、
  `chat_area` 2/2。
- `cargo check -p war3 --lib --features render,fontraster` EXIT=0（触及件零新增告警；
  残余告警全落他窗在途/既有文件）。
- 触及七件 rustfmt 单文件幂等；行尾纯度守恒（`lan.rs` CRLF 2506、`menu_lan_e0325.rs`
  CRLF 622、余 LF bareLF=0）；`evidence_index_format` 5/5（登记后实跑）。

**原版一致性未验收**（零 War3.exe；屏上像素面归真机窗）。
