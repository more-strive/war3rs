# 任务记录：E-0235 增补·动画求值真身取证窗（ev-p1-animeval，2026-11-17）

## 目标

沿 E-0235 沿留①②③（e0235.md 增补·渲染槽猎捕/对象工厂跳/工厂 vtable 取址
各班合并下一窗入口）：**对象类 vtable 槽 0x10c=动画求值真身**（序列推进/
lineType 1/2/3 插值语义/四元数布局/PIVT 支点/多骨组合语义/矩阵喂送），
顺带收口事实⑭沿留 FUN_6f7499e0 矩阵组游标本体与事实⑳ FUN_6f748f50/6f748fb0
intern 对体。纯取证零行为代码。

## 证据 ID

E-0235 增补（不占新号）。查库先行：docs/evidence/e0235.md 全文
（事实⑬..⑳+沿留①②③④）+docs/EVIDENCE.md 索引行；summaries 四件
（model-face/reader-face/corpus-histogram/gndx-groups）不含求值体——空洞确认。

## 取道（在库证据链）

- 事实⑬：FUN_6f7c0c20=纯分派壳，逐对象虚调 vt+0x10c(param_1, 帧令牌)。
- 事实⑲：FUN_6f748c90=哈希表 GetOrAdd；对象创建经 `(**(code**)(*in_ECX+4))
  (in_ECX[7]+idx*0xc,…)`——工厂=管理器 vtable 槽 1（+4）。
- 事实⑳：6f748c90 恰三 caller：0x6f7486eb（装载编排体 FUN_6f748610 内）
  +6f748f50/6f748fb0（intern 键+插入 API 对）。
- **本轮第一跳**：procedure_assembly 0x6f748610 定位 0x6f7486eb 调用点
  ECX 装载指令（管理器单例 DAT/getter）→管理器 ctor/直接 DAT 读→vtable
  →工厂槽 1 体→对象 vtable→槽 0x10c 求值体全尸+callees。

## 资源/REA 依赖

- 目标：testdata/WarcraftIIIFrozenThrone/Game.dll sha256
  `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  （2026-11-17 本窗核对吻合）。
- REA：共享热桥 driver 24588（D:/tools/rea-snapshots/rea-job.mjs），
  不单开冷桥、不终止共享进程；job=job-e235ak 系列。

## 未决项（沿留承接）

①工厂 vt+4 体；②对象 vtable 槽 0x10c=动画求值真身；③文档对象 ctor
（装载器 this 分配方）；④多骨组合语义（等权/加权）+PIVT；⑤FUN_6f7499e0
矩阵组游标本体；⑥FUN_6f748f50/6f748fb0 intern 对体。

## 实现范围

纯取证：evidence/jobs/ job 定义、evidence/raw/ 原始输出、
evidence/summaries/ 摘要、evidence/parsers/ 解析脚本、
docs/evidence/e0235.md 增补、docs/EVIDENCE.md/TRACKS.md 行级联动。
零行为代码、零 crates/ 改动。

## 验证结果

（收班回填：job 清单+raw sha256+探针双跑哈希+登记联动）

## 验证结果（收班回填，2026-11-17）

- Job 13 批（a-locate..m-realbody）全 status ok（batch 内 invalid_request 零；
  班M 反编译=gs failure 库函数=负观察非失败）。共享热桥 driver 24588 全程
  复用零冷桥零目标切换；subject=Game.dll e04d1716… 班前核对吻合。
- raw 13 件入仓 evidence/raw/（sha256 前 16 清单在 e0235.md 增补段）。
- 摘要 evidence/summaries/e0235ak-animeval-hunt.txt（163 行）双跑同哈希
  a4e91ca69d84cc9bc4f4dac433ae3e5b5f0dc62b3b00a3ecdb0ca1cbd49a06d6；
  脚本 evidence/parsers/ev-p2-animeval_summarize.py。
- 登记联动：e0235.md 增补·动画求值真身班 ak（CRLF 档尾追加 54 行）/
  EVIDENCE.md E-0235 行增补列追加/TRACKS.md TR-ASSET 节挂号行
  （他窗并发修改后以当前 HEAD 重读再编辑；一处 6771125 笔误当即修正）。
- 零行为代码、零 crates/ 改动（纯取证窗纪律）；提交清单=evidence/
  {jobs 13+jobs 目录既有新件勿碰他窗}/raw 13/parsers 1/summaries 1
  +docs/evidence/e0235.md+docs/EVIDENCE.md+docs/TRACKS.md+本台账。
