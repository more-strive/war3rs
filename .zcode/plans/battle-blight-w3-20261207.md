# BLIGHT-W3：R166 增补（BLIGHT-EV3）落码契约 C-B8..C-B14 消费（2026-12-08 窗，对局线纯消费写码窗）

## 目标

消费 `docs/evidence/e0278.md`「增补（BLIGHT-EV3，R166，提交 87d87cb1〔任务书落笔时 a65819ca，班前核实被改写并已推 origin，同消息同父〕）」交付的落码契约七件：

- **C-B8** ①行窗表生成式显式输入承载（FUN_6f231ea0＝FUN_6f231e40 缓存槽→FUN_6f2331d0 Bresenham 1/8 圆弧 d=3−2R/dE=6/dSE=10−4R→镜像 2R+1 行 {dx0,dx1} 8B/行＋中心 Span[r]={−r,+r} 半宽内插；产品消费=单源 `camera_fog::fog_map::bresenham_circle_spans`（E-0323 B3.4–B3.6 在库严格镜像）＋EV2 B 节消费形（行 edi=max(cy−r,0)..min(cy+r,H)、跨度行基 ebx=max(0,r−cy)×8）；引擎缓存槽 DAT_6fbe47a8/47ac＝memoization 沿留不落）；
- **C-B9** ②0x6f41 两建造体站级转录（FUN_6f41cac0 腐地需求监视体 86 条＋FUN_6f41da10 能力侧同步体 78 条；bit7 期望/实测 FUN_6f030e80(点,0x20,0)/[unit+0x5c]&0x10 门/FUN_6f66ea60+0x2000000∧0x4000000 门/or·and bit0x80 面/能力键构造沿留）；
- **C-B10** ③⑧注册派发通道显式输入（注册桩 0x6f4730b0＝push 0x6fbe7988→call 0x6f0219a0(父 tag getter 0x2b773361)→mov ecx,'Xbli'→call 0x6f0308c0；唯一调用者 0x6f4695ee＝E-0333 call 带；借出链核 FUN_6f1012b0＋BSS 单例槽 0x6fbc5fb0＋生成器 vt 0x6f9adc98——借出体 [mgr+0x10] 静态不可达沿留）；
- **C-B11** ④死码零消费不转录（FUN_6f473a10 四通道 E8/E9/.text imm/全文件 imm 全零＝死码定谳；零消费面不落码只注记；连带 FUN_6f473080 第二死码候选登记不消费）；
- **C-B12** ⑤世界重建公式（y-first rect {y_min,x_min,y_max,x_max}＋origin 对显式输入；每行 (edi∓1)×128+origin_y/(x0c−1)×128+origin_x/(x1c+1)×128+origin_x 软积软加；单格支对齐中心 ±128 不加基面；±384 不在 esi≥3 支＝勘正面）；
- **C-B13** ⑥bit15 位域机制承载（AND 0x8000 保留形已在 C-B2；新增对账写回体 FUN_6f233960/上传驱动 FUN_6f233dc0 mask=u16([+0x3c])|0x8000/噪点同表双生产者 FUN_6f2322b0 |=0x7fff 勘正候选面登记）；
- **C-B14** ⑦收敛阈值 0.001f＋动画模型（0x6fb59398=(float)0.001 u32 0x3a83126f；r' 到达/越过 [+0x40] 收尾谓词；CEffectBlight 三 f32 语义＝[+0x40] 目标/[+0x50] 步增/[+0x48] 周期/[+0x54] 步数；FUN_6f472930 74 条 ret 4 体末址 0x6f472a0d 补录）。

## 证据 ID 与依赖

- 主证：`docs/evidence/e0278.md` 增补（BLIGHT-EV3，R166）＋`evidence/summaries/blight-ev3-static.txt`（sha256 1398a65c…；S0/F/G/A/B/C/D/E 节，断言 18 项 PASS）＋`evidence/parsers/probe_e0278_blight_ev3_static.py`（17/17）。
- 交叉查库命中即引（零重复取证）：e0323 K-2③④＋B3（行窗表生成链/origin 语义）、e0259 §40/§58/§106/§127/§224/§235（CFogOfWarMap 域/噪点双生产者/上传链）、e0328 GetWorldBounds、e0298 事实③⑧/§582（FUN_6f76d960/FUN_6f724e60 四界）、e0211 增补S/boot 注册形、e0239 §2/§4/§5（tag 节点）、e0245 §33（借出链互证）、e0178 §47、E-0333（0x6f469 call 带）、E-0308（FindAbility 同形）。
- 产品现承载（升级而非重造）：`player_trig_geom/blight_core.rs`（C-B1..C-B7 面）、`camera_fog/fog_map.rs::bresenham_circle_spans`（生成式单源）、套件 `battle_blight_core_e0278`。

## 实现范围

- `crates/war3/src/world_runtime/player_trig_geom/blight_core.rs`：新增 BLIGHT-W3 节（C-B8..C-B14 常量与纯函数转录）；退役读法注记更新（FOURCC_XBLI「chunk-save tag」→注册桩 0x6f4730b0 内 mov ecx 站 0x6f4730bd；FN_TWO_POINT_BRUSH_6F473A10→死码定谳；EFFECT_GENERATOR_SINGLETON 归属→Agile 域；FN_BUILD_CONSUME_HOST_1→深体已转录；EFFECT_STEP_CLEANUP_TH 值域→0.001f 定谳；FN_EFFECT_STEP 74 条计数勘正）。
- `crates/war3/tests/battle_blight_core_e0278.rs`：w3_* 测试节扩展（七契约验收向量）。
- `docs/evidence/e0278.md`：消费注记五（直列追加，BLOBFILE 自 HEAD 字节构造、纯 LF）。
- 共享文档：`docs/EVIDENCE.md` E-0278 行开发 token、`docs/TRACKS.md` TR-BATTLE 概要段、`.zcode/plans/battle-parity-ledger.md` 新节（均 BLOBFILE 自 HEAD 字节构造）。

## 验收输入/预期（证据契约）

1. **C-B8**：`row_window_table(3, 10, 32)` 行集＝bresenham_circle_spans(3) 7 行映射（dy=−3..3→row=7..13，中心行 span {−3,+3}）；表喂 `blight_tile_core_fill(esi=3)` 产双行填站对 (row−1,row)×2；cy 贴 0 时行窗下剪（行 0 起、跨度基跳过 max(0,r−cy) 行）；生成式与 fog 单源位等价（同 r 同表）。
2. **C-B9**：监视体四臂——expected==actual→silent 零写；失配×门全开→blighted 支（FindAbility 命中→摘除＋or 0x80＋FUN_6f67ceb0）/非 blighted 支（and ~0x80＋FUN_6f67d180）；0x4000000 缺→静默跳过（无写面）；FUN_6f66ea60==0→仍进施加。同步体四臂——esi==0∧found→摘除；esi==0∧未found→零写；缺支→建＋vt+0x84 初始化＋FUN_6f46dd80 挂通知；双全∧实测∧门通→[能力+0x20] bit0x80 清＋FUN_6f41cac0 重入；双全∧实测=0→保持。
3. **C-B10**：常量钉（桩体 6 条 [0x6f4730b0,0x6f4730c7)、父 tag 0x2b773361、'Xbli' 3 站含 0x6f4730bd∈桩、FUN_6f473080 体止 0x6f4730a4、借出链 30 条/BSS 槽 0x6fbc5fb0、生成器 vt slot0/slot2/slot11）。
4. **C-B11**：死码定谳注记（四通道全零＋完备性论据）；callee 0x6f473a70 活 9 站表（与 TILE_CORE_BRUSH_SITES 第 7 站 0x6f473a5a 对合）；零行为转录。
5. **C-B12**：`world_rect_row` 软积软加位型（origin=(0,0)：edi=5/x0c=2/x1c=6→[512,128,768,896] y-first；origin=(-1024,-2048) 基面加合）；`world_rect_single` 对齐中心 ±128 不加基面（(128,384)→[256,0,512,256]）；站窗对常量。
6. **C-B13**：上传掩码 u16|0x8000；row_fill_clear 保 bit15；噪点 |=0x7fff 与 bit15 共存（同表双生产者勘正候选面）；对账/上传常量钉。
7. **C-B14**：0.001f 位型 0x3a83126f；清理谓词——|d|<0.001→收尾、r'>target→收尾、r'<target−margin→继续；gate 关→不清理；gate 开∧到达→撤布防＋stat tag 0x6f472ab0。

## 未决项（沿留，显式不猜）

- [unit+0x5c]&0x10 门业务名／[+0x3c] u16 掩码业务名／0x2b773361 业务名（BE='+w3a'）——未证登记。
- 能力键构造体 FUN_6f3f8360/FUN_6f3f7fb0、FUN_6f66ea60/FUN_6f67ceb0/FUN_6f67d180/FUN_6f3c5870/FUN_6f46dd80/FUN_6f471160/FUN_6f46f440 深体——依赖接口/显式输入沿留。
- 借出函数 [mgr+0x10] 体（0x6fbc5fb0 BSS 静态不可达）——运行期域沿留。
- 四界值（origin 对）＝地图运行期数据（装载期 FUN_6f76e960 填充）——宿主显式输入。
- FUN_6f473080 第二死码候选消费面（登记不消费）；bit15 与玩家 15 位同形共用可能＝登记面。
- GridGeom 字段值域（origin/invScale 运行期值）＝显式输入域（不变）。

## 验证结果

（聚焦口径，全量未跑〔多窗口令 2026-12-05〕；实跑读数如下）

- `battle_blight_core_e0278` **25/25**（18 既有沿守＋w3_* 七测新增：
  `w3_row_window_table_generation`／`w3_build_monitor_sync_pair`／
  `w3_registry_dispatch_channel`／`w3_dead_code_adjudication`／
  `w3_world_rect_rebuild`／`w3_bit15_upload_face`／
  `w3_effect_step_cleanup_threshold`；首跑即绿）。
- 同域回归：`battle_player_trig_geom_e0327` **7/7**＋
  `jass_tick_exec_e0211_e0231` **23/23**＋`melee_e0278` **10/10**＋
  `native_coverage_audit_e0211` **15/15**。
- `cargo check -p war3 --all-targets` **EXIT=0**（新代码零 warning；余
  warning 均为在库既有件 attack_chain/supplement_one.rs 等，非本窗触及面）。
- rustfmt --edition 2021 双触及件实跑＋`--check` 清；行尾守恒
  `git ls-files --eol` 复核（blight_core.rs/test 文件 i/lf w/lf 不变）。
- 共享 target 串行构建，LNK1104 未遇；班中编译错 3＋warning 2 当轮修实录
  （format string 大括号转义/两 import 漏/一 unused import/一 unused var）。
- evidence_index_format：**5/5 EXIT=0**（隔离树 `.local/blight-w3-iso`＝
  git archive HEAD〔87d87cb1〕＋本窗四 blob＋本窗码件叠加、独立 target、
  testdata Junction 实跑）——共享树在验证末段被 TIMER-W3 写码窗在途改动
  （timer_unit.rs/tick_consumers.rs 签名改＋ai/timer.rs tier 字段，另一
  会话在途）打破 lib 编译，按「他窗在途不代修」纪律改走隔离树，共享树内
  前述定向套件读数均在该窗改动落树前实跑取得。
- 班前核对：HEAD 87d87cb1（任务书 a65819ca 同消息同父改写已推 origin，
  origin/main=HEAD 一致）；工作树两件陈旧基残留（e0278.md/e0335.md＝
  BLOBFILE 提交不回写工作树形态，0 增纯删）已 `git checkout HEAD --` 还原；
  二进制哈希 War3.exe/Game.dll 与任务书一致。
