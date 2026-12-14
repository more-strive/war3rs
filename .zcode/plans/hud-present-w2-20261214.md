# HUD-PRESENT-W2 R343 勘正消费＋新定谳面落码窗任务记录（2026-12-14，battle 台账 R348 实取；LF）

## 窗口性质与号位

- 性质：TR-BATTLE 纯消费写码窗（零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台）。
- 号位：任务书预取 **R344**，班中让号——HUD-EMIT-W2 `ef738aa4`/`214b03af`（R344/R345 两笔）＋CAM-EDGE-EV3 `b0b2b7e8`（R346）＋HUD-TIP-EV `a098532c`（R347）依次先落库＝按「先落库保号、后到让号」**实取 R348**（落库前重读台账 HEAD blob 5133 行真尾 R347 零撞号）。
- 开工 HEAD＝63de261b（R343 落库）；落库现读 HEAD＝a098532c，班中七笔前移（R344 两笔／RENDER-W-100 f32caa4b／MENU-EV42 续 2945b981／MENU-W31 1ed2c83f／R346/R347）逐笔 `git show --stat` 核账＝**零涉本窗触及件**（cmdbar_bind/upper_buttonbar/statusbar/update_chain/battle_hud_e0333m/game_hud.rs 全部未被他窗触碰；RENDER-W-100 触及 healthbar.rs 但本窗零 import）。

## 基准与开工核验

- War3.exe sha256 `487622df…5e0f2`／Game.dll sha256 `e04d1716…0c3a` 开工实跑一致。
- 哨兵 `SENTINEL: clean`。四证据档/台账盘面＝BLOBFILE 陈旧基（M 态），消费与落档一律以 HEAD blob 为准（开工 63de261b → 落档构造基 a098532c）。
- 并行窗核：HUD-EMIT-W2（sess_fa9a2266）开工时在跑、文件面 session_hud.rs/windowed.rs/hud_emission_wiring2_r342.rs＝与本窗钉值面零交叠（后证实落库两笔零涉）。

## 证据锚（全在库，零新取证）

- R343 四档增补节（e0333 HUD-EV12／e0335 增补二／e0209 增补二／e0264 增补七）＋R340 沿留移交消费接口节。
- 摘要 `evidence/summaries/e0333n-hud-present-ev2.txt`（129/129 双跑同哈希；套件 N01 按 LF 归一 sha256 全值钉 `f4c8effbe435…d15f807`——首版测试常量中段臆写被 N01 红、实算全值自纠＝「自检红先核自己钉值」先例）。
- raw 五件（ev59-b＋ev60-a..d）体伪码抽档 68 体（.local/hud-present-w2/raw_dump/）逐句转录；零桥 capstone 对拍两处（FUN_6f3afe40 比较门极性／FUN_6f332030 内缩常量位型）。

## 消费面（实际落码）

### a) 勘正消费

1. **`FUN_6f3afe40` 绑定比较门极性翻正（产品行为面）**：asm 机械对拍（capstone 0x6f3afec1..0x6f3afedc）＝`comiss 新,[ebp+8=旧]; jb 0x6f3afee9(接受)`——**新 < 旧才换绑；新 ≥ 旧（含等值）返 0 拒**。e0335 增补二散文「新值 ≤ 旧值 → 返 0」与 R340 产品 `bind()` 极性写反；结合 B1 终裁（vt+0x2dc＝冷却剩余秒）语义自洽＝**选冷却剩余更短（最先就绪）者绑定**。cmdbar_bind.rs `bind()` 翻正；battle_hud_e0333m T03/T04/T05 期望改钉（T03 旧期望「新<旧拒/新>旧绑」整体反转为「新<旧绑/新≥旧拒」；T04c 接受查询向量改用新<旧过门向量；T05 换绑向量 11→4）；勘误在 e0335 消费注记登记（原文不改）。
2. **vt[0]=FUN_6f332030 勘正落码**（R343 B2）＝OnRect 覆写（基 0x6f0b99c0＋外框 [+0x168..+0x174]＋内框 [+0x178..+0x184] 宽高各内缩 2%，常量 0x6f97b470=0x3ca3d70a）——非「Record 绑定入口」（vt[12] 解绑编排入口原钉不变）；`on_rect_inset` 纯函数落码＋VT_COL_PLUS 注释勘正。
3. **e0209 主表注释对齐**（R343 C1）：[2]=0x6f38b700＝标量删除析构（勘正 R340「次表蹦床目标」读法）；[4]=0x6f0bce10＝矩形 getter（**产品表值 R340 已按 ev59-c 机械解码正确，勘正只在档文抄串**）；[9]=FUN_6f398340 定名落码。
4. **statusbar.rs COccupUI 未决③⑤ 升级**（R343 D3）：FUN_6f383240＝COccupUI ctor（vt 0x6f992fd8）；FUN_6f3a85d0＝COccupUI* 扩容体定谳；FUN_6f3a8990＝TRefCntPtr<CConstructUI> 扩容体；FUN_6f3ad8e0＝建造清理体；FUN_6f0bc130 第二参＝贴图挂接层透传（body 对拍）；池三 caller 容器定谳；FUN_6f3b1d80 亮黄 0xFFFFF010；0x6f3a8660（R340 POOL_RESIZE_A_VA）未涉维持沿留。

### b) R343 新定谳面落码

- **冷却遮罩驱动链**（B4）→ cmdbar_bind.rs：`cooldown_drive` 站模型（[+0x190] 门→隐旧→取记录→'lga+'∧busy 门→vt+0x2dc 读冷却→非零：懒建/回调注册/[+0x1a0]+0x90=1/Show；门败→解绑；**读数 0.0f→仅隐不绑**〔档面「归零时解绑」以伪码收窄＝LAB_6f3b5922 直出，解绑只在门败臂——消费注记登记〕）＋`cooldown_build_ops` 七站＋`cooldown_callback`；COOLDOWN_* 常量族（B1 旗门 0x200/0x400＋[+0xd0]->vt+0x18＋CSimpleGlueFrame vt/Hide/Show＋三组附加子帧＋ctor 常量）。
- **图标装载链**（B4k/l）→ 新 cmdbar_icon.rs：`load_chain`/`slot_load`/`base_name`（0x5c→0x2f）/`disabled_path`（%sDIS%s，(dir,base) 序，0x104 缓冲）＋SLOT 0x15/0x16＋DefaultButton 兜底；纹理加载原语＝显式输入。
- **CSimpleButton 状态机**（C2/C3）→ 新 simple_button.rs：ctor 域（±0.001f 位型＋掩码 0x10＋**FUN_6f0bb4e0(1) 后置态 Normal＝模型以后置态承载**〔首跑红自纠：原始写 [+0x138]=0 后置 1〕）＋SetState vt[28]（[+0x13c]=flag 恒写先行；new!=cur 才切）＋按下 vt[20]/释放 vt[21]（掩码两半 btn|btn<<4：平位＝按下发事件、<<4＝释放发事件）＋Hover vt[23]/[24]。
- **[9] 装配＋SetText＋FDF 常量**（C1/C2/C4）→ upper_buttonbar.rs：`assemble_ops` 13 站（首跑红自纠：聚合行展开为显式 13 站＝悬停恰 4）＋`chat_text_keys` 模式分支＋SETTEXT_STATION_COUNTS (2,2,1)＋STATE_SLICES 四态切片＋模板/父帧几何＋ButtonPushedTextOffset（与 ctor ±0.001f 逐位对合）＋三色文本＋四静态键＋GlobalStrings 五键＋FDF/GS sha256 全值＋ALPHA ADD=3（E-0085）。SIMPLEBUTTON 状态面发射接线＝渲染线沿留维持。
- **CStatBar 世界血条**（D1）→ statusbar.rs 新增 statbar 节：类常量族＋StatType 类型表＋ctor 站序＋`statbar_tick` 0.25f 轮询＋`life_segment_color` 三段着色（asm 0x6f3bd51a..0x6f3bd59f 逐站；**首跑红自纠：ARGB G 位在 bits 8..15，中/低段打包漏 <<8**）＋unit_refresh/obj_refresh/dirty_submit/world_create_ops。屏上发射/3D 锚定投影＝render 线沿留（R99 e0223:939）不动。
- **minimap R343 增补**→ update_chain.rs：0x6f387dfb＝FUN_6f387dd0 析构体（勘正「姊妹 ctor」沿留标签）＋Ping 类 RTTI 登记＋B 表 256 槽（0x2800）三非零门 `ping_b_gate`＋`dtor_release_ops`＋Update 尾段 `update_tail_ops`（视口指示门＋[+0x187] 标脏提交）＋DIRTY_MARK_VA=0x6f0e3890 勘正锚（A4）＋BASIS_FETCH 查库引闭注记（A3）＋A6 u/v 填写站＝与 `dispatch::press_body`/`uv_to_world` 单源逐位对合（列主序 m[0]/m[3]/m[6]/m[1]/m[4]/m[7]＝+0x72c/738/744/730/73c/748）＝不复制锚补强＋DRAG_EVENT_CODE 0x10065。

### c) 消费注记四档（续号）＋套件

- e0333.md 消费注记十七／e0335.md 消费注记二（含极性勘误＋归零收窄登记）／e0209.md 消费注记八／e0264.md 消费注记九（均 BLOBFILE 自落库前 HEAD blob）。
- 新套件 `battle_hud_e0333n.rs` 9 测；改钉 `battle_hud_e0333m.rs`（T03/T04/T05 极性翻正）。

## 文件面

- 改：crates/war3/src/game_hud/{cmdbar_bind.rs,upper_buttonbar.rs,statusbar.rs,minimap/update_chain.rs}、crates/war3/src/game_hud.rs（+2 mod 行，CRLF python 保形 778=778）、crates/war3/tests/battle_hud_e0333m.rs
- 新：crates/war3/src/game_hud/{cmdbar_icon.rs,simple_button.rs}、crates/war3/tests/battle_hud_e0333n.rs、本记录
- 共享档（BLOBFILE 自 a098532c blob）：docs/evidence/{e0333,e0335,e0209,e0264}.md、docs/tracks/tr-battle.md（前沿行 R348 插入＋前沿指针段替换）、.zcode/plans/battle-parity-ledger.md（R348 节追加）

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `cargo check -p war3 --lib` EXIT=0 零 warning（12.49s 首跑）；`cargo check -p war3`（lib＋bins 默认门）EXIT=0（6.18s）。
- 新套件 battle_hud_e0333n **9/9**；改钉 battle_hud_e0333m **16/16**。
- 同域回归：battle_hud_e0333 **28/28**／e0333f **12/12**／e0333g **21/21**／e0333h **26/26**／e0333k **11/11**／hud_console_tex_e0209 **5/5**；lib 内嵌 game_hud::／minimap:: **22/22**。
- 首跑红三支全测试钉值/模型自检自纠＝「自检红先核自己钉值」写码窗同型延续：①N01 摘要 sha 中段臆写→实算全值；②N04 ctor 后置态（FUN_6f0bb4e0(1)）与 N04j 掩码两半向量（btn=0x10 发+推／btn=1 只推）；③N05 聚合行计数与 FDF 0.0 原文格式；另模型侧两处自纠（assemble_ops 展开 13 站、life_segment_color G 位 <<8）。
- rustfmt 触及八件 --check CLEAN；行尾守恒（触及件 i/lf w/lf 全保持 cr=0；game_hud.rs i/crlf w/crlf 保持 CR=LF=778）。

## 未决项（沿留移交）

- 面 B 尾项：FUN_6f398b30 冷却进度归一化算式体级（R343 低优沿留维持）——回调进度仍显式输入。
- 面 A 尾项：+0x5b4/+0x198 0x1cB 节点 Draw 内批次用途（R343 低优沿留维持）。
- SIMPLEBUTTON 状态面（四态贴图/文本）屏上发射接线＝渲染线沿留（CAM-CONSOLE 消费注记沿留句不动）；CStatBar 屏上发射/3D 锚定投影＝render 线 R99 沿留⑤。
- statusbar POOL_RESIZE_A_VA（0x6f3a8660）归属＝R343 未涉维持。
- tip 域＝R347 HUD-TIP-EV63 取证域（消费归其转窗）；食帧 FoodCeiling 地图 Misc 源接线＝HUD-EMIT-W2 沿留。
