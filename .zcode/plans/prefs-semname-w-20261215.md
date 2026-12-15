# PREFS-SEMNAME-W 任务记录（menu 台账 R409）

日期：2026-12-15　轨道：TR-PREFS（挂 menu 台账）　窗型：写码消费窗（零 REA job、零行为改动）

## 目标

消费 E-0287 增补 F 事实㉔（MENU-EV21 R201）的裁决：R200 `PANE_GS_PTR_OFF=0x2e4` 的
「GS 单例」语义名属误名，接收者实为 CTeamSetup 容器实例（工厂产物）。落码勘正＋
slot55_band_chain 套件语义名同步。零行为改动（常量值与断言预期不变）。

## 证据 ID 与资源依赖

- **E-0287 增补 F 事实㉔**（docs/evidence/e0287.md L738-743，登记于 MENU-EV21 R201）：
  GS ctor `FUN_6f27ed60`（keybodies 体级）max dword 写=in_ECX[0x2c]→对象界 0xb4
  ——GS 对象无 +0x17c/+0x180 域；行名分派/行创建接收者=[pane+0x2e4]=**CTeamSetup
  容器实例**（工厂产物，非 GS 单例）。R200 `PANE_GS_PTR_OFF=0x2e4` 的「GS 单例」
  语义名勘正候选归消费窗（VA 值不变，域投影改语义名）。
- **E-0287 增补 F 事实㉓**（同档 L721-737）：行文本帧表构造方定谳＝`FUN_6f2998f0`
  （E8 恰 1 站 0x6f29a5b7∈`FUN_6f29a520`）；构造链三级：屏 5 装载体 `FUN_6f2bfcd0`
  `[pane+0x2e0]/[pane+0x2e4]`=两次 `FUN_6f0909c0(0,0,0)` 产物（+0x2e4=第二产物）→
  CTeamSetup ctor `FUN_6f2890a0`（asm 0x6f2890c6..0x6f289120 逐 dword 清零
  [+0x168..+0x18c] 含 +0x17c/+0x180）→行创建按 GS 9B 带 rec+4 team 分组建帧，
  条目双写 0x6f299d27/0x6f299d31＝8B 条目 {+0=行号，+4=CTextFrame*}。
- 消费注记四（R200 PREFS-BAND-W，311f6c1b）：`PANE_GS_PTR_OFF`/`GsRowNameBand`/
  `ROW_NAME_COUNT_OFF`/`ROW_NAME_TABLE_OFF` 等的原始误名面即本窗勘正对象。
- docs/tracks/tr-prefs.md 前沿行（2026-12-12 R201 文）：下一刀＝本窗消费裁决。

## 证据契约（先于改码落定）

命名只引 e0287.md 已登记事实（事实㉔为唯一裁决源，事实㉓为构造方定谳引用源），
零行为改动：

1. 常量 `PANE_GS_PTR_OFF` → `PANE_TEAM_SETUP_PTR_OFF`，值 `0x2e4` 不变；doc 写明
   接收者=CTeamSetup 容器实例＋证据出处（增补 F 事实㉔）＋R200 误名勘正归 PREFS-SEMNAME-W。
2. 类型 `GsRowNameBand` → `TeamSetupRowNameBand`（"Gs" 前缀同源误名）；引用面仅
   loadchain.rs 与 slot55_band_chain_e0287e.rs 两文件（git grep 实证）。
3. 同源「GS 单例」误名 doc 措辞勘正（ROW_NAME_COUNT_OFF/ROW_NAME_TABLE_OFF/
   GsRowNameBand 结构 doc/字段 doc/lib 测试 doc）；「[GS+0x17c]/[GS+0x180]」投影
   接收者改为 CTeamSetup。
4. **不动**（真 GS 面）：`SLOT_SETUP_PLAY_STATION` doc 的 `FUN_6f282b40(GS,…)`
   （事实㉕上行=GS 9B 带，接收者确为 GS 单例）；loading_targets.rs `GS_SLOT_GETTER/
   GS_SLOT_TABLE_OFF`（显示面 CGameState 槽表读源）；netglue `SLOT_GS_*` 存档/重建
   面（E-0109 域）。
5. struct doc 原「表构造方未逐句＝沿留」措辞按事实㉓定谳更新（已闭合沿留的文档
   同步，零行为）。
6. 测试断言消息中 asm 事实串（`"asm MOV ECX,[EAX+0x2e4]"`）不变。

## 实现范围

- `crates/war3/src/game_session/loadchain.rs`：常量名＋类型名＋五处 doc 措辞。
- `crates/war3/tests/slot55_band_chain_e0287e.rs`：use 导入＋两处构造＋一处断言
  标识符（4 处引用）。
- 登记面：docs/evidence/e0287.md 末尾消费注记五；docs/tracks/tr-prefs.md 前沿行
  1:1 替换；.zcode/plans/menu-parity-ledger.md 追加 R409 节。

## 未决项

- 无新增未决。tr-prefs.md 原沿留清单（锁位 0x40 UI 门／pagebind 绑定面／6f280690
  逐支／6f2bfcd0 另三容器类属）原样维持，归后续取证窗。

## 验证结果

- `cargo test --workspace --test slot55_band_chain_e0287e --test loadchain_e0338
  --test menu_lmload_savedgame_e0338`（一次合跑）＝`slot55_band_chain_e0287e`
  **7 passed; 0 failed**／`loadchain_e0338` **10 passed; 0 failed**／
  `menu_lmload_savedgame_e0338` **6 passed; 0 failed**，EXIT=0；首跑 Compiling 仅
  war3 一件＝增量无整库重编（日志 .local/prefs-semname-w-test.log）。
- `cargo check -p war3 --lib` EXIT=0 零警（Finished in 11.54s）。
- rustfmt `--edition 2021` 双文件格式化后 `--check` 幂等 exit=0（use 列表折行由
  rustfmt 收敛）。
- 旧名残留核查：crates/ 代码与测试零残留；loadchain.rs doc 内「原名
  `PANE_GS_PTR_OFF`」为勘正出处引用性提及，保留；e0287.md 历史注记与 tr-prefs.md
  原前沿行为证据档历史，不改（只追加/替换）。
- 行尾守恒：e0287.md/台账追加后 i/lf w/lf 不变；tr-prefs.md 前沿行整行替换后
  i/lf w/crlf 不变、11 行守恒、尾部 CRLF 守恒。
- 全量未跑（多窗口令 2026-12-05）。

