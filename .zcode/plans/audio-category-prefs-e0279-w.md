# 音频偏好接入播放门控（消费刀：E-0279 增补⑮⑯③ × E-0129 事实③⑦ × E-0127 AudioApply）

- 认领：2026-12-10，AUDIO-CAT-W（音频台账轮 15 的消费）。接续本刀草稿基点 `52f19b8` 时的文件范围，本轮复核 HEAD `ab6b41881d963ac07c9afab4da43a0f04408f364`，哨兵确认 index 等于 HEAD。屏 3 下拉窗与 LAN 窗的工作区改动另有归属。
- 目标二进制哈希门：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（testdata/WarcraftIIIFrozenThrone 实读同值）。
- 性质：纯消费写码刀——零 REA job、零 Unicorn 重跑、零 War3.exe 启动/attach、零视觉/OCR。

## 1. 目标

把已登记的音频偏好（七键）接到实际播放门控：类别位字 `DAT_6fb694a4`
（初值 `0xffffffff`）由偏好应用链 `FUN_6f023310` 音频臂经
`FUN_6f33d2c0(ecx=掩码, edx=偏好值, push 0)` 改写，播放侧各门按位判读。
本窗三件事：

1. 位字段落码：七键↔掩码单一源 + 清/置/差集语义 + 顶层联动体；
2. 播放入口极性校正：bit3（音效总门）**置=开、清=禁**（现码 4 处把置位当禁用）；
3. 生效边接线：偏好应用事件 → AudioDirector 位字；菜单初值由
   `master::SCREEN_MUSIC`（只开 music）纠正为 `0xffffffff`。

## 2. 证据（全部在库，先查后写）

- `docs/evidence/e0279.md` 增补⑮（位↔偏键跳表、初值 0xffffffff、掩码集
  `{1,2,8,0x10,0x20,0x200,0x400}`、0x40/0x80 恒开）＋增补⑯③（消费站全表、
  `FUN_6f33d2c0` 三态联动、消费门真字节）。
- `evidence/summaries/e0279d-audio-ev4.txt`（135/135，sha256 `f129e03f…`）：
  「bc20 bit3 清→master sounds disabled, aborting」「b670 bit9 清→零、
  置+0x6fb6949c→到达」「bit9 差集清/置触发 FUN_6f339290(ecx=0/1)=音乐停/重建」。
- `evidence/summaries/e0279c-audio-ev3.txt` ⑥（掩码集与 0x40/0x80 恒开）。
- `docs/evidence/e0129.md` 事实③（`FUN_6f33bc20` 门序：bit3 门→bit8 直配
  `FUN_6f32da10(0,0,0,0,0,0)`）＋事实④（`FUN_6f33b670` bit9+`0x6fb6949c` 双门）
  ＋事实⑦（通道类位门）；收口注记（2026-12-10）。
- `docs/evidence/e0032.md`（`FUN_6f023310` 分派，29 分支）＋`docs/evidence/e0127.md`
  第 27 行（0x18/0x19/0x1a/0x1c/0x1e/0x1f/0x20 同形 `FUN_6f33d2c0(0)` 旧记法）。
- **原始字节（在库，非新取证）**：
  - `evidence/summaries/e0300-w44g-cliffskirt-probe.txt` 7122–7420 行
    `FUN_6f023310` 全函数反汇编——七臂逐条：`mov edx,[ebp+0xc]`（偏好值）、
    `mov ecx,{1,2,0x200,8,0x400,0x10,0x20}`、`push 0`、`call 0x6f33d2c0`。
  - `evidence/parsers/e0279c_static_a.py` `s_catbits`——`c:clear-primitive`
    （`not eax;and eax,ebx;xor ebx,eax;cmovne`；`je` 零差集早退→写回→
    `call 6f329770/6f3262c0/6f144700`）、`c:set-primitive`（`or eax,ecx;xor
    ebx,eax;cmovne`→写回→`edx=1`+`call 6f329770`）、`c:wrapper`（`test edx,edx`
    →`6f339a60`／`6f3399d0`，`ret 4`）、`c:wrapper-callers-13-masks`、
    `c:file-init-all-on`（文件镜像 `0xffffffff`）。
  - `evidence/parsers/e0279d_bench.py` `t7`（7 掩码 × 清/置位字终值、差集从动
    `fromDrv` 触发位集、bit9 双态 `musicStop` ecx=0/1）、`t8`（bc20/b670/b890
    消费门真字节）。

## 3. 门契约（输入 / 预期 / 适用调用方）

| 门 | 位（掩码） | 输入 | 预期 | 适用调用方 |
|---|---|---|---|---|
| 音效总门 | bit3 `0x8` | 位字 bit3 | **清=禁**（零装载零新播）；置=过本级门 | bc20 点击/池事件直配、da10 direct 2D/3D/池单位/变体/标签 |
| 点击直配 | bit8 `0x100` | 位字 bit8 ∧ `check` | 置=全零参播（`PlayRequest::zeroed`）；清=满幅参播 | `play_click_sound`、`play_event_sound_pooled`（bc20 bit8 臂） |
| 屏乐门 | bit9 `0x200` ∧ 锁存 `0x6fb6949c` | 两位 | 任一空=Gated（零装载零播放）；两位齐=放行 | `enter_screen`、`play_page_music_pooled`（b670 门） |
| 循环帧样本门 | bit3 `0x8` ∧ bit10 `0x400` | 构造记录 flags\|0x408，其中 flags&8 引出 bit10 | 任一清则不启动新样本，保留原有旧柄收尾；独立于屏乐选择结果 | direct `enter_screen` 和 `play_loop_frame_pooled`，raw e129c 的 339670→33ba00 |
| 通道类门 | bit4/5/6/7/8/10 | b890 首栈参 tag ∧ 独立通道位字 | 下层仍需 bit3；tag=0x20/0x40/0x80/0x100/0x200/0x400 分别测试对应类别位 | 已有菜单点击和池事件包装属 bc20，池单位和 direct 2D/3D 属 da10。b890 包装调用者的 SND 与 ConstructingBuilding 接线沿留 |
| 类别掩码 | 七键 | 偏好 id→掩码 | 0x18→0x1／0x19→0x2／0x1a→0x200／0x1c→0x8／0x1e→0x400／0x1f→0x10／0x20→0x20 | `prefs::apply_dispatch` 音频臂、菜单生效边 |

生效站以已入库 E-0289 增补二和 e116a raw 为准。控件 case 6/8/0xb 即分派音乐/音效/环境音。OK 用现有缓存写与分发，尾站另行保存。Cancel 的差异重读走同一音频分发。菜单启动在已有加载后按 E-0127 批量顺序消费七臂。每条分派保留自身掩码和启用态，批内连续改同一键也按原顺序观察停乐。

## 4. 实现范围与依赖

- audio/category.rs 承载类别位字常量、七键掩码表、清置与差集。prefs/apply.rs 由该表生成 AudioApply 分派项，保留栈参 0 并记录掩码与启用态。
- 菜单装配复用 E-0032 的 RuntimePreferences 与 E-0127 的 apply_loaded 和 BATCH_APPLY_ORDER。现有 PrefApplied 携带 AudioApply；点击/键盘批、定时器批及控件编辑通道在切屏前消费。OK 仍按原有缓存写和保存入口，Cancel 的差异重读也发出 PrefApplied。
- AudioDirector 的 direct/pooled 共用类别门判读。屏乐关闭调用现有全停入口；开启按锁存进入下一次屏乐评估。循环帧受 bit3/bit10 门约束，保持独立于屏乐选择。
- 原始结果：e129a/b/c raw 匹配 E-0129 已登记 SHA-256；e32-pref 系列 raw 匹配 E-0032 已登记 SHA-256；e116a-optcases raw SHA-256 beb1e2774a0dc7648393465b2a85e04e14f361a923d4dd81f1e2542015f9dae5。逐层解析 content[].text 的 JSON 与 normalized_result，e32 表基址批的两条 isError 跳过。位掩码与分派寄存器以在库 e0300 反汇编补足 Ghidra 的栈参记法。
- 真档菜单录音走现有 War3Patch.mpq（SHA-256 873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f）内 UI\war3skins.txt 的 PatchResolver 路径。沿用版本化名称与已有归档解析，默认覆盖顺序见 E-0003/E-0130。其余录音与门控检查以注入音源、注册表内存后端和 recording 承载。

## 5. 验收

1. 七键从全置位初值前进，分别测试清、置、同值重写及其他位同时含 0/1 的保留向量。偏好非零值包含负值。
2. bit3 清时 direct 点击、2D/3D 经播放核与 pooled 单位、变体、事件均无新播；bit8 覆盖 direct 与 pooled 直配。屏乐覆盖两门的四种组合；循环帧在屏乐闸闭时仍按自己的两门判断。
3. recording 加载组走注入注册表的实际装载与批量 AudioApply，断言首播前位字及锁存。选项组走真档菜单、编辑通道及批消费，断言停乐一次、同值不重复停、编辑未落盘、再开启于切屏新建 Stream，以及同批 0、1 顺序生效。

## 6. 未决

- 执行台确认清位联动中 FUN_6f33fa20 的 0x400 单臂从动值为 8，0x1/0x2 的调用实参为 0。其他从动级精确值与真实设备状态沿留。bit3 清时当前样本的引擎级停止语义仍待证。
- 原版 FUN_6f339290 的执行台桩记录 ecx=0/1；函数体内部和同屏即时重播待证。产品重建边界是下一次现有屏乐入口评估。
- b890 的独立通道位字宿主、ConstructingBuilding、EVTS/AnimLookups、世界启动静音与真实音频设备分别沿留。原版点击 Find 调用与后端请求的完整菜单生产链接线另行登记。
- 屏 3 下拉的数据、命中及专属用例归分辨率窗。
- 本刀编译与测试保留邻窗对同 crate 的工作树状态。提交对白名单路径逐项核对，文档提交块从提交时 HEAD 生成。

## 7. 验证结果

- 指定套件 36/0。audio_e0129 4/0，audio_backend_e0029_e0129 10/0，audio_pool_e0237_e0129 5/0，prefs_apply_e0127 17/0。
- 补充套件 37/0。audio_category_e0279 5/0，audio_variant_e0280 6/0，soundinfo_e0279_e0280 6/0，loading_vertical_e0212_e0121 3/0，screenmgr_ext_e0008 11/0，evidence_index_format 6/0。
- cargo test -p war3 --lib audio_category_ -- --nocapture，recording 2/0（含真档菜单，未跳过）。
- cargo check -p war3 --features render,fontraster --lib --bin menu_preview，退出码 0。保留相邻模块已存在的编译警告。
- 原始实跑输出在 .local/audio-category-prefs/ 的 targeted-tests.log、recording-tests.log、cargo-check.log。
- 全量未跑（多窗口令）。
