# K2 帧面批 B/C + 口径标定（2026-11-19，菜单驱动窗 w26·续解锁窗口）

批 A 教训（时序 bug 修正在案）：①recorder 先于 War3 起=找不到窗口退码 3
（bundle 全缺——`| head` 截断杀进程教训叠加）；②**正解=War3 单跑冷启+
探针闭环导航+recorder 后起串采**（批 B/C 形态，War3 跑数最小化）。

产物（本目录）：批 B 五屏 bundle+drive（options-3/skirmish-5/customcamp-6/
campaign-7/loadsaved-14）+批 C 两份（**lmjoin-8**/skirmish-5-r2 跨跑方差
对）。sha256 清单随档。

## 菜单相位可达集帧面采集完成（任务 1 收口）

| 屏 | 采集 | 帧数 | 坍缩视觉态 | 备注 |
|---|---|---|---|---|
| 2 MainMenu | D4 批 | 1825 | 482 | 全链含导航过渡 |
| 3 Options | 批 B | 584 | 6 | 近静态 |
| 4 SP/13 VR | D4 批 | （链内） | — | 全链 |
| 5 Skirmish | 批 B/C ×2 | 534/679 | **2/149** | 跨跑方差对 |
| 6 CustomCampaign | 批 B | 686 | 69 | |
| 7 Campaign | 批 B | 585 | 203 | 动画丰富 |
| 8 **LMJoin** | 批 C | 835 | 55 | **LAN 路真机打通**（点钮 2.0s 到屏 8——E-0271 LAN 链无网环境真机坐实；FUN_6f840080 门实测放行） |
| 14 LoadSaved | 批 B | 573 | 2 | 静态列表屏 |

**不可达集注记**（菜单相位纯导航不可达，归各自域）：0 Title=冷启瞬时窗
（可另批抢拍）；1 Loading/12 ScoreScreen=对局路；9 LMCreate/10 LMLoad=
LAN 创建/装载子路（LMJoin 后续）；11 GameChatroom=房间路；15 BN Main=
网络路（批 C BN 探路=tab_to 12 次未中 BattleNetButton——TAB 环向位，
未追）；16-23=模态/子屏/对局面（E-0277 定谳族）。

## 口径标定定谳（任务 2 核心）

**跨跑方差实测**（skirmish 同屏 r1 vs r2，`harness_differ --frame-collapse`）：
- FRAMES pass=false：r1 坍缩 **2** 态 vs r2 坍缩 **153** 态（同导航同屏，
  首坍缩帧即异）；PCM 45/45 段全互异不对齐（录音时钟漂移）；EVENTS
  pass（双方 0）。
- 与 K2 §6（11-12 批「同一场景 4.4~96fps/40~201 互异」）同族坐实：
  **原版帧位级跨跑自身不重合**（DDA 到达节奏/动画相位/音频时钟三源
  方差）。
- **正式验收口径定谳（三件套）**：①探针状态机序（7/7 链+批 B/C 逐屏
  verdict 9/9）；②坍缩视觉态**特征级**（静态屏 {2,3,6} 态/动画屏
  {55,69,203,482} 态的数量级与分布——非逐帧值）；③EVENTS 序相等。
  **逐帧位级对拍按设计不可行**（原版自身跨跑即异）——「重建 vs 原版」
  的视觉一致性验收=特征级+状态序，不以帧哈希序列相等为门槛。
- differ 兼容：schema `environment` 加法键主树已支持——报错源=旧 exe
  未带 `--features harness` build（非 schema bug）；本批以 feature build
  复跑通过。

## Logo 面勘误（任务 3 附注）

E-0233「MainMenuLogo 装配未纳入（CMainMenu 槽55 面未闭）」注记**过时**：
e0166 槽55 表在案（`WarCraftIIILogo@+0x20c SPRITE depth1`，版本化资产
`MainMenuLogo_V%d` 经 FUN_6f324ad0→vt+0xe8 安装=E-0134 §③）+
`fdf/slot55/targets.rs` LOGO_INSTALL_VT_OFF 在库+FDF 树 cframe tests
已断言 find_child——**FDF sprite 帧面=帧树装载内已有**；Logo_V%d.mdx
3D 资产消费站=E-0134 §③ 域（menuflow 侧发射状态归 frameui/sprite quad
后续核验，非「未闭」态）。
