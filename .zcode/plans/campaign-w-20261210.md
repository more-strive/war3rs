# CAMPAIGN-W 战役域纯消费写码窗任务记录（2026-12-11，对局台账 R229）

## 目标

消费 E-0323 增补 CAM-EV2（battle 台账 R226，`2301aa1d`）未决②③定谳可落码面：

1. **未决③ 战役按钮落盘键格式**（定谳 ⑴–⑸）：`%s_%s` 重新定性为内存存储键（非 INI 节名）＋ `Button%02d`/`Version%06d`/`[Mojo][Jojo]`/独立 `<档案目录>\<w3n 主干>.w3p` 键空间按 ⑶–⑸ 对齐。
2. **未决② .mdx 过场相机轨迹**（定谳 ⑴–⑹）：SetCinematicCamera 装载链（FUN_6f345f40）/场景槽提供者记录机（FUN_6f18ecd0 族）/模式机（FUN_6f347330）/槽 3/4 回调体（FUN_6f341d10/6f341c70）按 ⑴–⑹ 落 `camstate/`。

## 开工核对

- 基准身份 certutil 实跑核符：`War3.exe` `487622df…e5e0f2`（475,248 B）、`Game.dll` `e04d1716…d0c3a`（13,187,048 B）。
- 开工 HEAD＝`08c8eeeb`（MENU-TABNAV-W 落库，菜单台账 R179；本窗文件域零交集）。哨兵 `SENTINEL: clean`。
- 台账号位：任务书原记「班中至 R227 已落〔AI-FMT-W〕」；实读台账末节＝R228（GAME-TICK-W，`266cebde`）已落库 ⇒ 本窗顺延取 **R229**。
- 工作树在途件实态：`menuflow/cornerseq.rs`/`menuflow/maplist.rs`/`render/frameui/editbox.rs`（他窗在途）＋三份外部窗任务记录（loadchain-accept×2/menu-lobby-textx）——零触碰零卷入；本窗文件域（glue/campaign 系/camstate 系）开工时全部干净。

## 证据对账（查库命中即引；零新 REA job）

- **E-0323 增补 CAM-EV2**（`docs/evidence/e0323.md`「增补 CAM-EV2」节＋`evidence/summaries/e0323-cam-ev2-static.txt` sha256 `e9551e92…e1fee` PASS=91＋`evidence/summaries/e0323-cam-ev2-emu.txt` sha256 `2a371e1c…8f183f` PASS=16，双跑同哈希在档）：未决②③已闭（⑴–⑸），沿留㊀–㊃（②）与㊀–㊂（③）不阻塞消费。
- **E-0329**（`docs/evidence/e0329.md`）：Q2 原文「按 `"%s_%s"` 查/建**哈希表项**」——产品 `custom_campaign_progress_key` 的内存键建模与 E-0329 语义对合；CAM-EV2 ⑸ 勘正候选（`%s_%s` 非 INI 节名）针对的是 campaign_profile.rs 的「自定义战役进度按节名写 Campaigns.w3p」扩展建模。
- **E-0323 原窗 C1–C5 消费注记一**（R66）：`world_runtime/camera_fog/` 61 名桥现状——`set_cinematic_camera` 仅 `mode=1+模型名`（C5 首批形态「.mdx 轨迹解析交渲染/资产面」），CAM-EV2 ⑴–⑹ 为其深化，不推翻。
- **E-0235 刀5**（CAMS 块格式）／**E-0302**（键轨采样族）／**E-0332**（模型动画时钟）：⑹ 引用不重证。
- **CAM-W R225 先例**（`camstate/tween_registry.rs`）：轴角一般轴/flag==0 归一支＝UNPROVEN 只落种子轴钉值域；逐帧 delta 溯源＝沿留 ㊀——装载链 `FUN_6f1a9320` 轴角站按同源种子轴形借用＋UNPROVEN 注记。

## 产品现状对账（差距面清单）

- `glue/campaign.rs`：E-0329/E-0322 面（战役表/64 位掩码/难度回写/`%s_%s` 键构造）。差距＝CAM-EV2 键空间（Button%02d/Version%06d/Mojo-Jojo/独立 .w3p）整体缺席。
- `glue/campaign_profile.rs`：Campaigns.w3p INI 读写器＋`from/to_campaign_progress` 将 custom_entries 以 `%s_%s` 键为节名写读——**CAM-EV2 ⑸ 勘正候选命中的错位建模**（无证据支撑的 INI 节名定性）。
- `camstate/camera.rs`（CAM-W R225）：GameCamera 运行态（域 tween/pan/quickpos/bounds）——场景交接域（+0x34/+0x38/+0x44/+0x48/+0x50..+0x58/+0x60..+0x80/+0x1cc）与槽协议缺席。
- `world_runtime/camera_fog/`：不在本窗文件域（任务书白名单＝glue/campaign 系＋camstate/＋新套件），零触碰。

## 消费取舍清单

### A 面（③，落 `glue/campaign.rs`＋`glue/campaign_profile.rs`）

1. **`%s_%s` 定性勘正**（CAM-EV2 ⑸）：`custom_campaign_progress_key` 文档头勘正＝内存存储键（DAT_6fbe44bc CampaignProfiles 哈希键→节对象）；键第二分量 `FUN_6f154010()` 体级沿留㊁按 E-0329 `w3n_stem` 建模语义对合（CAM-EV2 ⑸ 原话「语义对合不受影响」）——**函数签名与行为不动**，只改定性。
2. **campaign_profile.rs 的 `from/to_campaign_progress`/`get_custom_campaign_entry`（`%s_%s` 键按节名写读 Campaigns.w3p）**＝保留为产品承载面（E-0329 C1 已验收契约，不回滚他刀成品）＋文档头勘正注记指向 CAM-EV2 ⑸ 与沿留㊂（`.w3v`/`.w3p` 键空间关系未对帐）。勘正处置＝登记定性＋新增正确键空间 API，不改既有行为面。
3. **新增键空间**（CAM-EV2 ⑶–⑸，全部钉值机械摘摘要）：`campaign_button_key`（`"%s%02d"+"Button"`，≥100 自然溢出——emu V1 六向量 0/1/7/42/99/100→Button00/01/07/42/99/100）；`campaign_version_section`（`"%s%06d"+"Version"`，非负机械语义；负版本＝Storm!578=`_vsnprintf` 规范 0-flag 语义承载，探针无执行台向量如实注记）；`CAMPAIGN_PROFILE_STAMP_SECTION/KEY`（`[Mojo][Jojo]`）；`custom_campaign_profile_path`（`FUN_6f214990`：`<档案目录>\<w3n 主干>.w3p`）。
4. **节对象与存储模型**（⑵）：`CampaignProfileSection`（`+0x100` 键名拷贝/`+0xc8` 版本 −1 初值/`+0xcc` PROFILE 文档）＋`CampaignProfilesStore`（DAT_6fbe44bc 单例，`"%s_%s"` 哈希键→节对象）＋`CampaignContext`（`[0x6fbee150]+4` 上下文旗＝`FUN_6f770780` 门；旗写方未钉显式置位承载）。
5. **读写核**（⑴⑷）：Get/SetCustomCampaignButtonVisible 门序（无上下文 Get 返 false/Set 静默）；读核 `FUN_6f214d40`（节名→查键→值解析→bool 化 neg/sbb/neg）；写核 `FUN_6f22b620`（`"%d"` 格式化写）。
6. **值解析** `FUN_6f18ac30`：strtol base 0 支落码（十进制/0x 十六进制/0 八进制/前导空白）；引号四字符打包支＝打包字节序未钉→结构化拒绝（None），不猜。
7. **落盘门链** `FUN_6f229530`：版本戳（`FUN_6f22ee10`：PROFILE 文档写 `[Mojo] Jojo`=当前版本；读侧 `FUN_6f20af20` 沿留㊁显式供给）→磁盘空间门（`FUN_6f156870` GetDiskFreeSpaceExA，不足返 PROFILE_NEEDDISKSPACE）→路径建（`FUN_6f214990`）→序列化落盘；弹窗面 `FUN_6f29e8f0` 不在 headless 承载。

### B 面（②，落 `camstate/cinematic.rs` 新档＋`camstate.rs` 挂载）

1. **槽协议记录机**（⑵）：`SceneSlotRecord`（flags `+0xd`/cb `+0x10`/ctx `+0x14`/优先级 `+0x18` f32/读缓存 `+0x1c..`）＋`SceneSlotContainer`（每槽一 record 直译＋链审计序）＋注册核（flags|=0x4）＋读门（bit2 已注册门→有提供者回调刷缓存）＋写原语（槽 3 12B/槽 4 36B/槽 6 标量）＋掩码混合写（mask=0 全替换＝装载链调用形）＋清站形。包装号全表常量（ec00=1/ebe0=2/ecb0=3/eb80=4/eb40=5/edb0=5/ed70=6）。
   - **结构取舍**：同槽多站（常态槽 6 载体×6＋FARZ；槽 3 Tick＋源噪声）的 record 池/链复用结构未逐字钉——按「活跃 provider（末注册胜）＋审计序」承载并注记。
2. **模式机** `FUN_6f347330`（⑴⑤）：`[cam+0x38]` 等值早退；1→电影注册；0/2→旧场景对象释放＋`+0x34=+0x40`＋常态注册；其他值＝写回无注册臂（臂体未钉审计承载）；尾站活动槽重申＝审计计数。
3. **提供者注册**（⑶）：常态（FUN_6f346850）＝Tick 槽 3 优先级 0＋源噪声站槽 3 优先级 −1.0f（0xbf800000）＋槽 6 载体×6（disp `+0x174/+0xfc/+0x12c/+0x144/+0x18c/+0x15c`）＋FARZ 近门；电影（FUN_6f346730）＝清站 3+7→位置回调槽 3＋朝向回调槽 4。
4. **回调体真体**（⑷⑸ emu V2/V3 真字节）：位置回调＝锁定门→tween 目标读/锁定单位位置（`+0x50..+0x58` 偏移仅锁定支施加）→边界投影→`+0x1cc`=0 支（x/y +0.0 零偏置＋z+=载体读）→写回；`+0x1cc`=1 支＝emu 未跑结构化 Pending（返回 None 不写回）。朝向回调＝锁定∧校验∧+0x48→单位精灵槽 4 读（注入形状）；回退支＝`cam+0x60..0x80` 36B 逐字节透传（V2 两向量钉值）。引擎资产域经 `SceneDomainRead`/`CinematicModelAsset` trait 注入（CAM-W `ManagerDomainRead` 先例）。
5. **FARZ 近门** `FUN_6f341ea0`：`farz < nearz+0.01 → nearz+0.01`。
6. **装载链模型** `FUN_6f345f40`（⑴）：①建精灵（Mini/Uber 分派枚举）＋装载→②取相机对象（失败＝释放＋清理＋Err）→③活动相机交换（旧柄≠默认且≠0 释放＋`[CGameUI+0x140]` 槽）→④场景变换初始化（槽 6 标量 100.0f＝沿留㊂ 业务名未定照录／槽 3 掩码混合写 mask=0／槽 4 朝向：ROTATION 回卷→轴角 (0,0,1)→`cam+0x60`→槽 4 原语）→⑤模式机 (1)。站序审计位逐站承载。
7. **CAMS 形状锚**（⑹ 引用不重证）：`cams_scene_camera`（pos@+0x50/target@+0x98＋KCTR/KTTR/KCRL/KCVS 键轨段名）。

### 缺席登记面（不猜，沿留移交）

- **沿留㊀（②）**：场景对象侧逐帧轨迹采样站（sprite 内 CAMS 相机对象 pos/target/roll 由模型动画系统求值后写入的精确函数）未钉——采样执行体不落码；键轨插值＝E-0302 采样族、时间轴＝E-0332 时钟，均引用不落码。
- **沿留㊁（②）**：模式 1 时世界视图取场景相机（[CGameUI+0x140] 链）还是 CCameraWar3 槽缓存，E-0254 `FUN_6f37be80` ECX 归属未对帐。
- **沿留㊂（②）**：`FUN_6f18ed50` 槽 6 标量 100.0f 业务名未定。
- **沿留㊃（②）**：`FUN_6f341f10` 内派生噪声域与 CAM-EV ⑻ 原生域关系未对帐（噪声 tick 面＝CAM-W「按需接线」取舍，本窗不越 scope）。
- **沿留㊀（③）**：`[obj+0xc8]` 版本号写方（战役装载回填站）未钉——显式置位承载。
- **沿留㊁（③）**：`FUN_6f154010`/`FUN_6f20af20` 体级语义未逐字展开——显式供给承载。
- **沿留㊂（③）**：`.w3v` 战役存档与 `.w3p` 键空间关系未对帐——E-0329 Campaigns.w3p 面保留产品承载＋勘正注记。
- **UNPROVEN**：`FUN_6f1a9320`（装载链轴角 flag=0）体未逐字钉——种子轴 (0,0,1) 同源形借用（单位轴归一恒等＝分析师推断非证据钉值），装载链测试只断站序与通道一致性不断矩阵数值；位置回调校验拒支/锁定支 z 通道细节＝emu 未跑合并承载＋注记。

## 实现范围

- `crates/war3/src/glue/campaign.rs`（增量）：`%s_%s` 定性勘正文档＋键空间常量 5＋构造器 3。
- `crates/war3/src/glue/campaign_profile.rs`（增量）：import 扩充＋`parse_profile_value`＋`CampaignProfileSection`＋`CampaignProfilesStore`＋`CampaignContext`（含 save_active_section 落盘门链模型）。
- `crates/war3/src/camstate/cinematic.rs`（新档，纯 LF）：§1 VA 锚/槽域常量→§2 槽协议记录机→§3 场景交接域状态→§4 回调体真体→§5 模式机与注册→§6 装载链模型→§7 CAMS 形状锚。
- `crates/war3/src/camstate.rs`（挂载）：`mod cinematic;`＋`pub use`＋子模块注记行更新。
- `crates/war3/tests/battle_campaign_cam_e0323.rs`（新套件，纯 LF）：10 测试（证据身份钉值/Button V1 六向量/节名路径版本戳/上下文门与读写核/落盘门链/槽协议/模式机与注册站表/FARZ 门/位置回调 V3/朝向回调 V2/装载链站序/CAMS 锚＋沿留红线）。

## 验证结果

（`.local/run_test_temp.sh` 隔离通道实际输出；全量未跑〔多窗口令 2026-12-05〕）

- **新套件 `battle_campaign_cam_e0323`：12 passed; 0 failed**（rustfmt 后复跑仍绿）——证据身份钉值（两摘要 sha256＋PASS=91/16＋双 DLL sha/体量行）／Button%02d 六向量（emu V1 机械摘）／节名/路径/版本戳常量与摘要钉值行复读／上下文门与读写核（strtol base 0 七向量＋bool 化＋写核落位）／落盘门链（版本戳 [Mojo]Jojo＋空间门＋`FUN_6f214990` 路径形）／槽协议（包装号全表/注册 flags|4/未注册拒读/分派读 V3 刷缓存/掩码混合写两极/清站形）／模式机（等值早退/电影注册站表/常态恢复＋场景对象释放/载体 disp/其他值写回臂/尾站重申计数）／FARZ 近门／位置回调 V3（[100,200,312.5]＋零偏置＋写捕获＋幂等＋锁定支偏移施加＋pan-z 支 None）／朝向回调 V2（36B 透传两向量＋锁定注入＋不跟随回退）／装载链站序（13 站投影＋槽 4 通道一致性不断矩阵值＋失败支释放）／CAMS 锚＋沿留红线（源码含沿留㊀–㊃＋UNPROVEN）。
- **同域回归五套件全绿**：`battle_camtw_e0323` 19/19（CAM-W R225——camstate 挂载新子模块后仍绿）／`camera_state_e0213` 15/15／`camstate_e0213` 16/16／`menu_sp_closure_e0329` 6/6（glue/campaign 消费套件——E-0329 面行为不变）／`battle_camera_fog_e0323` 6/6。合计定向 6 套件 74/0。
- **lib 内嵌单测**：`glue::campaign_profile::tests` 2/2。
- `cargo check -p war3 --lib` EXIT=0（唯一 warning＝`world_sim_sub/prmaps_patrol.rs:257 erefs` 未用变量，R228 落库既有面、他窗域，本窗新增零 warning）。
- **触及五件 rustfmt --check 幂等全 OK**；行尾守恒逐件复核＝`glue/campaign.rs` 纯 CRLF 796、`glue/campaign_profile.rs` 纯 CRLF 573（rustfmt 翻 LF 已按行尾守卫配方复原 CRLF 后 --check 复核过）、`camstate.rs` 纯 LF 254、`cinematic.rs` 纯 LF 630、套件纯 LF 776。
- **班中 BUILD-FAIL 如实记录**：首跑与他窗在途件 `render/lightning_strip.rs:1448` 中途态相撞（SPLAT-STRIP-W4 在途编辑 `u32` 字面量未收敛；355 行在途插入与本窗零交集）——按多窗纪律不改他窗文件救编译，后台轮询等收敛后复跑，读数以收敛后复跑为准（R227 先例）。
- **班中测试红如实记录（机械修正两笔）**：①`parse_profile_value("0x1F")` 十六进制扫描谓词误用 `is_ascii_digit`（`F` 处截断返 1 非 31）——按 radix 分谓词（hexdigit）＋`to_digit` 值转换修正；②摘要钉值行断言子串「call 6f1897b0」与原文「调 FUN_6f1897b0」不符——按摘要原文精确子串修正（自检红先核自己钉值实例）。

## 未决项

- 见「缺席登记面」；本窗零 REA job（空洞面＝CAM-EV2 沿留，归后续取证窗）。
