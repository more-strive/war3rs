# AUDIO-SPLAT-W：splat 音频标签 FPT 使能门真值来源接线写码窗（2026-12-15，audio 台账轮 40）

## 目标
消费 audio 台账 R36（AUDIO-EV14）/R37（AUDIO-EV15）/R38（AUDIO-EV16）沿留④消费候选＝`soundinfo/splatkeys.rs` `splat_audio_label` FPT 使能门真值来源接线（门真值＝[obj+0x124] 值形）＋臂支旗语义承载；注记闭账（头注④「真体条件未证」空洞收口）。写码窗纪律：零 REA job、零取证（消费中证据空洞＝登记未决项，不现场投 job 不猜测填补）。

## 证据 ID 与依赖
- 消费证据：E-0134④ 增补 AUDIO-EV14（①臂支旗行级触发条件／③门关退出返 1 两出口分立／④caller 普查 e7d0 恰 1 站 0x6f76476b∈装载体）＋增补 AUDIO-EV16（③FUN_6f7274a0＝AGILE_TYPE_DATA 类型注册表查询体／④e560 门序全形＝[AGILE_TYPE_DATA+0x124] 非零＝FPT 门真值）。增补 AUDIO-EV15 为宿主全谱背景（勘正一 ×10→×9 已对齐读法）。
- 探针复核（消费前 --check 双跑）：`evidence/parsers/probe_e0134_armflag_audio_ev14.py` 165/165（sha 292ccb32…3157）＋`evidence/parsers/probe_e0134_gateintl_audio_ev16.py` 63/63（sha 47861760…c686）＝证据完好。
- 语料/真档：`Splats\SplatData.slk`（War3x.mpq）＋AnimLookups（既有套件承载，零新增）。
- 零 REA job、零新 raw、零新 E-ID；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 证据契约（F1–F5 机械事实 → C1–C5 产品承载）
- F1 门真值＝[AGILE_TYPE_DATA+0x124] 非零（funnel：FUN_6f76e7d0→FUN_6f72e520→FUN_6f72e560→FUN_6f7274a0→+0x124；EV16③④）。
- F2 门检位置＝装载体头段旗=0 臂站 0x6f76476b（查询前：0x6f76476b<0x6f764783 push esi）；旗=1 臂 `0x6f76475a jmp 0x6f764783` 直落查询＝越门（EV14①＋探针钉表 L127–140）。
- F3 门关退出＝零送达返 1（0x6f764aac mov eax,1）；`+0x3c` 未就绪返 0（0x6f7647ab xor eax,eax）两出口分立（EV14①③）。
- F4 臂支旗 [ebp-0x44]＝1 ⟺ FUN_6f76e630({x,y,z})≠0 ∧ 可行走覆载高度>struct.z（NaN/无序→0）（EV14①）。
- F5 SPL（param_2==0）不检门（旗=0 臂 SPL 走 FUN_6f1859d0 比例因子；param_2≠0 才进门）（EV14 S6①）。
- C1 承载＝`FptGate { arm_branch_flag: bool, record_mgmt_field: u32 }`（F4/F1 值形）＋`passes()`＝旗∨门开（F2 头段使能判定）。
- C2 判定＝kind==Fpt ∧ ¬passes() → `SplatAudioOutcome::FptGateClosed`；判定位置＝registry.query 前（F2）。
- C3 SPL 一律不检门（F5）。
- C4 验收向量＝`spl_fpt_arm_audio_vectors` 四形：SPL 旗=0 门关→Label("BigWaterStep")（F5）／FPT 旗=0 门开（+0x124=0x1）→Label("WaterStep")／FPT 旗=1 门关→Label("WaterStep")（F2 越门）／FPT 旗=0 门关→FptGateClosed（F3）。
- C5 未承载维持＝臂尾 Water 标签递归面（查询#2/parser#2/+0x3c 门#2/几何/尾 NULL 门）零承载（递归查询域/臂尾几何面不在档＝消费需先取证）；AGILE_TYPE_DATA 域值供给＝地形域调用方（接线归 game_client）。

## 实现范围
- `crates/war3/src/soundinfo/splatkeys.rs`（888→935 行）：①`FptGate` 值形＋`passes()`（引擎真值链全注）②`splat_audio_label` 第六参显式布尔→`FptGate`（门检位＝查询前）③`FptGateClosed` doc 补返 1／返 0 两出口分立④头注④「FPT 使能门真体条件未证」句收口划线＋窗清单补 AUDIO-SPLAT-W⑤`SplatEventKind::Fpt` doc 旗=0 臂门读法⑥Water 递归段「行级触发条件不在档不造」句解除（条件已定谳＝EV14①；递归查询域/臂尾几何面仍未取证不造＝未承载维持）。
- `crates/war3/tests/audio_splatkeys_e0279.rs`（1397→1433 行）：`spl_fpt_arm_audio_vectors` 契约向量更新（closed_gate/open_gate/bypassed_gate 三件）＋新向量「FPT 旗=1 越门（门关）→WaterStep」（0x6f76475a jmp 站级钉）＋SPL 向量全改门关件（SPL 不检门显式证明）；导入补 `FptGate`。
- 登记面：`docs/evidence/e0134.md` 消费注记 AUDIO-SPLAT-W 节＋`docs/evidence/e0279.md` 消费注记十七＋台账轮 40 节＋`docs/tracks/tr-audio.md` 待取证/前沿两行锚替换（均 BLOBFILE 自落位前 HEAD blob 53f2c995、显式 --base；e0279 孤立 CR 1 保持、tr-audio LF 11 行守恒）。

## 未决项
- 臂尾 Water 标签递归面（查询#2/parser#2/+0x3c 门#2/几何/尾 NULL 门）＝消费需先取证（递归查询域/臂尾几何面不在档；已登记台账轮 40 沿留③）。
- `AGILE_TYPE_DATA` 域值供给＝地形域调用方（game_client 接线窗；本刀输入面即其一部分）。
- 就绪门/NULL 门双败序未证（本实现先就绪门）＝头注维持原句。
- `cargo check -p war3 --all-targets` EXIT=101＝他窗在途破编译（screenmgr_bnet_e0118 DefNode `tree_id`／game_host_chain_e0212_e0209 PlayRequest `game_type_flags`＝他窗域），不代修照录。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）
- `cargo check -p war3 --lib` EXIT=0。
- `cargo test --workspace --test <audio 12 套件> --lib` EXIT=0＝**1292 passed / 0 failed / 0 ignored**（audio_splatkeys_e0279 28/28·backend_e0029_e0129 10·category_e0279 5·category_e0279b 7·e0129 4·pool_e0237_e0129 5·sm_console_e0279 9·splatkeys_e0279 28·variant_e0280 6·battle_doodad_audio_e0324 4·animlookups_e0279 7·soundinfo_e0279_e0280 6·tail_win_audio_render_20261203 17·lib 1184）。日志 `.local/audio-splat-w/test.log`。
- rustfmt `--edition 2021 --check` 两触及件 CLEAN；行尾守恒（splatkeys.rs 纯 LF CR=0 888→935 行；tests 纯 LF CR=0 1397→1433 行）。
- 消费前探针 --check 复核 165/165＋63/63 同哈希。

## 开工核对与盘面
- 开工 ReadSession 核前窗 sess_7bbd43ed＝idle 收班；git log 证实 R38 AUDIO-EV16（49101f41）/R39 AUDIO-EV17（53f2c995）已落库＝消费面交接句现读对齐（EV17 沿留③「消费面交接维持」）。
- fetch TLS 断开→直连 `git -c http.proxy= -c https.proxy= fetch` 通；开窗 HEAD 53f2c995。
- 台账取号：HEAD blob 末节轮 39（工作树陈旧基 388 行＝BLOBFILE 不回写陷阱，HEAD blob 394 行）＝本窗取轮 40。
- 盘面 M 十件（battle/worldrender 台账·e0109/e0169/e0223/e0317/e0321/e0333/tr-battle/tr-storm）＋未跟踪 probe_slotload_ev3.py＝他窗在途，零触碰零代修零卷入。
