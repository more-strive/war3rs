# MENU-MAPLIST-EV 任务记录（menu 台账 R503·纯取证零码窗）

- **日期**：2026-12-19；调度派工窗（基点 HEAD=3709dd571）；GLM-5.3-Flash。
- **目标**＝消费 menu 台账 R502 沿留移交四件（E-0273 域·按需域窗）：①0x6f2d1270/0x6f2d1430 两消费语境体全形与屏类名②0x6f2d9770 旁族体全形语义③H5/H6 esi 屏对象 ctor（0x6f2d 带外装载域窗）④MapListBox 行条目分配站（E-0316 Q3 域 join 按需）。

## 证据 ID 与依赖

- 既有引用（查库先行命中即闭）：E-0316（Q3 条目加体 FUN_6f28b570·过滤跳表 0x6f28bd14·四档 type·FUN_6f2a1500 枚举重建·FUN_6f120682 strncmp·FUN_6f0909c0 装配原语语境）、E-0317（行帧类勘误 CListBoxItemWar3·分配名串 CMapListBoxItem.cpp）、E-0277（FUN_6f291b10/FUN_6f0566d0）、E-0169（FUN_6f288a20 行基 ctor·工厂注册表 FUN_6f2a4000/0x6f2a2740·FUN_6f09ef40 域）、E-0209/E-0198（基构 TD join）、E-0122（FUN_6f0aedf0 编辑框文本 getter 已闭）、E-0004b（FUN_6f29e8f0 弹窗原语）、E-0109（FUN_6f30eda0 观察者注册）、E-0002（FUN_6f30d990 BNET 魔数状态读）、E-0053⑧（0x6f120628=Storm!#401 thunk）、E-0055/E-0052/E-0118（公共尾组：FUN_6f0998e0 焦点安装·FUN_6f318130 CFadeTimer ctor·FUN_6f7c0290 CEventTimer ctor·FUN_6f7c0690 链表节点）、E-0017（FUN_6f0a0b80 CFrame 基类）、E-0020（FUN_6f0abdc0 对话框族基）、E-0061（FUN_6f09cca0 焦点移交）、E-0127（FUN_6f771125 CRT cookie）、E-0152（多类共享偏移口径）。
- 母本：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致·探针 S0 门）。
- 零 REA job（零桥 capstone＋PE 直读全程）；零 War3.exe；零运行期探针；零视觉判读；零 unicorn/执行台。

## 定谳摘要（详档 e0273.md 增补·MENU-MAPLIST-EV 节）

1. **①**＝H5BODY 0x6f2d1270 [..0x6f2d13e7) hit_cc 129 条＝CBattleNetStandardPanel vt 0x6f981ad8 slot3；H6BODY 0x6f2d1430 [..0x6f2d176c) hit_cc 315 条＝CBattleNetTeamInviteDialog vt 0x6f981f84 slot3（COL→TD→RTTI 机械走查·census E8/E9 双零）。R502 宿主定界升级为屏类名定谳。
2. **②**＝SIB 三域读站 {+0x23c,+0x240,+0x244} 逐域喂 FUN_6f0aedf0（编辑框文本 getter）＝该语境三编辑框（异类同偏移·E-0152 再证·R502「嵌套列表又一消费者」读法勘正）；进入通道＝分派表 0x6f2d9b14 tbl[1]＝[this+0xa0]==4 臂；分派宿主 0x6f2d9940（无 vt 安装·census E8 恰 1 站 0x6f2d0dda·SEH 大体多内部早退形）。
3. **③**＝BNSTD ctor 0x6f2a70c0（54 条）→基 0x6f2a71e0（14 条·FUN_6f0a0b80 CFrame）＝**CBattleNetSubPanel**；BNINV ctor 0x6f2a7290（37 条·FUN_6f0abdc0 对话框基）；析构链 0x6f2ab020（55 条）；两 ctor 四域存站零；装载域＝slot55 绑定体：BNSTD FUN_6f2bb770（MapPreferenceBox→[+0x240]·MapInfoPane→[+0x244]）＋BNINV 对偶反转（[+0x2a8]=MapInfoPane·[+0x2b0]=MapPreferenceBox）＋孪生对复钉＝R502 沿留③闭合。
4. **④**＝FUN_6f28b570 真 extent [0x6f28b570,0x6f28bd34)（过滤跳表缝合假界勘正）；分配站 0x6f28bb7b（Ordinal_401 0x268·锚 CMapList.cpp·行 0x1ac）；type 四档站逐项机读复验（E-0316 Q3 join）；**COL 走查翻案＝行条目类名 CMapListBoxData**（R502「无 COL＝RTTI 静态不可判定」负结论勘正成立·历史节不回改）。

## 未决项（沿留移交 R504 起）

①SIB 分派宿主 0x6f2d9940 类归属与 [+0xa0] 模式域语义（census 站 0x6f2d0dda 宿主未回扫）②0x6f2bf8f6/0x6f2bf950 teardown 站宿主体③BNINV 装载体 extent④分派表 case3/5/6/7 臂 own-body {0x6f2c8880,0x6f2cf240,0x6f2c8540,0x6f2d9b80}⑤H5BODY/H6BODY 余 callee 业务名（FUN_6f09cca0 焦点移交 E-0061 join 已录）。

## 实现范围

纯取证零码。crates/ 零触碰。落库件＝docs/evidence/e0273.md（增补节·BLOBFILE）＋台账 R503 节（BLOBFILE）＋docs/tracks/tr-glue.md（前沿 R503 置顶·BLOBFILE）＋docs/EVIDENCE.md（E-0273 行增补列尾加 token·混合行尾行级替换守 CR）＋evidence/parsers/probe_menu_maplist_ev.py＋evidence/summaries/menu-maplist-ev.txt（两新件 PATH=blobfile 等号形）＋本记录（工作树形）。工作件留 .local/menu-maplist-ev-r503/（recon1-5/build_probe/build_docs）不入仓。盘面他窗件零触碰零卷入（sdbhost20 两幻影 M＋CINEWIRE-EV3 三在途件）。

## 验证结果（实际输出）

- 探针 `python -I evidence/parsers/probe_menu_maplist_ev.py`＝**checks=101 fail=0 SELF-CHECK ALL PASS**。
- `--write` 双跑＋`--check` 复跑同哈希：摘要 sha256 **78dafaf29c312149053774057c1bd9002dfe00d3d9286669a465ff3808a3fc4f**（32900B 纯 LF）；探针 sha256 **1127f96162c54c6127885c162eeb0a9cabd81aa023bcf02812a808de245a1684**。
- 生成期自检红族（全自身面·机器读数为准改钉）：手抄钉值字节长度七处（vt2 双表/条目 254 串 read 长与 10 字节指令长配比）＋S55 名操作数元组形态两处＋汇总模板变量泄漏三处（CNT/AFTER_TBL token 化）＋build 模板 RTTI 名 `@@` 后缀与 token 标记撞车（三 @ 前驱修复）。
- evidence_index_format：随跑读数见台账 R503 节（提交前后各跑一次）。
- 全量未跑〔多窗口令〕。
