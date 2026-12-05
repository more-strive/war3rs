# UPRES-EV 任务记录（2026-12-05）

- **窗口身份**：UPRES-EV 纯取证窗（世界渲染线，对局单位呈现深层取证班；零 `crates/` 行为码、零 REA job、零 `War3.exe` 启动/attach；零桥 capstone＋`uc_emu32`）。任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md`「第十二批」〈UPRES-EV〉。
- **开工基线**：
  - 开工 `HEAD` = `94438d9a`（领先 origin/main `4b94aef2` 11 笔未推送，与派工档快照一致）；工作树未跟踪件＝三份派工档＋M-TEXT-EV 在途三件（e0334）＋缺陷窗临时件 `zz_tmp_caret_probe.rs`（全部他窗，未碰）。
  - `git log -3 --oneline` 开工已跑；AGENTS.md 用户令段已重读（「多窗口开发不要全量跑」2026-12-05 令在库 `07ec75a9`，本窗零 `crates/` 触碰、只跑 `evidence_index_format`）。
  - 目标二进制实测 sha256：`testdata/WarcraftIIIFrozenThrone/Game.dll` = `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（吻合）。
  - `python -I evidence/parsers/uc_emu32.py testdata/WarcraftIIIFrozenThrone/Game.dll --selftest`：`-- 自检 10/10 PASS`。
  - `python -I scripts/window_stage.py sentinel --fix`：clean。
  - 本机替代句已照办：公共纪律以 AGENTS.md／docs/COLLABORATION.md／evidence/README.md／docs/EVIDENCE.md「登记格式」为准；本机记忆已读（parallel-window-coordination-gotchas／shared-doc-blob-eol-window-stage-trap／war3rs-window-m-test-race-traps／python-heredoc-edit-gotchas／reread-agents-orders-land-mid-session／brief-verify-list-item-by-item／isolated-tree-verify-traps／subagent-negative-claim-recheck-recipe／uc-emu32-stub-argc-ret-n-x87-st0／corpus-mpq-baseline-testdata-explode／vtable-hunt-rtti-chain-recipe／zero-bridge-pe-mapping-e8scan-recipe／blp-jpeg4-channel-order-e0305-20261129）。
  - 工场：`.local/upres-ev-20261205/`（探索辅助件、子代理转储、blob 构造脚本，不入库）。
- **主目标**：`docs/evidence/e0264.md` 未决①–⑩：
  ①世界血条发射体（分段着色/受击暂显/显示条件；入口 FUN_6f368e90/FUN_6f36c240 两读站下游、每帧单位回调 FUN_6f6512b0 链门式、vt+0xec FUN_6f668670 语义、[0x6fb593f4] 运行期写方、healthbars 二级间接 8 站）＝与 E-0333 未决①②③同一洞；
  ②半径乘链 ECX 展开（FUN_6f635d00）；③GEOA 顶点色施加体（E-0235 未决16 域）；④玩家→TeamColor 索引解析站；⑤vt+0x8c 态值帧域映射（FUN_6f6a0b10 体）；⑥死亡期双属性清零语义（+0xb0/+0xd4）；⑦unit+0x2d0 叠层业务语义；⑧CSelectionCircleTokenizer vtable 反索与 SelectionCircle 39 站逐站语义（E-0262 未决⑦后半）；⑨Size%02d/Texture%02d Profile 源文件；⑩per-单位影名变体选择域。
- **次目标**（主目标全闭后才取，取不完如实留）：E-0254 未决①–⑥。
- **红线**：读 asm 得出的式子一律 `uc_emu32` 真字节对拍后入档；负结论两通道（字节级调用站扫描＋执行台）并留脚本；子代理负结论主窗复核后才入档（零读者→指针污点扫描、不可达→push 回调指针形引用）；E-0333 线索级静态读数须本班自行对拍才可升契约；运行期读数只写配方不执行；零 crates/、零 War3.exe、零 REA job。

## 进展（随刀滚动追加）

（占位——取证节按未决①..⑩逐节追加）

## 验证与账目（收班时落）

（占位）
