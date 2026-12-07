# 任务记录：开发规范与公共项目录建档（2026-12-07）

- 目标：把全库公共项与逐刀骨架调查结论落成规范档 `docs/CONVENTIONS.md`，并在 `AGENTS.md` 必读清单挂指针，使「后续按公共项开发」从口头约定成文。
- 证据依赖：零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID、零代码变更。本档为工程维护层；引用的代码锚（softfloat/jass_rng/glue cases 骨架等）为建档时点 HEAD `d2a7b45f` 三路扫描实测，非原版证据主张。
- 实现范围：`docs/CONVENTIONS.md` 新建（§1 公共原语表／§2 六条逐刀骨架／§3 测试件模板／§4 有意不合并清单／§5 重复点欠账／§6 与既有规范关系）；`AGENTS.md` 第 3 行必读清单加 CONVENTIONS.md 指针。
- 验证结果：纯文档变更无行为面，不跑 test/build（无触及 crate）。AGENTS.md 为 CRLF 源，经 python 字节级单点替换行尾恒一（`git ls-files --eol` 复核 i/crlf w/crlf 不变）；工作树 diff 恰只含本窗增量，直列提交；docs/CONVENTIONS.md 与任务记录按库内 docs/plans 惯例 LF 新建。
- 未决项：§5 六项欠账由归属窗顺手消化；「规范档是否加回归锁（仿 evidence_index_format 锁 §1 路径与符号有效性）」留后续窗口按需提刀。
