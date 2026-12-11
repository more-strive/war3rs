# lightning_strip.rs 单刀拆分（2026-12-11）

## 目标

消化 `docs/CODE_AUDIT.md` 第三轮沿留正身 `render/lightning_strip.rs`（用户令「这个文件
还没有拆」）：按证据面拆成目录子模块，纯搬家零行为变更、零取证零新 E-ID、公开导入路径
经 glob 再导出恒定。同日第三轮拆分班（`split-w-20261211`）后的单刀补录。

## 证据 ID 与依赖

零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。文件 `//!`
证据契约档头（E-0313 增补 E13b–E13w＋E13ad–E13ar 消费面）原样随迁未动一字。基准哈希
（开工实读一致）：War3.exe `487622df…5e0f2`、Game.dll `e04d1716…d0c3a`。

## 基底处置（班中一次推倒重来，如实记）

首拆基于本地 HEAD `085c2419`（2664 行）完成并过 check＋45 测套件；提交前用户报「合并
冲突了」——实况＝本地落后 origin/main 6 提交，其中 **W9（fd84db69，SPLAT-STRIP 世界
渲染线 R73）对同一文件消费 E13ak–E13ar（+127 行）且更新套件 45→55 测**。本地改动∩
远端来件恰一件＝本刀文件（其余他窗在途 M/未跟踪件与来件零交集实证）。处置＝循
「pull 冲突拆分刀取远端壳重拆」既有配方：备份首拆产物（`.local/…/backup-v1/`）→
`git checkout HEAD --` 恢复单文件→`git merge --ff-only origin/main` 快进（b46f1acf，
零冲突）→按新基底（2791 行）重推切点重拆（v2）。他窗工作树改动零触碰。

## 实现范围

`render/lightning_strip.rs` 2791→218（根＝`//!` 档头 1–162 行原样＋子模块注记块＋
`mod`/`pub use X::*` 16 件＋`ABSENT_FACES` 缺席登记面留根），新增
`render/lightning_strip/` 16 子文件（行区间字节级切出，行内容零改动）：

| 子文件 | 原行区间（W9 后基底） | 域 |
|---|---|---|
| anchors.rs | 166–387 | 地址与常量锚（E13b/E13d）＋回调协议站＋装配体＋条带体 25 直呼站表 |
| callees.rs | 388–535 | 条带体 callee 谱（18 unique） |
| gate.rs | 536–634 | 六槽惰性恒等填充门序（E13e §A） |
| identity.rs | 635–743 | 恒等基区模型＋恒等基装卸五站带钉实参 |
| submit.rs | 744–969 | 提交骨架 journal 与入口（submit_strips） |
| vertex_math.rs | 970–1012 | E13f 顶点数学叶体双体转录 |
| slots.rs | 1013–1242 | E13g 注记锚＋E13h 六槽消费序三角角色 |
| tex_quad.rs | 1243–1356 | E13n slot5 除数门＋装配段＋E13i sqrt 语境/quad 半宽基 |
| tail.rs | 1357–1477 | E13ab slot5 尾段转录 |
| depth_stack.rs | 1478–1594＋1856–1896 | E13j 状态带 op 谱＋E13u 深度栈（尾段按域归并） |
| draw_submit.rs | 1595–1683 | E13s 栈参通路 |
| frame_stat.rs | 1684–1855 | E13x [dev+0x5c] 累计值读方链 |
| leaf.rs | 1897–1950 | E13w 叶体 4+1 数值向量面 |
| device_vt.rs | 1951–2193 | E13o 设备 vt 三表＋E13r 五槽 resolve＋E13aa/EV8 slot13/slot3 体界 |
| flush_channels.rs | 2194–2369 | E13p 冲刷链登记面＋触发站＋通道语义 |
| family_vt.rs | 2370–2780 | E13ag–E13ar 八族主表实测界＋类型 ID/生命周期/镜像/对象域注记 |

- 根 163 行档头＋尾 11 行（`ABSENT_FACES`，模块级缺席登记面域归根）；原 164 行 `use
  LightningRecord` 平移入 submit.rs 导入组（原文未动），原 165 空行吸收。
- 跨文件代码级依赖以子文件头部显式 `use super::` 承载：callees→anchors（四件）、
  identity→anchors（四件）、submit→anchors/gate/identity（七件）、slots→anchors/identity
  （七件）、tex_quad→vertex_math（`translate_column_accum`）。
- 唯一可见性平移＝`identity::fill_slot_identity`（L662）私有 fn 升 `pub(super)`（submit
  跨文件调用；登记 diff 一行）。
- 行尾：盘上 CRLF（本机 autocrlf=true）拆出保持，rustfmt 归一 LF＝blob 形态，提交面零
  行尾噪声；`depth_stack.rs` 两段按域归并为本刀唯一非平凡重组（段间零插入零删改）。

## 机械核对（`.local/lightning-strip-split-20261211/`）

`split.py` v2（切点断言 22 处＋行覆盖恒等式）＋`verify.py` v2（自盘上产物独立重组）：
原 2791 行多重集全等＋逐文件分段逐位恒等（还原 use/空行两吸收行与 `fill_slot_identity`
可见性一行后）；新增行仅限 `//!` 档头/use 导入/根 mod 注记块。

## 验证结果（多窗令，全量未跑）

- `cargo check -p war3 --features render --lib` **EXIT=0**（v2 基底复跑；期间共享锁等待
  他窗一次）。
- 定向套件（主树直跑实际输出；套件版＝W9 后 55 测）：
  （收刀时回填 suite3 实际输出）
- lib 内联 `cargo test -p war3 --lib --features render`：v1 基底曾实跑 1106 passed /
  6 FAILED——6 红全在 `menuflow::mouse::focus*_tests`（菜单线域非本刀面），逐一实考
  ＝e0325 系摘要字节钉本机 CRLF 检出环境恒红（`left: 12125 / right: 11981`，与第三轮
  环境配方「git archive 须 `-c core.autocrlf=false`，e0325i 11,981→12,125 实证」逐字节
  吻合）＝既有环境红非代码红，零处置；v2 复跑结果回填。
- 首轮套件假红一笔（如实）＝共享 target 撕裂 rlib（LNK1120 12 unresolved `anon.*.llvm.*`
  散落 mpq/prefs/game_hud/font 非本刀域 CGU＝他窗并发构建撕裂，第三轮环境现象在案）；
  等他窗 tick_exec lib 测试重编 rlib 后单跑归绿。

## 未决项

- 全量 `./war3rs.ps1 test` 未跑（多窗口令 2026-12-05）。
- 跨子文件 doc 注释内 `[Symbol]` 内链（原文档头引 sibling 域符号者）在 rustdoc 视角
  部分转裸文本——编译零影响，`cargo doc` 不在本机门内，不处置。
