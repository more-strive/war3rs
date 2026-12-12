# TR-PREFS 偏好/设置｜P1

> 轨道详情档：本节内容 2026-12-10 自 `docs/TRACKS.md`「TR-PREFS」节整体搬迁（拆分基点 HEAD=937108e2）。此后本档为该轨道 范围/可写刀/待取证/认领/前沿 行的唯一载体；`docs/TRACKS.md` 总览行只留指针；索引与轨道档均不追加流水，历史流水见 `docs/old/TRACKS-archive-20261123.md` 与 `docs/old/TRACKS-archive-20261210.md`。

范围：E-0005/0009/0028/0032/0036/0127/0131/0161/0184（偏好残项终刀：vt+4 本体/桶分配器/拆除带/探测族/质量表/单例/恒0/getter）。/0227（Profile 面收尾）／补登（2026-11-23 按本节记录归集）：E-0204（运行期实验④ 偏好注册表 I/O）。互链（挂号行原在 TR-RENDER 节，域属本轨）：E-0289（Options 偏好→控件初值装载域）——见待核清单。

- 可写刀：—（E-0315 C1–C5＋E-0289 偏好初值与表单控件全链已于第 83 轮 M15 落码）。
- 待取证：E-0161 沿留六项（见 e0161.md，运行期面后置）；E-0184 沿留 vt0 双体/型1 直通（见档）；偏好保存路径实际 I/O 时序（选项 OK/退出，E-0204 观测级后沿）；~~E-0289 未决④~~（**已闭，E-0315 事实①**）。各档沿留未逐条复核（本轮到索引级）。
- 认领：空（2026-11-23 快照；以证据档认领块与 git log 为准）。
- 前沿与下一入口：最近一刀=PREFS-BAND-W 装载屏玩家槽带生产接线写码窗（2026-12-12，菜单台账 R200：消费 E-0287 增补 E 事实⑨⑩⑪＝①`FUN_6f29d270` 界检查逐槽 SetText 分派壳建模（game_session/loadchain.rs G3-EV20：`GsRowNameBand`＋`set_row_text` 门序〔count!=0∧index<count 无符号〕＋`row_name_chain` Play 循环纯核＝行名串链承载）；②fill_band 生产接线＝glue/loadingpump.rs `attach_band_filled_gated`（近战路门臂全序：门 bit9＝[stat+0xa0]>>9 读站 0x6f2bd879→生产站 0x6f2bd92b fill_band→就绪观察者 0x6f2bd940 填装后序；`LoadingEvent::BandFilled`；R149 门形保留并存）＝「fill_band 零生产调用点」接线缺口闭账；③三链承载注记＝9B 槽带记录链落 glue/netglue.rs `SLOT_SETUP_*` 常量族（重建体/带域/三站全谱/逐槽写方/尾段缺省 +6=0x60 vs E-0109 存档面 0x20 唯一异字节）＋装载屏显示面读源常量（loading_targets `GS_SLOT_GETTER`/`GS_SLOT_TABLE_OFF`）；验收套件 slot55_band_chain_e0287e 7/7）；其前（本轨）=MENU-EV20 R199（四体取证）与 MENU-EV19 R198。下一刀=E-0161 六项（低优）或 E-0204 观测级后沿；移交=glue/screenmgr 归属窗清 `screens.rs` 陈旧注释（「21/22/23 slot55 对表未证」）；阻塞=无外部阻塞（真机落盘往返须用户手动配合——验收档真机项 4）。
- 归档：原行 155–167 全部原文（重写前范围/可写刀/待取证/认领行；已闭合挂号／已落码／班次记录）→ `docs/old/TRACKS-archive-20261123.md`「TR-PREFS」节。
