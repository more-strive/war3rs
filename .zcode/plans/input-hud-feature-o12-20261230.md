# 输入/HUD 共享锚与无渲染构建修复（2026-12-30）

- 状态：O-12 已完成并通过定向验证，认领释放；基点 889780a8cda83a664e65e7fe0447d24099209d04。查 ARCHITECTURE_OPTIMIZATION、TR-BATTLE 与现有任务记录，未见本面在途认领；开工工作树干净。
- 目标：修复 game_input/hotkey_load 在无 render 构建中引用 game_hud 的四处 E0433，让已有热键模型可以独立编译和验证。
- 身份：War3.exe SHA-256 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2；Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a；本轮已重新实算一致。
- 证据与依赖：E-0335 HOTKEYTRIG-EV2（R605，摘要 e0335-hotkeytrig2-ev.txt，探针 probe_e0335_hotkeytrig2_ev.py，90/90）与 HUD-PRESENT-EV B2（ev59-b raw）；E-0333 HUD-EV6 F3（摘要 e0333g-hud-ev6-static.txt）。仅迁移已消费地址和偏移，无新行为取证需求。
- 契约先行：FindButton FUN_6f398950、刷新 FUN_6f3ac790、record/button +0x190 和 +0x188 的值、类型、调用顺序与行为不变；PUSH_FACE_AC790 的第二元仍为 14 槽行，绝非体长。无 render 时不引用 HUD；render 开启时旧公开路径继续可用。
- 公共复用：已查 CONVENTIONS、game_input/layout_anchors.rs 和全库定义/调用；复用现有 FN_FIND_BUTTON，迁移 PUSH_FACE_AC790、BAR_SLOT_OFF、BAR_TAIL_TAG_OFF 至同文件，HUD 路径再导出。仅合并已证同槽事实，不合并 record 自有热键 +0x5ac 与 ability 主域 +0x5ac，不修改同值异体字段。
- 范围：game_input/layout_anchors.rs、game_input/hotkey_load.rs、game_hud/cmdbar_bind.rs、game_hud/resources/command_bar.rs、battle_hotkeyld_e0335.rs；更新 O-12、CONVENTIONS 与 E-0335 消费注记。本轮不改 Cargo 默认 feature，不扩入其他架构候选。
- 验收输入/预期：no-default-features lib check 从四处 E0433 变为成功；hotkeyld 的既有独立证据钉值/双臂写入/空槽/门槛/缺宿主向量在无 render 与默认 render 两种构建下均通过；默认 HUD F3 与 FindButton/解绑同域回归通过，旧路径 join 仍受断言覆盖。
- 未决：热键运行期装载/构造调用链、孪生 thunk 通道与 a1/a2/v 的运行期值语义沿留；本轮不宣称接通。粒子质量候选现有产品调用点已存在，TR-ASSET 的旧导航不作为重复开发依据。本轮零新 REA job、零原版运行/attach。
- 原始输入复读：已解析 evidence/raw/out-20261214095017-ev59-b-cmdbar-present-8h4r.json 的 content[].text JSON/normalized_result；FUN_6f398950 的 info/pseudo/asm 均非 isError，94B/3 块、两跳查核及 +0x160 表址与现有输入域锚一致。另两份既有静态探针按盘面 Game.dll/资源全量复算，未投新 REA job。
- 实现结果：FindButton 不再双钉字面值，HUD 再导出输入域既有 FN_FIND_BUTTON；其余三常量声明原值/类型逐字迁移到 layout_anchors，HUD 再导出，hotkey_load 改向本域引用。热键套件仅将四个 HUD join 断言放在 render 门内，原独立期望及全部行为向量保留；没有新增镜像测试。
- 验证结果：以下改后命令均退出 0；全量未跑（多窗口令）。复用上一刀已编译的项目内 target/prefs-registry-probe-20261230，不清共享缓存；日志目录 .local/input-hud-feature-o12-20261230/。
  - 基线 `cargo check --offline -p war3 --lib --no-default-features --target-dir target/prefs-registry-probe-20261230` 退出 101，四处 E0433 均在 hotkey_load（check-baseline.log）；改后同命令通过（check-headless.log），仅既有 mapload/wts.rs::into_entries 无消费者警告。
  - `cargo test --offline -p war3 --no-default-features --test battle_hotkeyld_e0335 --target-dir target/prefs-registry-probe-20261230`：16 passed（tests-headless.log）。
  - `cargo test --offline -p war3 --test battle_hotkeyld_e0335 --test battle_input_e0335 --test battle_hud_e0333g --test battle_hud_e0333m --target-dir target/prefs-registry-probe-20261230`：16+16+21+16=69 passed（tests-render.log）。game_client 的 12 条警告与上一刀 tests.log 一致。
  - `cargo check --offline -p war3 --lib --features win32 --target-dir target/prefs-registry-probe-20261230`：通过，无警告（check-render-win32.log）。
  - `python -I evidence/parsers/probe_e0335_hotkeytrig2_ev.py`：90 passed / 0 failed，摘要哈希不变（evidence-hotkey.log）；`python -I evidence/parsers/probe_e0333g_hud_ev6_static.py`：351 PASS / 0 FAIL（evidence-hud-f3.log）。均未带 --write。
  - `rustfmt --check --edition 2021 --config skip_children=true` 对本刀五个 Rust 文件通过；git diff --check 通过。四个产品文件与基点逐个比较，除声明的常量迁移、别名和引用改向外，非注释源码去空白恒等；行尾保持原 LF。
