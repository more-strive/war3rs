# 2026-12-16 本地入口测试语料检查

目标与范围：单独执行入口回归时，区分缺语料跳过和实际完成。仅修改测试，默认保留 SKIP_ENV。PowerShell 单次会话设置 `$env:WAR3_REQUIRE_DOTA_CORPUS='1'` 后运行 `cargo test -p war3 --test game_client_dota_entry_e0211 -- --nocapture`，缺文件应失败并列出首个缺失路径。

依赖：沿用 E-0211、E-0212、E-0231，未投 REA。War3.exe、Game.dll 与登记 SHA-256 相符，四 MPQ 和 DotA v6.83d.w3x 为测试输入，地图 SHA-256 为 f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c。

未决：本测试只检查到 WorldInitialized 和 main 完成码 1，不覆盖真实菜单点击、窗口首帧、持续呈现、走时或交互。

验证结果：严格模式定向测试 1 passed, 0 failed, 0 ignored（0.29s），未跳过。cargo check -p war3 --test game_client_dota_entry_e0211 与 rustfmt 单文件检查通过。未模拟语料缺失。全量未跑（多窗口令）。
