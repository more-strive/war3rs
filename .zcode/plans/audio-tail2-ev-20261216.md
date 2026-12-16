# 任务记录：AUDIO-TAIL2-EV（audio 台账轮 57·E0281-ANIMCTX-EV·2026-12-16）

## 目标

消费 audio 台账末节（开工现读＝轮 56 E0281-FLAGREFRESH-EV，任务书快照的轮 55 已被消费）沿留②③⑤的 e0281 域 audio 件，零桥 capstone＋PE 直读纯取证零码：FUN_6f6f1f50/FUN_6f6f21e0 体级、[rec+0x58] 动画控制器域、FUN_6f74dfb0 全体级、CDoodads ctor 双站宿主、R3 FUN_6f6d6ab0 体级、R4 FUN_6f6db730 归属（R1 单位挂接站＝132 调用大面维持原样另刀）。

## 开工对账

- fetch 后 HEAD=f1a67e4f＝origin/main 同点＝调度基点同点；台账末节现读轮 56（7b7c7178 已消费轮 55 沿留②）＝任务书「轮 55 沿留③ e0281 件」路由上移＝顺延取轮 56 沿留②③⑤、取号轮 57 零撞号。
- 前棒窗 AUDIO-TAIL-EV sess_a299af99 ListSessions=idle（已收班轮 54/55 两刀 5582c23e/a74f163a）零复活撞车；audio 台账无在做窗。
- 基准哈希：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 实跑吻合（War3.exe 本窗零取证面未跑）。

## 证据 ID 与资源/REA 依赖

- 消费既有 E-ID（零重证）：E-0281（本域）、E-0279 增补㉒㉔（Ordinal_509 名门/Ordinal_403/507）、E-0279 增补㉓（count=0x7fffffff）、E-0134 EV22②（Ordinal_578 拼径）、E-0300:2512（岸波回调 0x6f743c40）、E-0298:697（FUN_6f758300 生成宿主/FUN_6f727ee0/FUN_6f72fd50）、E-0332 S6.1（FUN_6f12fa70 宿主名单）、E-0249 面①（DB vt+0x14 原语）、轮 55/56 增补（0x6f74e073/FUN_6f74a970 join）。
- REA 桥：零 job（桥状态未触碰）；全部零桥 capstone＋PE 直读。侦察三波脚本在 `.local/audio-tail2-ev/`（recon_e0281_animctx.py/recon2.py/recon3.py·不入仓），钉值一律脚本真字节提取。

## 定谳（详见 docs/evidence/e0281.md 增补注记 2026-12-16 E0281-ANIMCTX-EV 节）

- A：FUN_6f6f1f50＝动画序列按名匹配置序播放助写体（69 条 ret 8·Ordinal_509 折叠匹配 count=0x7fffffff·FUN_6f12fa70/FUN_6f12f500 置序播放）。
- B：FUN_6f6f21e0＝同名命中收集＋随机选一播放助写体（168 条 ret 0xc·CArray<ObjectChance> {seq,时长×100.0 截整}·FUN_6f7011a0 随机选一）。
- C：[rec+0x58]＝动画控制器对象槽（写方生命线＝init FUN_6f74a970 0x6f74aa06＋模板拷贝 FUN_6f750bc0 0x6f750c10）。
- D：FUN_6f74dfb0＝装饰记录地形吸附刷新体（117 条·bit18 水面旗 0x40000 重写＝0x6f74e073·FUN_6f72fd50 地形高施加·|Δz|<2^-22 门→FUN_6f75e300 通知）＝e0298「地形高度施加」正面裁定；轮 55「旗重写助写」＝站级局部面两读法并立登记不翻原文。
- E：0x6f74a893∈FUN_6f74a860＝CDoodads 构造体（+0xf4=CDoodadDB/+0xf8=CDestructableDB join✓/+0x10c=表读原语取 tbl[6]=1）；0x6f74bedc∈FUN_6f74beb0＝析构体（TD '.?AUDoodadCustomAnim@@'＝[mgr+0x148] 容器元素类型新事实）；附带 FUN_6f75ac10＝CDoodads vt+0xd0。
- F：R3 FUN_6f6d6ab0＝族×域×状态→WESTRING_OE_TYPECAT_SUFFIX_* 键查询分发体（180 条·三跳转表·[总管+0x4d0..0x4ec] 槽八 callee·14 键串·族 7/8/9 DOODBASE/DOODVAR+Ordinal_578 拼径）＝事实C「portrait 域」候选销案。
- G：R4 FUN_6f6db730＝DB vt+0x14 域号 0 取值包装体（10 条·caller 恰 2）＝「family9=item?」候选销案＝e0281 残留面仅剩 R1。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）。账目＝docs/evidence/e0281.md 增补节＋audio 台账轮 57 节＋docs/tracks/tr-audio.md 前沿行 1:1 替换（11 行守恒）＋探针/摘要两新件＋本任务记录。

## 未决项

沿留移交（轮 58 起，见台账节与 e0281.md 增补节）：0x6fb6a4d0 枚举旗表语义／FUN_6f7592a0/93b0/9430 三邻体（CBlightPuffs 类域）／R3 八 callee 与族 0..9 业务名（音效族域）／FUN_6f6f1ff0/6f6f23b0 邻体＋FUN_6f709c20/7011a0 容器选择族（动画域）／R1 单位挂接站大面另刀／跨域件各域窗。

## 验证结果（实际输出）

- 探针 `probe_e0281_animctx_ev.py`：--write 双跑＋--check 复跑 **151/151 PASS、0 red**，摘要同哈希 sha256 `d6ef9d9090b1b1a60254b4422ee6e670a7c7ab22eb150c42f88ecd9ee5fe3bde`；摘要 `evidence/summaries/e0281-animctx-ev.txt` 679 行纯 LF。
- 自检红两轮 12 笔全自身钉值/读法缺陷，逐笔真字节修正（详见 e0281.md 增补节「验证与沿留」）＝「自检红先核自己钉值」先例续证。
- 全量未跑（多窗口令 2026-12-05；纯取证零 crates 无 cargo 门）；evidence_index_format 未跑（索引表零触碰）。
- 行尾守恒：三共享档 blob 纯 LF（e0281 CR=0·台账 CR=0·tr-audio CR=0 11 行守恒）；探针/摘要/任务记录纯 LF 新件。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 提交与收尾

- 提交：python -I scripts/window_stage.py commit（三共享档 BLOBFILE 自 f1a67e4f HEAD blob·显式 --base f1a67e4f）；提交后 git show --stat 核清单＋push。
- 收尾 git status --porcelain 复核无本窗残留（.local/audio-tail2-ev/ 工作件不入仓）。
