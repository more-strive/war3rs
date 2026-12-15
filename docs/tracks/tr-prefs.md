# TR-PREFS 偏好/设置｜P1

> 轨道详情档：本节内容 2026-12-10 自 `docs/TRACKS.md`「TR-PREFS」节整体搬迁（拆分基点 HEAD=937108e2）。此后本档为该轨道 范围/可写刀/待取证/认领/前沿 行的唯一载体；`docs/TRACKS.md` 总览行只留指针；索引与轨道档均不追加流水，历史流水见 `docs/old/TRACKS-archive-20261123.md` 与 `docs/old/TRACKS-archive-20261210.md`。

范围：E-0005/0009/0028/0032/0036/0127/0131/0161/0184（偏好残项终刀：vt+4 本体/桶分配器/拆除带/探测族/质量表/单例/恒0/getter）。/0227（Profile 面收尾）／补登（2026-11-23 按本节记录归集）：E-0204（运行期实验④ 偏好注册表 I/O）。互链（挂号行原在 TR-RENDER 节，域属本轨）：E-0289（Options 偏好→控件初值装载域）——见待核清单。

- 可写刀：—（E-0315 C1–C5＋E-0289 偏好初值与表单控件全链已于第 83 轮 M15 落码）。
- 待取证：E-0161 沿留六项（见 e0161.md，运行期面后置）；E-0184 沿留 vt0 双体/型1 直通（见档）；偏好保存路径实际 I/O 时序（选项 OK/退出，E-0204 观测级后沿）；~~E-0289 未决④~~（**已闭，E-0315 事实①**）。各档沿留未逐条复核（本轮到索引级）。
- 认领：空（2026-11-23 快照；以证据档认领块与 git log 为准）。
- 前沿与下一入口：最近一刀=PREFS-SEMNAME-W 语义名勘正落码窗（2026-12-15，菜单台账 R409：消费 E-0287 增补 F 事实㉔裁决＝R200 `PANE_GS_PTR_OFF` 语义名勘正落码＋slot55_band_chain 套件语义名同步；纯消费零行为改动零 REA job）＝常量 `PANE_GS_PTR_OFF`→`PANE_TEAM_SETUP_PTR_OFF`（0x2e4 不变·接收者勘正=`[pane+0x2e4]`=CTeamSetup 容器实例〔工厂产物 FUN_6f2bfcd0→FUN_6f0909c0〕非 GS 单例〔GS ctor FUN_6f27ed60 对象界 0xb4〕）＋类型 `GsRowNameBand`→`TeamSetupRowNameBand`＋同源 doc 五处（「GS 单例 +0x17c/+0x180」→CTeamSetup 容器实例·「表构造方未逐句」沿留措辞按事实㉓定谳更新）＋套件四处引用同步（断言 asm 事实串不变）；真 GS 面不动（`FUN_6f282b40(GS,…)`＝事实㉕上行确为 GS／GS_SLOT_GETTER/GS_SLOT_TABLE_OFF 显示面读源／netglue SLOT_GS_* 缺省族）；验证＝定向 slot55_band_chain_e0287e 7/7＋loadchain_e0338 10/10＋menu_lmload_savedgame_e0338 6/6＋cargo check -p war3 --lib 零警＋rustfmt 双件幂等（全量未跑〔多窗口令〕）；其前（本轨）=MENU-EV21 R201／PREFS-BAND-W R200／MENU-EV20 R199。下一刀=E-0161 六项（低优）/E-0204 观测级后沿。沿留移交＝锁位 0x40 业务级 UI 门未逐句／CPlayerSlot 十帧 pagebind 绑定面未逐句／6f280690 11603B 逐支（E-0266 未决②）／6f2bfcd0 另三容器对象类属未逐体。阻塞=无外部阻塞（真机落盘往返须用户手动配合——验收档真机项 4）。
- 归档：原行 155–167 全部原文（重写前范围/可写刀/待取证/认领行；已闭合挂号／已落码／班次记录）→ `docs/old/TRACKS-archive-20261123.md`「TR-PREFS」节。
