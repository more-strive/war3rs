# LIST-PUMP-EV slot-11 泵侧续取证窗（menu 台账 R401）任务记录

- 日期：2026-12-15；分支 main；开工 HEAD＝b461df07；模型 GLM-5.3-Flash
- 身份：菜单线纯取证零码窗；消费 menu 台账 R400 节沿留移交①②③④（前棒 LIST-ANCHOR-W4·ddf96f1c＋修复笔 b461df07）

## 目标

①slot11（FUN_6f297f70）泵侧调用链（slot-11 caller 面·帧更新泵域）②set 族七函数逐函数身份 ③[+0x214] 全部写站谱 ④World 域同槽站归属照录。

## 证据 ID（查库先行·join 不重取）

- e0169 增补三（R400·slot11 门/布流/触发链）＋增补二（slot55 绑定族）＋L92 ctor/L128 slot55——本窗增补四宿主档
- e0223 槽 11 全员表 15 类＋事实③（CFrame 槽11＝每帧 refresh/重排虚位·尾调装配核 FUN_6f0a2300）
- e0313 增补 FXENV-EV6 §A（帧宿主定谳＝FUN_6f099210 站 0x6f099446 对控件派 slot11／FUN_6f368480=CGameUI 独占帧宿主／26 站桥权威容器表）＋§D1 沿留（根派发站）＋§6 探针摘要
- e0109 L85（GS slot3=FUN_6f2843d0 事件键分发器 case0..9 尾跳 vt+0x18+4k）
- e0277 事实①（FUN_6f2e0a00=CBattleNetChatActionMenu 行令牌体·尾槽71/72 行帧重建）
- e0167/e0084（FUN_6f2902c0=COptionsMenu slot55）、e0152（FUN_6f292420=CBattleNetClanMateListBox ctor 源锚）、e0317 L29（CMapList slot72）、e0320 L66（FUN_6f29e5b0 缺省体）、E-0317④（CMapListBoxItem vt[68] 行项槽）
- 新登记：e0169 增补四（本窗）

## 资源/REA 依赖

零 REA job（桥冷＝零桥通道）：零桥 capstone 直读 Game.dll（testdata\WarcraftIIIFrozenThrone\，sha256 e04d1716…0c3a 动前 certutil 核验一致）＋probe_e0250e_bodies.py --fieldscan subprocess 复用（同仓零桥工具权威扫描口径）。War3.exe sha256 487622df…5e0f2 核验一致。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（纯取证零码）

- 探针 evidence/parsers/probe_list_pump_ev_slot11.py（入仓）→ 摘要 evidence/summaries/list-pump-ev-slot11.txt（入仓·sha256 eff3de00c3060d458bc7e36cbfe4cd6995300314799faf202f2b70fb827a9df1·33/33 PASS·--write/--check 双跑同哈希）
- 定谳面：
  - ①E8/E9 直调 FUN_6f297f70＝9 站＝八壳尾调＋CMapList 覆写（八壳 COL→TD RTTI 全解码：ClanMate/Friends/NewsBox/UserListBox/Campaign/CheckList/MapPreferenceBox/ChatActionMenu）＋7 类直装 slot11（e0223 五类 join＋CQuestItemList/CMultiboardList 新钉）＝15 类面；虚调用 disp32=0／disp8 call=26 站（e0313 §6 权威表 join）／jmp=2 站（GS slot3 case5 尾跳＋FUN_6f851f20 成员 adjustor thunk）；泵链闭合＝两列表 vt slot9=FUN_6f099210（157 类走查体集）＋站 0x6f099446 ff 52 2c 复钉
  - ②set 族七函数身份（源路径锚＋RTTI＋在库 join）＋R400 归类精化＝行项域三体（0x6f293200/0x6f293c70/0x6f29ff70）的 [+0x1f0] 站归 ROW 域非 LIST count
  - ③[+0x214] 写站谱＝94 站（引擎 11/网络命令 2/glue 43/World 38）＋在库 join 五钉
  - ④31 站照录＝菜单带 3 站 join＋ChatActionMenu 行令牌体 join（e0277）＋World 域 27 站宿主照录
- 账目：docs/evidence/e0169.md（增补四·BLOBFILE 自 HEAD blob·工作树 CRLF 保形）＋.zcode/plans/menu-parity-ledger.md（R401 节·LF 追加）＋本记录＋探针/摘要

## 未决项（沿留移交 R402 起）

①slot11 门 15 类面中六直装类（CTeamColorMenu/ProfileListBox/Leaderboard/QuestList/QuestItemList/Multiboard）各自 [+0x214]/[+0x210] 写站语境（现仅 CListBoxWar3/CMapList 两类定谳）②World 域 27 站逐站业务名（沿 e0313 沿留5 口径）③e0313 §D1 根派发站（CGameUI 槽 9 上游·对局线域照录不重开）④FUN_6f290130/0x6f296e50/0x6f29b900 三宿主业务名。

## 验证结果

- 探针：`python -I evidence/parsers/probe_list_pump_ev_slot11.py --write` → 33 检查 FAIL=0 → 落盘 7055 字节；`--check` → IDENTICAL；sha256sum＝eff3de00c3060d458bc7e36cbfe4cd6995300314799faf202f2b70fb827a9df1。首跑 34 检查 8 红全自身缺陷（disasm_bounded 丢 R400 续扫规则／subprocess text= 误作 encoding／0x6f2902c0 锚 token 误定／glue 带数粗数／段界缝隙 0x6f2495fa／rtti_name 误传 vt+0x2C）——逐笔修正后全绿，「自检红先核自己钉值」先例续证。
- 纯取证零 crates 触碰（cargo 门不适用）；全量未跑（多窗口令 2026-12-05）。

## 避雷清单遵守注记

前窗 sess_a7503482 开工 ReadSession 核现态＝idle（06:05Z 收班）接棒；在途窗 sess_cfac047c 零触碰；盘面 M 六件（battle/worldrender 台账·e0223/e0317/e0333/tr-battle）＝他窗在途零触碰零卷入（e0317 只读 grep 查库未写）；EVIDENCE.md/TRACKS.md/tr-glue.md 索引 token 零触碰（照 R400 纯取证先例）；对局/渲染台账零触碰。
