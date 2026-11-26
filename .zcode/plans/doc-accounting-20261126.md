# 文档账目窗任务记录（2026-11-26，W0·纯文档零码）

## 目标

用户令：把导航层追平到 2026-11-26 的事实，让后面的窗口不再被过期索引带偏。约束=零 crates/ 触碰、零 REA job、零 War3.exe 启动/attach；每处改动可指到证据档、台账末节或 git log，查不到出处的不改、记入本记录。任务书八项逐项落实（见「实现范围」）。

开工 HEAD=`16abe04f`（sentinel clean）。工作区既有他窗在途物：`.cargo/config.toml` 未提交改动（非本窗，未触碰）、`.zcode/plans/parallel-development-prompts-20261126.md` 与 `progress-assessment-20261126.md` 两个未跟踪文件（非本窗产物，不圈入提交）。

## 证据 ID 与依赖（每处改动的出处）

- **E-0008 索引行**：`e82b631e`（第 50 轮）在 E-0008 增补列加「；w50 boot 直达 MM 消费（A4 运行期）」，其后 `16abe04f`（「更新未提交内容」，旧基工作树提交）把该 token 回退——`git show e82b631e -- docs/EVIDENCE.md` 与 `git show 16abe04f -- docs/EVIDENCE.md` 对比锁定；按 e82b631e 行原文恢复，16abe04f 同批带上来的 E-0290/E-0303 行增补（第 49 轮/残差窗事实）保留不动。
- **台账末节**（第 51 节代录与 TRACKS 四行重写的内容源）：`docs/evidence/e0303.md`「增补·模型路径材质注册链＋混合档实参」（事实⑦–⑩+落码契约影响）＋`.zcode/plans/menu-residual-evidence-20261125.md`（消费侧诊断五条/未决四项/实现范围）；落库提交=`16abe04f`。三本台账末节 grep 核对：menu-parity-ledger=第 50 轮（e82b631e）、battle-parity-ledger=R32（6f131d72）、worldrender-parity-ledger=w43 第①轮（030bc9de）、audio-asset-ledger=轮 12（行 117–119）。
- **任务⑤回填依据**：`.local/progress-assessment-20261126/test.log`（`menu_bg_material_table_e0303` 套件行在档）＋`test-exit.txt`（`EXIT=0 START=2026-11-26T10:00:01 END=10:06:00 HEAD=16abe04f`；全量 291 块 2942/0/0）。
- **P0 表核改依据提交**（git log 逐一核实）：E-0241=`6c2a5720`、E-0242=`570b12d8`、E-0245=索引开发列已回写「已落码（tick_exec 四族容器二十四臂，2026-11-17）」（取证=`b92f325d`）、E-0294=`7d7decaf`、E-0301=`441ab87c`/`ec10b781`、E-0300=`030bc9de`（w43①）、E-0257=索引开发列已至注记七+增补六 R32 取证班（`6f131d72`）。
- **待核清单销项依据**：#8 E-0294——索引行「已落码（11-25 四事实全消费）」（7d7decaf）＋TRACKS TR-FONT 节已注「『串档面是否已消费待核』项随刀闭」；#6 E-0297——索引开发列已改写「待消费（入带通道=下一向量；转换站已证见增补列）」且增补列明记「11-22 运行期⑨带分组证伪+⑤销案」（矛盾已被索引层吸收）；#5(b) E-0245——索引开发列已回写（矛盾消除）。

## 实现范围（八项）

1. **docs/EVIDENCE.md**：E-0008 行恢复 e82b631e token（唯一改动行）。
2. **docs/TRACKS.md 台账末节索引**：说明段改「2026-11-26 文档账目窗核对」；菜单行=第 51 节（残差·取证窗，账目窗代录）＋第 50 轮（e82b631e）；对局行=R32（6f131d72）按表头 5 列重排（原行尾黏连的 R30 旧文字拆除）；世界渲染行=w43 第①轮（030bc9de，下一刀=取证班：契约 2 两洞＋增补五余项）；音频行=轮 12。
3. **docs/TRACKS.md 轨道总览与各轨前沿**：总览五行更新（TR-GLUE 加 boot 直达消费已落+Title 门口径按第 49 轮 A4 收窄；TR-RENDER 菜单面残差改写=加色部件混合档（天空缺失收口）+W3 加 w43①；TR-FONT 加 E-0294 消费已落（7d7decaf）；TR-HARNESS 目测口径改 2026-11-25「与 war3 还是有差距」；TR-BATTLE 加 R32+下一刀=写码 C1..C6）；TR-GLUE/TR-RENDER/TR-HARNESS 三节「可写刀/待取证/前沿与下一入口」按台账末节同步（TR-FONT/TR-BATTLE 两节此前收刀窗已更新，未动）；待核清单删 #6/#8、#5 去 (b)，说明段追加 2026-11-26 销项记录（依据留档）。
4. **.zcode/plans/menu-parity-ledger.md**：末尾补立「第 51 节·残差·取证窗」（轮号按末轮第 50 轮顺延；节首注明「账目窗代录，事实出处=e0303.md 增补节」，内容=任务+消费侧诊断+事实⑦–⑩+落码契约影响+未决四项+验证）。
5. **.zcode/plans/menu-residual-evidence-20261125.md**：「验证结果」由「（收班回填）」回填为账目窗代录口径（两测含于 HEAD `16abe04f` 全量门并通过：2026-11-26 本机 291 块 2942/0/0、EXIT=0；注明该窗自身有没有跑过全量门无从考证）。
6. **README.md 与 docs/PROJECT.md**：状态行日期 2026-11-23→2026-11-26；菜单像素面目测口径改用户 2026-11-25「与 war3 还是有差距」（上次 2026-11-22「还是不对」保留作沿革）；README 启动菜单行补 boot 直达（第 50 轮，Title 支持与覆写门保留）、像素面段推进面扩至第 39–51 节+当前残差=加色部件混合档；PROJECT 两处状态句同步。「没有任何功能面通过原版一致性验收」句未动，零完成度百分比。
7. **docs/P0_EVIDENCE_GAPS.md**：余项表七行核改（E-0241/E-0242/E-0245/E-0294/E-0300/E-0301/E-0257——「索引依据」列更新到当前索引值+核改日期+依据提交；「归类」列按该节机械规则「已落码→主类 TR-HARNESS 动态验收」同步）＋追加「2026-11-26 文档账目窗核改」注记（含小计保留快照性质声明）；2026-11-25 评估窗注记原文保留。
8. **git worktree prune**：w45/w46 两条 prunable 登记清除（只清失效登记，目录未触碰）；`git worktree list` 复核仅剩主目录。

## 未决项（查不到出处、未改，留归属窗）

- TRACKS 待核清单保留行：#1（E-0283/E-0285 挂号误写疑）、#2（E-0286/0287/0289 迁轨）、#3（E-0276 迁轨）、#5(a)(c)(e)（E-0182「未开发」/E-0265「未开发」/E-0250「G1..G12 沿留」——详情档未明写消费落码，开发列回写拿不准保留）、#7（E-0234④ 11-22 勘误候选——e0234.md grep 无 11-22 增补）、#9（E-0071 是否被 E-0091 吸收）、#10（audio-ledger 行 34「登记：e0278.md」疑误写）。
- `.cargo/config.toml` 未提交改动=他窗在途物，未触碰、未圈入提交。
- 第 49 轮台账未决②③④⑤（A3 SP 相位输入通道裁决/纹理 alpha×fmt 离线普查/child 色基链 MM 相位/趟记录链验证）与第 50 轮未决（全屏 boot 面）非本窗范围，已在台账在档。

## 验证结果

- `cargo test -p war3 --test evidence_index_format`：**5 passed / 0 failed，EXIT=0**（完整 cargo 链路 2026-11-26 跑通，日志 `.local/doc-accounting-20261126-eif.log`；纯文档改动按任务书只跑这一套件，全量门不适用——本窗零码改）。
- 交叉验证：直接运行 10:01 全量门同 HEAD 产物 `target/debug/deps/evidence_index_format-d9cc3636b9edcd12.exe`（HEAD `16abe04f`＋crates/ 零改动时编出），读当前工作区文档跑 **5/5 全绿**——与完整链路互证。
- 提交：`python -I scripts/window_stage.py commit`，圈定=docs/EVIDENCE.md、docs/TRACKS.md、docs/PROJECT.md、docs/P0_EVIDENCE_GAPS.md、README.md、.zcode/plans/menu-parity-ledger.md、.zcode/plans/menu-residual-evidence-20261125.md、.zcode/plans/doc-accounting-20261126.md（本记录）；提交后 `git show --stat` 核对清单。

## 验证补录（环境事故与修复实录，防再犯）

本轮验证前环境连续暴露三处卡点，全部定位并处置：

1. **rustup 工具链部分损坏（根因）**：`D:/c-migrated` 的 stable 工具链处「partially installed」状态（rustc/cargo/rust-std 组件不完整，2026-11-26 迁移卡后遗症）——cargo shim 每次启动触发 rustup 自动修复下载，**无代理时下载慢到不可用**（下载挂 30–40 分钟级的表象=「cargo 空转」）。修复=带本机代理 `HTTP(S)_PROXY=http://127.0.0.1:7897`（Clash Verge 混合端口）重跑，90 秒走完 recovering from a partially installed toolchain→rustc 1.100.0（0ef1bc386，2026-11-12 版）恢复。**教训：本机 rustup/cargo 一切网络操作必带代理环境变量**（后续将同步 memory）。
2. **命令族 fingerprint 分叉**：裸 `cargo test -p war3 --test X` 对 war3 lib 的 `-C metadata` hash（0fcfda）与 `war3rs.ps1 test`（`--workspace`）族（31d4aa，11-26 10:00 全量门产物）不同——热产物不互认，被迫整库冷编约 40 分钟（jobs=8，63MB debug lib，11:17 完成）。此前各窗交替用两条命令族，target/ 里两族产物并存。**防再犯：验证统一走 `war3rs.ps1 test` 族（或明确接受一次冷编成本）**。
3. **后台长跑接管道 tail=挂死坑**：`cargo test … | tail -8` 的宿主 bash 被 TaskStop 杀掉后管道读端破裂，cargo 写进度行被 Windows 管道语义挂死（无子进程空转 40 分钟的表象）。**防再犯：长跑命令输出直写文件，不用管道 tail。**

另：他窗未提交改动已删 config 的 `target-dir="target2"`（09:21 落盘）——本窗回到默认 `target/` 跑验证全程零 LNK1104（新 hash 文件名避开 202 墓碑；360 主程序未运行，仅残留组件进程），该改动去留归其窗。
