# HPBAR-W 世界渲染线纯消费写码窗（2026-12-10）

## 目标

消费 E-0264 增补五（HEALTHBAR-EV，w44 第53轮，提交 9271d7e9）§D 契约 V1–V7 七件全量落码——CSimpleStatusBar 血条体系纯核。世界渲染台账认领第 54 轮（52/53 已落库；开窗实读 HEAD=9271d7e9 后班中推进至 4bd69c59=PRE2-RES-EV 第52轮落库，台账末节第53轮，54 空位维持；55 由 PRE2DT-W 在途认领）。

产品承载域＝`crates/war3/src/render/healthbar.rs`（selection_circle/ubersplat_mgr 先例对齐：引擎态数据结构＋纯核行为体，屏上发射不造帧）。新套件 `crates/war3/tests/worldrender_hpbar_w_e0264.rs`。

## 证据 ID 与资源依赖

- 权威面＝`docs/evidence/e0264.md` 增补五 §A–D（HEALTHBAR-EV）＋§D 契约 V1–V7。
- 摘要＝`evidence/summaries/e0264e-healthbar-ev.txt`（sha256 LF `723d7518f8691d704599ccff8acc0a064195294f1fdae9216330f9f5b8d77d3f`，69/69 PASS）。
- 探针（向量机械源）＝`evidence/parsers/probe_e0264e_healthbar_ev.py`（sha256 `f04eecdd2878517e8007e4d5b05535badab2e993cc7faf2638dcf1d2b537d90d`）。
- 目标＝`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（testdata\WarcraftIIIFrozenThrone）。
- 同域先例＝`render/ubersplat_mgr.rs`（Record/Manager 双层）、`tests/upres_e0264/support.rs`（字节门底座，经 `#[path]` 挂载复用）。
- 纯消费：零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 契约面（增补五 §D）

- V1 CSimpleStatusBar 纯核：ctor FUN_6f0bbfa0 域表 {+0x124 脏=0、+0x128 min=0、+0x12c max=100.0f(0x42c80000)、+0x130 val=50.0f(0x42480000)、+0x134 挂帧=0}＋vt+27 FUN_6f0bc2e0 SetMinMaxValue comiss 双钳序（介于取 v、超界取界→写 +0x130＋+0x124=1）＋vt+28 FUN_6f0bc080 GetRatio=(cur−min)/(max−min)（divss）。
- V2 attach 解绑/绑序（FUN_6f0bc220）：旧帧 vt+8(1) 解绑→FUN_6f0bf9a0(frame,this,1)→[帧+0xe4]=1→[this+0x134]=帧＋脏旗。
- V3 谓词门序全序（FUN_6f5f3680）：门1 FUN_6f66e630≠0→[+0xc]=1＋返1→门2 FUN_6f67c450==0→返1→生命比 vs 0.6f([0x6fb593f4]) 低于→inc[+8]、==3→返0不置显旗→race 字母门（byte[+0x33]−0x41≤0x19='A'..'Z'）→+0x5c&0x40000000 门→0.3f([0x6fb593d8])→vt+0x12c/+0x130→FUN_6f0528b0 安全比 vs [+4] 阈值 jb→返1→显支 [+0x10]=1＋返0。
- V4 安装体注册七参形 `(cb=0x6f5f3680, 0xb, &ctx, arg1, *arg2, *arg3, 0x1f)`→FUN_6f661060（0x6f5e61b0 形，ret 0x10、零 E8；两处理器表 0x6fa0ab38/0x6fa0b338 槽9）。
- V5 防抖 ≥3→FUN_6f662bc0→0xd0006 广播（FUN_6f5e3e10：+0x20&0x1000、+0x30 unit、FUN_6f5e60b0≠0→[+0x158]=0 否则 inc、≥3→FUN_6f0434f0(&[+0x184])＋FUN_6f662bc0(unit,1)；链 vt+0xec→FUN_6f673200(0xd0006)→FUN_6f662bf0）。
- V6 池增容链（FUN_6f3b1630）：FUN_6f120628(0x138,0x6f993050,0x3f,0)→ctor→FUN_6f324ad0 皮肤基名('SimpleHpBarConsoleSmall')→FUN_6f0bc130 按名克隆（0xe8B、tag=CSimpleStatusBar.cpp@0x6f95cb30；[+0x134]≠0 短路返1；查名败→释放返0）；帧名指针表 0x6f98e328 六项。
- V7 活动总表查重/尾插键形：[0x6fbe6dd8 计数/0x6fbe6ddc 数组] 键 [esi+0x124]==unit 线性查重、未命中扫尽→FUN_6f39e640([0x6fbe6dd4]) 尾插。

## 未决项（登记不写猜测）

- U-HP1 race 门 ja（失败支）目标未钉——产品按「失败→返1」门语义承载（增补五只钉公式与门序）。
- U-HP2 0x40000000 test 分支方向未钉——同上按门语义承载。
- U-HP3 0.3 站 comiss 操作数序与 ja 目标未钉——产品按增补五字面读法（生命比>0.3→显支）承载，勘误候选。
- U-HP4 FUN_6f0528b0 安全除原语数值行为未转录——safe_ratio 显式输入承载。
- U-HP5 生命比≥0.6 时防抖计是否复位未钉——不复位承载（无复位站在档）。
- 沿留（增补五 §E①–⑨）原样：每帧写站四宿主、第二全局表、GEOA 替换站、帧名盘上声明、阈值运行期写方、XpBar 消费站、0x6f98da8c 语义、走查尾体、处理器表逐槽语义。

## 实现范围

`render/healthbar.rs`：地址锚常量段＋`SimpleStatusBar`（V1/V2）＋`clone_by_name`/`FrameRegistry`（V6 克隆）＋`StatusBarPool::grow_to`（V6 池）＋`ActiveUnitTable`（V7）＋`predicate_6f5f3680`（V3，站点序 journal）＋`installer_register`/`OverlayRecord::initial`（V4）＋`hit_flash_debounce_step`/`broadcast_hidden`（V5）。新套件 V1–V7 逐契约行为向量＋摘要 sha256 钉＋Game.dll 字节门（表值/原始字节站/E8 谱/imm 普查——无反汇编器，op-string 钉由摘要 sha256 钉锁探针自检承载）。

## 验证结果

工具链＝D:\c-migrated 真身前置（rustc stable）；主目录共享 target 定向实跑。**全量未跑（多窗口令 2026-12-05）**。

- **新套件 `worldrender_hpbar_w_e0264`＝10 passed / 0 failed**（`cargo test --workspace --test worldrender_hpbar_w_e0264` EXIT=0）：
  - T0 摘要身份钉（LF sha256 723d7518…d3f＋69/69 计数＋A1 dll 基线行）；
  - V1 ctor 域表与类锚（vt 29 dword＝探针 exp_vt 机械解析逐 dword＋vt+27/28 与产品方法锚交叉＋D2 COL/TD＋C4 PDB 串＋C3 浮点池三位型）；V1 双钳/GetRatio 行为向量（低于/介于/高于/等值边界＋divss 0/0 QNaN）；
  - V2 attach 五站序（无旧帧四步／有旧帧解绑在绑前＋链接表旗面）；
  - V6 克隆三支（短路空 journal／命中五站〔Alloc(0xe8B)→Construct→LookupFound→InitFromDef→Attach〕／败支〔LookupMiss→Release〕返 0）＋池四步（E1 push 序 14 字节门 0x6f3b16c2＋C2 名表六 dword＋C1 五串＋E5 五宿主 E8 谱＋E6 FUN_6f3a7d10 零引用）＋皮肤覆写名；
  - V7 查重/尾插键形（E2 唯一 E8=0x6f67c6d7＋E3 'lga+'·GEAR 两串·系数 imm 带＋E4 三全局 .text 普查表 11/8/7 站＝探针机械解析）；
  - V3 门序八站全序＋六出口（门1 旗置/保持／门2／防抖三帧〔==3 短路不置显旗；帧4 计 4 等值判续行〕／race 六例边界〔'Z' 恰在域含 0x19／'['/'a'/'1'/0x40 出域〕／0x40000000／0.3 字面读法显支／安全比 jb 返1／显支 [+0x10]=1 返0〕；F5 两阈值池位型 0x3f19999a/0x3e99999a 门＋谓词带 imm）；
  - V4 七参形与两处理器表（push 序七参＝产品 journal；B1/B2 20 dword＝探针 exp_row1/2 解析＋B3 槽9＝安装体两行同值＋B4 差异槽集{0,10,11,12,13,14,16}＋B5 行基址全镜像零 dword 引用＋B6/B7/B8 构造站原始字节＋B9 push 0xc8+E8 rel32→FUN_6f04d0a0＋G6 注册站 E8 rel32→FUN_6f661060＋G7 安装体零 E8 caller＋J3 跳表 32 项域检与两端点＋J4 'u3w+' 六字节）＋工厂记录初形 J2 域；
  - V5 防抖广播（门关零操作／变体≠0 清 0／inc 1,2／≥3 触发＝journal{unit,flag=1,0xd0006,(FUN_6f673200,FUN_6f662bf0)}；I2 守卫 7 字节 0x6f4c5ca6＋唯一 E8=0x6f4c5cb8＋I3 键 imm 与两链 rel32 span 门）。
- **同域回归 6 套件 83/0**：battle_upres_e0264 24＋selection_circle_e0264 12＋team_shadow_e0264 8＋render_splat_w_e0300 21＋render_frame3d 13＋evidence_index_format 5（全部 0 failed）。
- **check**：`cargo check -p war3 --lib` EXIT=0；`cargo check -p war3 --all-targets` EXIT 101＝他窗在途件（`render/particle2.rs` M）破 `tests/menu_particles_e0326`（E0599 depth_write/fog_allowed——HEAD 态测试件引用在途改动的旧名）非本窗面，零代修等收口。
- **rustfmt**：`healthbar.rs`／套件件 `--edition 2021 --check` 绿（两件 LF 形）；`render/mod.rs` 增量四行手工对齐既有块风格（单文件 check 会递归拉子模块含他窗在途面，故只核本窗增量）。
- **变异自证**：谓词 0.3 站极性翻转（`>`→`<`）→v3 红（9 passed/1 failed EXIT=101）→字节复原绿 10/10。
- **evidence_index_format 隔离树**＝git archive HEAD=`bed7d82a`＋本窗四共享档 blob 叠加、独立 CARGO_TARGET_DIR（.local/hpbar-w/iso-target）＝5 passed/0 failed EXIT=0（ledger blob 回填读数后复跑仍 5/5）。
- 共享档 blob 预验：EVIDENCE CR 守恒 394＋E-0264 行双锚 count==1；TRACKS CR 守恒 261＋渲染行锚 count==1；台账/e0264 纯 LF blob（CR=0）。
