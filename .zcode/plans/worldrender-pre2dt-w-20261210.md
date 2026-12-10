# PRE2DT-W 世界渲染线纯消费写码窗（2026-12-10，w44 第 55 轮认领）

## 目标

纯消费 `docs/evidence/e0326.md` 增补三（PRE2-RES-EV，w44 第 52 轮，提交 4bd69c59）写码契约
R-EV3-1..3 三件：PRE2 dt 生产／序列钟／纹理施加语义承载。产品承载域＝crates render PRE2/粒子域
（PRE2-HOST-W 消费注记五既有承载：`particle2.rs`／`particle2_host.rs`／`frame3d.rs`／
`world_scene.rs`／`model3d/particles.rs`＋game_client 施加站）。

## 证据 ID 与依赖

- E-0326 增补三（事实⑫–⑮＋写码契约 R-EV3-1..3）＋增补二接口表＋消费注记五（PRE2-HOST-W）＋
  消费注记二（W19-W，密度承载沿留）；摘要 `evidence/summaries/e0326x-pre2-res.txt`
  （13,774 B，sha256 `5b9d5176c413f5dfd42ebabe278840a818dc00430b47f0c621d4e11774a6ff97`，272/272 PASS）。
- E-0326 事实②③④（filter 附加旗标 `{0x8,0xa,0xa,0xa,0x0}`／squirt 上升沿／dt 钳制 0.5）。
- E-0332/UANIM 既有承载：`world_runtime/unit_anim/clock.rs::round_half_away`（注释已引
  `0x6f7712e0` cvttss2si＋`neg eax` 位型）——序列位取整单源复用。
- 复核用字节对拍（本窗机械转录前置，非新取证）：`.local/pre2dt/a1e0_full.txt`＝
  `FUN_6f77a1e0` 线性反汇编 110 条（evidence/parsers/zero_disasm_func.py 复用，
  Game.dll sha256 `e04d1716…0c3a`，零桥只读、零 REA job）。

## 机械对拍产出（增补三事实⑭公式读法勘误候选五件——归属窗核定，本窗不改增补三正文）

1. **squirt 支自清 bit5**：`0x6f77a1fa and eax,0xffffffdf`＋`0x6f77a200` 回写 `[anim+0x54]`
   ——文档公式只记「旗 bit5 squirt→dt=0」，未记一次性自清。
2. **`[anim+0x4c]=now` 两支同走**：`0x6f77a227` 在 squirt 分支汇合点 `0x6f77a219` 之后，
   squirt/非 squirt 两路径都执行存新值——文档把「存新值」写在非 squirt 支括注内。
3. **序列位真式＝`round_half_away([anim+0x48]×dt)`**：`0x6f77a242 mulss xmm1,xmm0` 乘数是
   帧 dt（已含 ×scale），非文档写的「[anim+0x48]×scale→double→int」；取整是 ±0.5 偏置
   截断（`0x6f77a24b/a25d/a26e`，`0x6f7712e0`＝cvttss2si 助手），非 plain 截断。
4. **`FUN_6f77ba30` 返 0 → 提前 ret 三带不写**（`0x6f77a2ac..b5`）——序列步命界帧 dt 带不写，
   文档未记此早退支。
5. **序列步每帧无条件执行**（bit3 清支，`0x6f77a283..a2a7`）且 `FUN_6f77b8a0` 全局钟推由
   bit7 门（`0x6f77a270`）——与文档「旗 0x80 时 6f77b8a0 推全局钟」一致，维持。

产品语义承载：①②③按机械读法转录；④（ba30 联动早退）属序列步行为面＝R-EV3-2 沿留注记
（产品无序列激活输入，不触发）；BSS 旗 or 面（`0x6f77a21c` `[0x6fbee63c]`）＝运行期域不承载
（Q3_flags_0x6fbee63c_bss 在档）。

## 契约（落码范围）

- **R-EV3-1（dt 生产轨录）**：`particle2.rs` 新增 `AnimDtProducer`（`[anim+0x4c]` last／
  `[anim+0x54]` flags／`[anim+0x48]` seq_step 载体）＋`AnimDtSample`（dt_secs／raw_ms／
  seq_pos／band_written／squirt_consumed 审计面）＋`produce(now_ms, scale)` 逐分支转录
  （bit5 自清→dt=0；`(now−last)×scale`；last=now 两支同走；bit3→dt=0＋seq_pos=0；否则
  seq_pos=`round_half_away([anim+0x48]×dt)` 单源复用 clock.rs；带门 bit7 内 ×0.001f
  `0x3a83126f` 才入带）。宿主面：`WorldParticleHosts` 每实体自持 producer（事实⑬ W2 克隆
  独立；重建＝新对象重置），`produce_dt_of` 审计面＋`step_all_from_clock`（渲染器域）＋
  `step_all_from_clock_placed`（放置域）生产接线；game_client windowed/headless 生产帧
  接线（step 在 upload 之前）。PRE2 宿主恒复杂体（`FUN_6f7811a0 push 0x80`）＝带门恒在位。
- **R-EV3-2（序列钟）**：KPEV/KP2 采样时间=序列带区间时间——行为面＝`step_entity_placed_seq`
  （放置域序列钟输入，SeqTime 透传采样核）；渲染器域 `step_external_particles2` 既有
  SeqTime 载体（求值态→区间时间）维持；纯注记面升级承载注记（`[anim+0x58]`→×0x8c+
  `[owner+0x18]` 序列记录带→轨区间→`FUN_6f77a720`；序列步 `FUN_6f77ba30` wrap/loop 门；
  产品 `clock.rs::wrap_frame` 载体已在其域）。序列激活（哪个序列在播）＝E-0332 单位动画域，
  本窗不落，真档连续发射需激活序列的判断维持。
- **R-EV3-3（纹理施加语义）**：`Particle2Desc::render_state_record()`＝24B 渲染态记录旗字
  单源（filter 附加旗标→Unshaded `or 1`→Unfogged `or 2`，`0x6f13e3e8..a04`＋`FUN_6f19efc0`
  24B 拷 `[emitter+0x16c..0x183]`）；三消费站（lit_mode bit0／receives_fog bit1／
  depth_write bit3）收敢单源；模板贴图施加=`[+0x18c]` 纹理引用对位（真站链
  `0x6f13e3c6 FUN_6f197450`→`0x6f13e427 FUN_6f19efc0` 注记）；replaceable_id
  （`[record+0x210]`，安装体 42 项读集零命中）不参与安装——负结论维持＋向量钉。

## 未决项（不猜不补）

- `[anim+0x4c]` ctor 初值未钉：产品取 0（首帧 raw=now，发射器 `dt∈[0,0.5]` 钳制吸收）。
- `[anim+0x48]` 序列步写站（序列域）与 `FUN_6f77ba30` 联动、`FUN_6f77b8a0` 全局钟推、
  ba30 返 0 早退：R-EV3-2 序列激活域沿留（载体 `clock.rs::wrap_frame`/`round_half_away` 在档）。
- `[0x6fbee63c]` BSS 旗 or 面＝运行期域，不承载。
- FUN_6f0e37e0 缺档行为（纹理失败可达性）、replaceable_id 绘制期消费、`FUN_6f77a720`
  插值体、调度线程创建站等＝增补三沿留余额，本窗不动。
- 勘误候选五件（见上）待归属窗裁定；若成立，`AnimDtProducer` 文档措辞随裁定微调（行为面
  已按机械读法，无行为改动风险）。

## 实现范围

- `crates/war3/src/render/particle2.rs`：R-EV3-1 producer＋R-EV3-3 记录字单源＋R-EV3-2 注记
  ＋`ScalarTrackSlot::from_opt` 转 pub（向量面）。
- `crates/war3/src/render/particle2_host.rs`：宿主 dt 状态＋三步进面＋文档升级。
- `crates/war3/src/render/model3d/particles.rs`：step_external_particles2 注记升级。
- `crates/war3/src/bin/game_client/{windowed,headless}.rs`：生产帧钟驱步进接线。
- `crates/war3/tests/world_pre2_dt_e0326.rs`：新套件（向量源＝增补三字节钉＋机械对拍，非实现输出）。

## 验证结果

定向口径（全量未跑〔多窗口令 2026-12-05〕），主目录实跑：

- **新套件** `cargo test -p war3 --test world_pre2_dt_e0326`＝**10 passed / 0 failed**（t1 常量位型／t2 公式四测〔dt IEEE、squirt 自清＋两支同走、bit3 步门、序列位 round_half_away、带门〕／t3 宿主钟驱步进〔WARP〕／t4 序列钟〔WARP〕／t5 记录字＋replaceable 两测）EXIT=0。
- **同域回归六套件**＝`menu_particles_e0326` 11/11、`particles_e0235` 7/7、`render_frame3d` 13/13、`render_w19_ribb_geoset_prefs` 6/6、`world_pre2_host_e0326` 8/8、`world_scene_e0281` 4/4，合计 49/0 EXIT=0。
- `cargo check -p war3 --all-targets` EXIT=0（零 error；28 条既有警告全在他窗在途件/既有件，本窗零新增）。
- 触及六件 rustfmt 单文件幂等（`--check` 全过；检出形全 LF、无 CRLF 守卫面）。
- `cargo test --workspace --test evidence_index_format` 5/5 EXIT=0（工作树实跑）。
- 过程修正三件（测试构造，非实现翻修）：①t2 序列位向量复用同一 producer＝第二次 produce 同刻 raw 0（引擎语义，改独立 producer）；②t3/t4 初版漏算**发射器 `dt∈[0,0.5]` 钳制**（E-0322 事实④）与**段表跨段回收**——期望值改按钳制后 rate×0.5 与段表随 lifespan 展开；③t4 初版轨形 lineType 0（帧 A 保持）改 1（线性）并按**回绕段真式**（`locate`：末键后回绕首键、span 负则＋序列长）改轨形与期望值。
- 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。
