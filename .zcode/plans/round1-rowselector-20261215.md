# 轮训窗无限开发循环·第一轮：row_selector ROC/TFT 版本旗输入面接线（R355 预期·battle 台账）

## 目标

消费 e0333.md 增补 Q-C（行选择子写方上游·未决⑥闭合）＋R350 沿留③／R351 沿留「ROC/TFT 版本旗输入面（启动壳/MPQ 源域窗）」＝row_selector 显式输入 0 升级为安装档探测产品模型＋两处站面接线。

## 证据契约（e0333 Q-C L280 现文直转录·零重证）

- `FUN_6f029470`（行选择子写方）唯一相对引用 `0x6f028034`∈启动体 `FUN_6f027fb0`（唯一 E8 宿主 `FUN_6f0297d0`＝游戏启动包装·入口链终端）。
- `FUN_6f029930` 源序号：按档名 `'War3.mpq'`/`'War3X.mpq'`（大小写不敏感）探测写 `[0x6fbb80e0]` 源表；`FUN_6f029ba0(i)`＝`[0x6fbb80e0+i×4]`；缓存 `[0x6fb592f4]`。语料覆盖序（CAM-SHOREEV R332）：war3(0)/War3X(1)/War3XLocal(3)/War3Patch(8)。
- profile 串（`FUN_6f0475b0(5)` Storm 序数包装读）以 `'.'+".w3g"` 结尾 ⇒ 回放路径：`FUN_6f2f2830(路径,&魔法)` 读文件头；魔法 0／0x57415233 ⇒ 写 0（RoC）；否则写源序号（TFT）。非 `.w3g` ⇒ 直接写源序号。
- 行选择子语义（Q1②）：0/2/−1 ⇒ 缺省行 0；1 ⇒ 行 1（War3X 源序号 1＝TFT 行）。
- 同源模型在档：`crates/war3/src/replay.rs::gate_dat`（magic==0‖MAGIC_WAR3→0 else 1·E-0039 版本闸复算）；`replay::MAGIC_WAR3=0x5741_5233` pub。

## 产品承载

- 新件 `game_hud/resources/row_selector.rs`：`row_selector_for(is_replay, magic, source_index)` 纯函数（Q-C 直转录）＋`detect_source_index(install_root)` 安装档存在性探测（War3x.mpq ⇒ 1；war3.mpq ⇒ 0；皆无 ⇒ 0＋noted；大小写不敏感）＋结构化行 `line()`。
- `world_build.rs` 装配段启动期探测一次 → `WorldLaunch.hud_row_selector` 载体 → `HUD-ROW-SELECTOR` 结构化行；`windowed.rs` ClientApp 持有并把两处 `row_selector: 0`（stations Env＋TipBuildInputs）替换为探测值。
- `headless.rs`/`main.rs` 解构支不消费＝显式 0 维持（absent() 缺省如实先例）。
- 回放路径产品侧无 profile 串供给＝`row_selector_for(false, None, probed)`＝非回放支直通（回放闸接线沿留照录）。

## 验证

新套件 `hud_row_selector_wiring`（T1 纯函数四支＝非回放直通/回放 RoC 魔法→0/回放其它→源序号/回放 None 魔法→0；T2 探测器＝testdata 真语料 root ⇒ 1＋空临时目录 ⇒ 0；T3 结构化行）；同域回归＋cargo check；多窗口令全量未跑。

## 验证结果

cargo check lib/bin 双绿＋新套件 hud_row_selector_wiring 3/3＋同域四套件 29/29＋rustfmt 六件 CLEAN；提交 136bdca1（10 files·216 insertions 纯追加）＋push 完成；提交后守卫核：e0333 消费注记二十恰 1／台账 R355 节恰 1／tr-battle 前沿行 R355 插位正确（R352 三份缺陷原样保留＝LEDGER-FIX 面）。
