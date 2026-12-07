# E11-W 光照读数接线（2026-12-07，对局线纯消费写码窗，battle R128）

## 目标
消费 E-0313「增补（FXENV-EV3）」契约 E11（勘后）：把已闭合的光照回调三条读数接到现有昼夜光照域（`world_runtime/fx_env/daynight.rs`）的可调用边界，供后续模型推进与渲染提交窗口消费。范围到光照读数边界；GPU 灯光调度与帧宿主归对应窗。

## 证据 ID 与依赖
- E-0313 增补（FXENV-EV2）F 节（勘误前原文）＋增补（FXENV-EV3）C 节（勘误定谳＝EV2 F 节与 G 表 E11 行两操作数互换）＋F 节契约表 E11（勘后）行。
- 向量：`evidence/summaries/e0313c-fxenv-ev3-emu.txt` L.A1–A3/B/C（5 检）；字节钉：`e0313c-fxenv-ev3-static.txt` §1/§4（0x6f36ead5/0x6f36eadf 软乘软除站、三体 head）＋`e0313b-fxenv-ev2-static.txt` §1。
- 公共原语：`world_runtime/softfloat.rs`（soft_mul/soft_div，CONVENTIONS §1 命中复用单源）。
- 开工核对：War3.exe `487622df…`／Game.dll `e04d1716…` certutil 实跑与档头一致。

## 实现范围
- `daynight.rs`：偏移/门位常量九枚（`LIGHT_BLEND_MUL_OFF`..`LIGHT_SLOT_SNAPSHOT_OFF`、`SLOT_GATE_REFRESH`/`SLOT_GATE_VT8`）；`LightSlotRecord`/`LightSlotHost`/`LightColormapObject` 三型；`LightDomainState` 新增 `blend_mul_398`/`blend_div_39c`/`colormap_obj_19c`/`snapshot_18c` 显式输入字段＋`colormap_refresh_dispatches`/`last_colormap_refresh_arm` 审计；`DayNightState` 三读数方法（`read_light_day_blend`/`read_light_colormap_slot`/`read_light_snapshot`）。
- `mod.rs` 头注一行；新套件 `tests/battle_fx_env_e0313d.rs` 六测。
- 零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。
- 「能接的走现有入口」核查：既有 `SetDayNightModels`/`SetSkyModel` 槽面（+0x338/+0x33c/+0x354）与三条读数无交集；T 接现有 `time_of_day`（格 2 同步约定）；四装配槽沿留＝显式输入。

## 未决项
见 e0313.md 消费注记五登记五条：刷新回调体（vt+4/vt+8 目标体）未取证＝分派审计不造重算；四装配槽沿留＝显式输入；null/越界/槽空引擎路径未取证＝产品显式 None；T 属性钳制域差异沿消费注记二②；消费站接线（帧宿主 FUN_6f184f00／渲染提交）归帧宿主窗/渲染窗。

## 验证结果
- `cargo test -p war3 --test battle_fx_env_e0313d --test battle_fx_env_e0313 --test battle_fx_env_e0313b --test battle_fx_env_e0313c` → **EXIT=0：6/6＋8/8＋8/8＋6/6（28/28）**。首轮同命令 EXIT=101＝构建期瞬失败（无任何测试行输出，多窗并发构建环境；未达测试阶段），复跑即绿；终版日志 `.local/e11w-test-run1.log`。
- `cargo check -p war3` EXIT=0；`--all-targets` EXIT=0。
- rustfmt 三文件过；`daynight.rs`/`mod.rs` CRLF 工作树形保持（python 字节级核 CRLF 数==LF 总数）。
- 过程事实：①产品码 `??` 对 `&Option<LightSlotRecord>` 不成立（E0277）→改 `and_then(|s| s.as_ref())` 展平＋借用先收窄；②测试首跑 E0596（`fx` 缺 `mut`）一处修后全绿。两处均调用/测试侧形错，非证据面改动。
- **全量未跑（多窗口令 2026-12-05）**。

## 收班
- 提交：**ca3c252689dc**（`window_stage.py commit`，files changed=8 回读核对＝4 直列＋4 BLOBFILE，零卷入他窗件；committed==blob 四份逐字节全等核过；SKIP-WORKTREE-SYNC 四条＝盘面陈旧基不回写；提交基点 3520e8e2 零他窗交错）。
- 清理：Junction 先摘零残留→isotree/iso-target 删除；`.local/e11w-reg/` 留基点/增量/blob 与提交消息文件作账目复现记录；`.local/e11w-test-run1.log` 留验证日志。
