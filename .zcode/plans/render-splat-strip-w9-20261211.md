# SPLAT-STRIP-W9 任务记录（世界渲染线 w44 第 73 轮，2026-12-11）

## 目标

任务书 SPLAT-STRIP-W9＝世界渲染线纯消费写码窗：消费第 72 轮 SPLAT-STRIP-EV8（`dfa2c1d8`）登记的 E-0313 契约增量 E13ak–E13ar，落码范围＝注记/登记面对齐＋GL_SLOT3_BODY_END 勘正（EV8 §J 表八行；承载 `render/lightning_strip.rs`＋`fx_env/lightning/` 子目录五件形维持）。

## 开工对账

- 台账末节开工实读＝第 72 轮（EV8 `dfa2c1d8`，其「下一刀＝W9 纯消费写码窗」未消费）→本窗顺延实取**第 73 轮**；e0313.md 现读消费注记至廿四（W8 核转窗）——E13ak–E13ar 未被消费，非核转窗，全量落码。
- 动前基准哈希 certutil 实跑一致 War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 避雷清单核：WSIM-EV8 并行取证窗域（e0231/e0250/wsimev8 系/battle 台账/tr-battle）零触碰；菜单线勘误三件（glue/controls、e0325 系、menu 台账）零触碰。

## 证据 ID 与资源/REA 依赖

- 消费证据：E-0313 增补（SPLAT-STRIP-EV8）＝e0313.md §A–§J＋契约增量 E13ak–E13ar；摘要 `evidence/summaries/e0313u-splatstrip-ev8-static.txt`（86,911 B 纯 LF，sha256 `61baba953a3bb5f7ce184c0eeecc6137553cc1c6b9ead97cc958f7a7280952e8`，255/255）；详情档 §A–§J 原文＋既有 EV2–EV7 各节。
- **零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 worktree**（纯消费窗）。
- 查库复用：E-0178 §H2／E-0017/E-0055／E-0226／E-0213／E-0319／E-0231／E-0197／E-0250（52 槽属 CMissileBounce）等已在库引用（EV8 §查库复用清单）。

## 实现范围（E13ak–E13ar 逐项）

1. **E13ak**＝`FAMILY_VT_TAIL_FIRST_DWORD` 注记升级（表尾真身句＝〔可选字符串块〕→〔邻类 IG 三槽表〕→〔邻类主表〕＋逐族串块/邻类槽数＋"C<族名>" 串＝slot22 返回字面量对合）＋`FAMILY_VT_TABLE_ROWS` 注记升级（表头 IG 表句＝主表基址−0x10 三槽表＋WSIM 槽号 −4 换算句）。
2. **E13al**＝`FAMILY_VT_TABLE_ROWS` 注记升级（CRope 基表 0x6f9b618c 41 槽句＋覆写矩阵分解句 129=122+7/族格 123/多族共用覆写组 0）＋`RESOLVER_HOST_TABLE` 注记升级（s39/s40 宿主归属句＝EV6 16 站 edx 源表闭合）。
3. **E13am**＝新表 `FAMILY_S7_TYPE_ID` 九行（八族 4CC＋CRope 基类 0x422d526f；登记面不接线）＋s34 记录索引偏移句（六族 +0x78/Drain +0xb4/ManaFlare +0xa0；基值恒 −1）＋s36 周期常量句（0.1f 六族/Drain 0.0f/CRopeBase bit1 二选一）＋s35 期望值/s37 步长/s10 N 谱句。
4. **E13an**＝`FAMILY_LIFECYCLE_NOTES` 五句（启动 s41→基启动 s30→注册 0xd01d2/0xd01d3→分派 s3〔Drain switch〕→取消 s13→结束 X＋s42 重订阅）。
5. **E13ao**＝`FAMILY_MIRROR_NOTES` 四句（s14/15 布局步长 0x14/s17 IRRIIFFFII＋族插桩/s18/19 字段集机械全等/版本门 6000）。
6. **E13ap**＝`FAMILY_OBJECT_DOMAIN_NOTES` 四句（IG 三槽语义 15 张实态/八族构造链 A·B 形＋ctor·分配器实例表/CRope 构造体 283B 字段初值/记录索引字段不在构造站）。
7. **E13aq**＝`CB_FASTPATH_UNPROVEN_NOTES` ①②收窄（「静态初值不可读」→「装载初值＝0.0f（PE 零填充）」；「零条直接写指令」→「只读三通道定谳（写判定按操作数位置法）」；③④维持）＋`ADDR_CB_FASTPATH_G1/G2` 注记＋快路 g1 站 role 同步。
8. **E13ar**＝**本窗唯一产品常量勘正**＝`GL_SLOT3_BODY_END` 0x6f0e75f0→**0x6f0e75f1**＋新增 `GL_SLOT3_BODY_LEN`=273（§10.4 三方一致裁定：「377B」探针手写销案＋「端点差 272B」含端 range.end 误当开区间差 1〔同 slot13「157B」先例〕；W7 测试端点钉 0x110→0x111 同刀更新）。
9. ABSENT_FACES 条6 改写＝EV7 §H1/H5 清账移入 resolved，余额＝s10/s35/s36 业务名未证（EV8 §I.4）＋槽体/三体数值对拍＝运行期面（§I.5）；行为面零改动（登记面/注记面/一枚端点常量勘正）。

## 未决项（EV8 §I 原样续载）

- §H2 CAgentBaseAbs+0x54 槽6 接收方类名跨档裁决＝E-0267 归属窗。
- §H3 残余：取址传参后被调方是否回写零浮点常量，未逐 callee 核。
- §H4 朝向语义与 +0x230..0x23c 四域业务名＋三体数值对拍＝运行期面（他机/用户配合）。
- §I.4 s10 数值 getter／s35 关联对象／s36 周期覆写业务名未证（形状已登记）；槽体全表＝登记面产品不建模。
- 驱动宿主运行期接线（wf vt 槽 12 op0x14 面）＝EV8 §I.6 原样续载（归驱动窗）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 套件 `render_splat_strip_e0313` **45→55/55**（新增 EV8 节十测试：ev8_summary_identity_and_pass_counts／ev8_e13ak_family_table_bounds_and_tail_truth／ev8_e13al_rope_base_and_matrix_decomposition／ev8_e13am_s7_type_id_and_constants／ev8_e13an_lifecycle_closure／ev8_e13al_resolver_host_s39_s40_closure／ev8_e13ao_mirror_pairs_and_dump／ev8_e13ap_object_domain／ev8_e13aq_zero_float_constants_readonly／ev8_e13ar_gl_slot3_body_end_correction；SUM_U 钉 `61baba95…0952e8`＋PASS 255/255；UNPROVEN 键断言按 E13aq 收窄后口径更新；ABSENT_FACES resolved 清单增 EV7 §H1/H5 旧面＋新键「业务名」）。实际输出：`test result: ok. 55 passed; 0 failed`（`.local/run_test_temp.sh` 隔离通道）。
- 同域回归 **battle_fx_env 系 5 套件 41/41**（8/8/6/12/7）＋**render_splat_e0300 16/16**：全部 `test result: ok. … 0 failed`（实际输出）。
- `cargo check -p war3 --lib` **EXIT=0**（1 告警＝`erefs`∈prmaps_patrol.rs 非本窗面既有件）。
- 触及六件 rustfmt 幂等（--check IDEMPOTENT）；行尾守恒（六件索引/盘面均纯 LF 维持）。
- 首跑红核账（4 红，全改本窗钉值，零证据档改动）：①s36 继承名单摘要短名记法（E·ChainLightning/…）②§8.1 表行「表头IG」无空格（改 §2.2 锚）③§6.5 s42 行单空格④写判定勘正句载体＝详情档 §G 非摘要（分源）。

## 账目

- e0313.md 消费注记廿五（纯追加零旧句改动）；台账本窗第 73 轮节；tr-render 前沿行（第 73 轮置顶＋第 72 轮「下一刀＝W9」销案注记）；本任务记录；零 EVIDENCE.md（索引 token 归收班窗，EV7/EV8 先例）。
- 共享文件 blob 以 commit 落位前一刻 HEAD 重造；主目录 Git 操作前跑 `python -I scripts/window_stage.py sentinel --fix`；提交用 `scripts/window_stage.py commit` 按任务圈定文件。
