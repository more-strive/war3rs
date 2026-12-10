# wstage index-row 单行替换与 A/B 旧 blob 竞态防护（2026-12-10）

## 目标

完善共享证据索引（docs/EVIDENCE.md）的单行更新工具，封死「A、B 先后更新不同索引行，后提交方持有旧 blob 静默回退他窗行」的竞态。事故形态＝6ee57dbe 所修：a2daa16 以 600aa752 基点构造 EVIDENCE.md blob，把他窗 d9f015c9 已改的 E-0299 索引行退回旧文本。本窗为 Git 协作工具开发，依据提交记录与合成 Git 夹具验收，不触及证据事实，真实 docs/EVIDENCE.md、docs/TRACKS.md 只读。

## 复现（self-test 临时仓库第⑨节）

- 显式 `--base` 已覆盖段：后提交方持旧 blob 以「生成时基提交」提交时，update-ref CAS 旧值校验失败 rc=3，HEAD 不动，他窗行保住（⑨-2 先提交 A → ⑨-3 B 旧 blob 以旧基提交被拒）。
- 未覆盖段：同一旧 blob 以缺省基提交（＝提交时当前 HEAD）走 `PATH=BLOBFILE`（绕过行尾守卫）→ rc=0 静默落库，他窗行被回退（⑨-5 事故复现：old-a 回来、final-b 消失）。
- 事故落库后，新基点重建只能「不再卷入」，找不回已被回退的他窗行（blob↔基提交内容绑定，无内容级合并）——防护必须在提交前挡住，故把生成端与 commit `--base` 绑成一条流程。

## 改动（scripts/window_stage.py）

1. `index-row` 新增单行替换模式：`--base <基提交> --match-id <E-ID> --old-row-file <期望旧行> --row-file <新行> --blob-out <blob> --base-out <基提交哈希文件>`。从基提交 `cat-file blob` 读文件（不读工作树盘面，杜绝盘面漂移/autocrlf 检出形污染）；基提交先 `rev-parse --verify <base>^{commit}` 解析成完整哈希；E-ID 行（`| <E-ID> |` 前缀）唯一匹配，0/2+ 行 `ID-FAIL` 拒绝；期望旧行逐字节校验，不符 `ROW-MISMATCH` 拒绝；只替换目标行，新行继承旧行行尾（`\r\n`/`\r\r\n`/`\n` 各行保持原样），其余行零接触；基提交哈希落盘 `--base-out`。提交时把 `--base-out` 内容传给 `commit --base` 完成 blob↔基提交绑定：生成后 HEAD 前移即 CAS 拒绝（rc=3），持旧 blob 者必须以新基点重建后才可提交。
2. 插入模式（`--anchor`）原行为与输出格式不变（self-test ①② 原断言不改通过）；`--match-id` 与 `--anchor` 互斥；替换模式必填 `--base`/`--old-row-file`/`--base-out`，`--base` 族参数不得混入插入模式。
3. 失败面全部干净拒绝（rc=2，无 traceback）：文件缺失 `FILE-FAIL`、基提交不可解析 `BASE-FAIL`、基点无此路径 `BASE-READ-FAIL`、ID 重复 `ID-FAIL`、旧行不匹配 `ROW-MISMATCH`、新旧行逐字节相同 `REPLACE-NOOP`。
4. 文件头 docstring 用法说明同步；self-test 第⑨节新增 18 项断言（46/46）。

## 使用（PowerShell，共享索引单行更新标准流程）

```powershell
python -I scripts/window_stage.py index-row --file docs/EVIDENCE.md --base <基提交> --match-id E-XXXX --old-row-file old.txt --row-file new.txt --blob-out .local/eXXXX-blob.bin --base-out .local/eXXXX-base.txt
python -I scripts/window_stage.py commit -F <消息文件> --base (Get-Content .local/eXXXX-base.txt) "docs/EVIDENCE.md=.local/eXXXX-blob.bin"
```

## 未决项

- 缺省基提交（不传 `--base`）的 `PATH=BLOBFILE` 提交仍不设防（旧行为，为兼容他窗在途习惯未收紧）；docstring 已标注「勿省略 --base」。是否强制 BLOBFILE 必带 `--base` 属共享提交通道行为收紧，留裁决。
- CAS 拒绝后的重建只保证不再卷入，不提供内容级三方合并；事故已落库（如 6ee57dbe 之前）仍需人工按对方提交恢复行文本。

## 实际验证结果（定向套件；全量未跑（多窗口令））

- `python -I scripts/window_stage.py self-test` → `SELF-TEST OK (46/46)`。第⑨节覆盖：⑨-1 正常更新字节+基绑定落盘；⑨-2 A 以显式基提交先落库；⑨-3 显式 `--base` CAS 拒绝且 A 行保住；⑨-4 CAS 后以新基点重建可提交，逐字节保留 A 行（`\r\n`）、B 行（`\r\r\n`）、C 行（`\n`）与共享 index 对齐（write-tree==HEAD tree）；⑨-5 缺省基事故复现；⑨-6～⑨-9 ID 重复/旧行不匹配/无变化替换/基点缺路径四类拒绝（均 rc=2 且 blob 不落盘）。
- CLI 冒烟（真实库只读路径）：对 docs/EVIDENCE.md@HEAD 以错误旧行触发 `ROW-MISMATCH`、缺失文件触发 `FILE-FAIL`，均 rc=2、blob 未写出、`git status docs/EVIDENCE.md` 干净（零触碰）。
- `git diff --check` → 干净。
- 开工与提交前均跑 `python -I scripts/window_stage.py sentinel --fix`（开工时 `SENTINEL: clean`）。

## 提交

- 见本窗提交（feat(tools): window_stage index-row 单行替换），仅含 scripts/window_stage.py 与本记录。
