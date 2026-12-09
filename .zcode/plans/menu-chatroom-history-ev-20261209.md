# 菜单线｜屏 11 聊天历史字体与行布局 纯取证（2026-12-09）

## 目标

给后续「屏 11 聊天历史」写码窗交付 `CGameChatroom` `ChatTextArea` 的可执行契约，零产品代码改动：

1. **字体契约**：屏 11 `slot55`（`0x6f2bcd60`）里 `ChatTextArea +0x1fc` 的 face 名来源（`FUN_6f2a1f40`
   偏好链）与字号来源（`[FontHeights] ChatroomTextArea`），并证明它与 `ChatEditBox +0x200` 共用同一
   face 缓冲、字形落地走不同施加体（`FUN_6f09ce60` vs `FUN_6f0b0350`）。
2. **行布局契约**：`CTextArea` 的行高/行距/内缩三槽、行框几何（锚点与偏移）、文本宽与可用高的算式、
   追加（`FUN_6f0b5a40` 换行连接）与行解析（`FUN_6f0b6520` 环形行串 + MaxLines 128 回绕）语义。

## 证据入口与依赖

- 在档入口：E-0325（`slot55` 绑定与 `case 5` 回显）、E-0334 B.3（`0x6f2bcec2` 直读 `[FontHeights]`）、
  E-0331 Q7/Q11、E-0130（四档覆盖序与语言基线）。命中即引用，不重投 REA。
- 本窗新增入库件：`evidence/parsers/probe_e0325e_chatroom_textarea.py` ＋
  `evidence/summaries/e0325e-chatroom-textarea.txt`（双跑同哈希）。
- 语料：`UI\FrameDef\Glue\GameChatroom.fdf`（仅 `War3xLocal.mpq`，3520 B，`7e804da8…a3fd`）、
  `UI\MiscUI.txt`（`War3Patch.mpq` 生效 6348 B `d9ed958d…` ／ `War3xLocal.mpq` 6345 B `24124c19…`，两档
  `[FontHeights] ChatroomTextArea` 同值 0.011）。
- 目标身份：`Game.dll` `e04d1716…0c3a`、`War3.exe` `487622df…e0f2`（开工即核）。
- 零 REA job（共享桥冷）、零 `War3.exe` 启动/attach、零运行期探针、零视觉判读、零 `crates/` 改动。

## 验收输入与预期

| 向量 | 输入 | 预期 |
|---|---|---|
| 初次创建 | GameChatroom.fdf 的 `ChatTextArea` 块 + `[FontHeights] ChatroomTextArea` | `+0x210`(行高)=0.01、`+0x214`(行距)=0.0015、`+0x218`(内缩)=0.0、`+0x1f8`(MaxLines)=128；face=`FUN_6f2a1f40` 结果（`MasterFont` 兜底）、字号=0.011；行距步长=0.0115 |
| 已应用字体设置变化 | 偏好 `0x4e` → `ChatFont<N>` → `[ChatFonts]` 变更后重跑 `0x6f2bceb5..0x6f2bceea` | 旧 `+0x30` 经 `FUN_6f04f1a0` 释放、新柄经 `FUN_6f099ac0(name,h,0)` 建、写 `+0x30`、尾 `[vt+0x7c]`(`0x6f09b8b0`) 广播重排；`+0x34` 全程不被该站写 |
| 本地回显 | `case 5`：输入 → `|CFFFED312%s:|R %s`（`0x6f98281c`） | 非空历史→`旧串 + "\n" + 新串`（realloc `len(旧)+len(新)+2`）；空历史→strdup；尾 `+0x228=1`/`+0x22c=1`（转行解析+滚到底） |
| 接收追加 | 同 `FUN_6f0b5a40` 入参（远端消息走同一追加器） | 同上；区别只在 `+0x22c` 仍为 1（视同新行）与滚动策略 |
| 长行超宽 | 单行文本 > `文本宽 = 框宽 − 2×内缩`（0.461875） | 断行引擎 `FUN_6f0cf0f0→FUN_6f0d6e10` 在超宽前最后可断点收行；`\n` 为硬换行；`|c` 色码不计入宽度（`FUN_6f0cef10` 剥色测宽） |

## 实现范围

仅证据与文档：`docs/evidence/e0325.md` 追加「屏 11 聊天历史面」、索引短引用、`docs/TRACKS.md` 前沿行与
菜单台账末节；解析件与摘要入 `evidence/`。不改 `crates/`。

## 未决项（交写码窗 / 执行台）

1. `0x6f0b5c90` 行框预算除数槽（`[ebp-8]`＝`e2−e0`）与行框尺寸二 setter 的字段映射
   （`FUN_6f0bd7c0`→`+0x5c`、`FUN_6f0bd960`→`+0x58`，宽/高归属）静态未闭合：字面按 `e2−e0` 得 40，
   语义按框高（`0.094375−0.03−0.0165=0.047875`）得 4；两读并存，需执行台在 ctor 后跑一次
   `FUN_6f0b5c90` 取 `+0x200` 实数裁定。
2. `FUN_6f0a9390` 第 3/4 参 `0x3a83126f`(0.001)/`0xba83126f`(−0.001) 语义（文字偏移或阴影）未定。
3. `FUN_6f0bd7c0`/`FUN_6f0bd960` 落盘后所调 `FUN_6f0bd630` 的重算链未转录。
4. 接收追加（W3GS `0x0F`）在 `lan.rs`/`runtime.rs` 之外的入参构造站未逐句取证，本窗只证追加器与回显器同体。
5. `ChatScrollBar`（`StandardScrollBarTemplate`）在本屏的几何与滚动态字段（`SW+0x1ec/0x1f0/0x1f4/0x1f8`）
   只到「谁写」层，未到「谁读来画」层。

## 验证

- `python -I evidence/parsers/probe_e0325e_chatroom_textarea.py testdata/WarcraftIIIFrozenThrone/Game.dll --mpq <War3Patch> --mpq2 <War3xLocal>`
  → 结果见收尾节；`--write` 与 `--check` 逐字节同。
- `cargo test -p war3 --features fontraster --test evidence_index_format --test menu_font_chain_e0334 --test menu_chatroom_teamsetup_e0321`
- 全量未跑（多窗口令 2026-12-05）。
