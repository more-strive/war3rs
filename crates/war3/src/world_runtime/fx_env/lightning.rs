//! E2 闪电管理器与 `Splats\LightningData.slk`（E-0313 Q2；`e0313-fx-env-emu.txt` B1–B5）
//! ＋E9 段几何生成核（E-0313 增补 D 节；`e0313b-fxenv-ev2-emu.txt` T3 4/4）
//! ＋E9b 每帧体与壳（E-0313 增补 FXENV-EV3 A 节；`e0313c-fxenv-ev3-emu.txt` F 5/U 16/M 2）
//! ＋E12 专用 RNG 开局（FXENV-EV3 B 节；emu S 4/4）。
//! ＋E13b 条带提交回调槽位与装配体（FHRES-EV §B；`e0313m-fhres-ev-static.txt` §2.5/§2.5b；
//!   条带提交体骨架消费面＝`render::lightning_strip`〔世界渲染线 SPLAT-STRIP-W〕）
//! ＋E13e/E13g 条带面勘正注记（SPLAT-STRIP-EV2 §A–§H：z 写回站两条/记录基五站完备/
//!   +0x18 setter 域偏移补钉/+0x38 双 setter 域谱；`e0313o-splatstrip-ev2-static.txt`）
//! ＋E13k/E13l 注记升级（SPLAT-STRIP-EV3 §B/§F：[rec+0x38]＝LightningColor ARGB 域名
//!   定谳〔A=最高字节 +0x3b；生命周期 10 站收口〕＋全局噪声向量容器勘正＝惰初始化
//!   一次性析构登记〔EV2「每帧体清」读法勘正〕＋混合环 buf＝[0x6fbf16b0] 容器数据
//!   指针精确化；`e0313p-splatstrip-ev3-static.txt`）。
//! ＋E13m/E13q 注记升级（SPLAT-STRIP-EV4 §A/§E：[rec+0x1c] Width＝SLK 域定谳
//!   〔LightningData.slk Width 列→CLightningInfo row+0x24→AddLightningEx 层
//!   FUN_6f764610 压栈→创建壳 FUN_6f76d450 栈参平移→创建体写站 0x6f87a3ad；
//!   **创建期定死**＝MoveLightning 族零写站＋JASS native 表零入口＋FUN_6f87b390
//!   setter＝E8/E9/dword 三通道零引用死站〕＋噪声填充体 FUN_6f87a410 逐指令定谳
//!   〔折线点列重填＋RNG 实例 0x6fbf16a0 闪电域 BSS 状态体新锚＋(double)(unsigned)
//!   修正表 {0.0,2^32}〕；`e0313q-splatstrip-ev4-static.txt`）。
//! ＋E13t/E13v 注记升级（SPLAT-STRIP-EV5 §3/§5/§6：FUN_6f87b390 死站**成因定谳＝
//!   未接线 API 残留**〔四通道零引用复证＝E8/E9＋0F8x 长条件跳转补通道＋全六段
//!   dword 绝对；家族 wiring 图 [`WIDTH_SETTER_FAMILY_WIRING`] 13 行＝活体三件
//!   b1e0/b200/b310＋死体十件全零接线＝系统性残留面〕＋回调 esi 目标实现体＝
//!   [`STRIP_CALLBACK_TARGET_STATIONS`] 16 站唯一目标集 {0x6f6b7310×6/NULL×8/
//!   0x6f6246f0×1/0x6f624870×1}＝**对象挂接端点供给回调族**（签名 (ecx=ctx,
//!   edx=&start 12B 出参,栈=&end 12B 出参)；NULL＝无变换直通；产品 transform＝
//!   显式 resolver 注入口径非引擎复刻不变）＋[`RESOLVER_HOST_TABLE`] 16 宿主域表
//!   （域锚 [`ADDR_WIDGET_DAMAGE_DATA_NAME`]＝widget 伤害数据域）；零 REA job＝
//!   全部定谳面字节级可证；`e0313r-splatstrip-ev5-static.txt` 121/121）。
//! ＋E13x–E13ac 消费注记（SPLAT-STRIP-EV6 §A–§F，第 68 轮 W6 纯消费窗）：E13x [dev+0x5c]
//!   读方链定谳〔写站双件＋滚动体快照窗＋索引 getter＋E8 三 caller 索引谱 {1,7,7}＝FPS
//!   显示链＋索引 2 零业务读方负结论；载体＝`render::lightning_strip`〕；E13y 回调属主类
//!   RTTI＝取点接口类 **CUnit**／中间解析类 **CAgentBaseAbs**／安装父类八族（回执族业务名
//!   ＝单位挂接端点供给）；E13z resolver 16 宿主域归类＝八族×(安装槽 vt+0x9c＋NULL 槽
//!   vt+0xa0) 全表定名；E13ac 宽度域读站五站逐站定性（缺省门/首行基/第二行/+支/−支）；
//!   `e0313s-splatstrip-ev6-static.txt` 229/229，sha256 `4cf92ee7…34f7`）。
//!
//! 关键证据锚：
//! - `Splats\LightningData.slk`（`War3x.mpq`，14 列×15 行；读器 `FUN_6f766cb0` 查 13 列，未读 `version`）；
//! - 纹理路径=`Dir + "\\" + file`（**`Dir == ""` 仍拼 `"\\"`**）；`file` 缺失不装纹理但 `valid = true`；
//! - `AddLightning` 先取终点 `(x2,y2)` 后取起点 `(x1,y1)` 地面高；`checkVisibility=true` 先测起点后测终点；
//! - 句柄=`索引 + 1`（`0`=空）；颜色打包无钳制 `cvttss2si(c*255) & 0xff`；getter 走软浮点 `fdiv(byte, 255)`；
//! - `DestroyLightning` 双销别名怪癖精确复刻（不判已销，重复压空闲表）；
//! - **E9 生成核 `FUN_6f87a410`**：段点数 `n = trunc(len/ASL + 2.0f) + 1`（divss＋addss＋trunc）；
//!   `len = sqrt(d·d)` 走 cvtss2sd→`_libm_sse2_sqrt_precise`→cvtsd2ss（f64 精度路径）；
//!   `inv = 1.0f/(n−1)`＝1/段数；乘序＝先 `d×(float)i`、再 `×inv` 两步 f32；噪声
//!   `f=(rand & 0x7fffff) | 0x3f800000 ∈[1,2)`、`rand<0 ⇒ 2−f 否则 f−2 ∈(−1,1]`；
//!   `pts[i] = A + d×i×inv + noise×(NoiseScale×len)`；`pts[0]=A`、`pts[n−1]=B`；
//!   点积求和序 mulss×3＋addss×2＝(dx²+dy²)+dz²、结合序「先 A 加基向量、再原地逐分量加噪声」、
//!   噪声幅度系数＝NS×len（EV3 A 节非对角向量 A=(10,20,30),B=(110,120,30) 逐位钉定）；
//! - **E9c 病态输入（引擎侧定谳，FHRES-EV §A；`e0313m-fhres-ev-static.txt` §1／`…-emu.txt` V0–V5）**：
//!   生成核对 ASL `[rec+0x18]` **无零守卫**（0x6f87a480 `divss` 前该偏移 cmp/test 站普查＝0）＋
//!   截断助手 `FUN_6f7712e0` inf/NaN 支返 `EAX=0`（0x6f771475 `xor eax,eax`）⇒ `n=eax+1` 三类：
//!   **A 类 n==1**（ASL=0／len 非有限／−1<len÷ASL<1，emu V1–V3）＝B 覆写 `pts[0]` 后中段环出口
//!   `cmp i,(n−1)=0` 永不成立＝**无界环**（281 步 RNG 截停仍在环、每轮 3 RNG＋12B 点写越界推进）
//!   ＝越界写推进域；**B 类 n≤0**（trunc≤−1，emu V4/V5）＝零释放 `[NULL]` 首存＋`pts[n−1]` 野写
//!   （V4）／`12×count` 回绕巨请求双拒后填充环零写（V5）＝**崩溃域**；**C 类 n≥2**＝正常（emu V0）；
//!   产品 `n<2 返 None`＝**显式口径非引擎复刻**（引擎三类病态无守卫直入崩溃域，无 None 等价物）；
//! - **专用 RNG 槽 `0x6fbf16a0`**（≠ JASS 全局流 `[0x6fbc5fb0]`）：核与 E-0253 增补二·4 同式
//!   （复用 [`TableRng`]）；**开局状态定谳 `{0,0}`**（FXENV-EV3 B 节：播种站 `FUN_6f019200`
//!   `push 0; mov ecx,0x6fbf16a0; call FUN_6f1ae7e0`，经 CRT 初始化表 `0x6f9509c8` 注册静态执行，
//!   `init(0)={0,0}`＝BSS 零态；EV2 T4 记录的 `{0xee721ed6, 0x34708874}`＝T3 单台跑完 18 步残留，
//!   emu S 节复现勘误定谳）——产品默认 `from_state(0, 0)`，`seed_segment_rng`/`set_segment_rng_state`
//!   保留显式覆盖口；**六槽归属定谳（E12b；FHRES-EV §C／static §3/§3.1：逐槽 .text imm32 全扫＋
//!   非 .text 全 0＋宿主 padding/序言定界＋一跳上游）**＝本槽闪电专用（恰 4 站复核）／`0x6fbe4044`
//!   'SpRi'＝媒体·动画选序（`FUN_6f1a2f40`←0x6f18 声音媒体带；E-0306/E-0332）／`0x6fbe610c`
//!   ＝音频域（pitch/选型/CUnit 域表驱动站＋GetTickCount 再播种 0x6f339e8e；E-0324/E-0280/E-0221）／
//!   `0x6fbe3f74`＝随机数支撑库内部流／`0x6fbe3f94`＝实例渲染·特效带变差流／`0x6fbe6dc4`＝帧带流
//!   ——六槽各态独立、互不共用；
//! - **E9b 每帧体 `FUN_6f87b3b0(rec, dt)`**（FXENV-EV3 A 节全式）：
//!   ① fmod 相位：`TexCoordScale==0 → [+0x7c]=0`（ucomiss 相等支）；否则 f32 和
//!   `dt+phase`（addss 先行）→ cvtps2pd → CRT fmod（f64，保号可负无钳制，NaN 除数走 fmod 支）
//!   → fstp dword（double→f32 舍入）；
//!   ② 脏位门 `cmp [+0x48],0; je`（置脏站＝Create ctor 0x6f879f6f＋装填体三站＋Move 两站
//!   0x6f87a813/a836＋记录 setter 三站；**SetColor 不置脏**＝FUN_6f87b1e0 仅写 [+0x38]）：
//!   重生成＝生成核写入点向量 `[+0x4c]`（resize 精确配额 count=cap=n）→ **UV/索引装配**
//!   （缓存键 `cmp 2n,[esi+0x68]`＝UV 向量 cap，相等跳过装配直达清脏——**重生成照跑**；
//!   `inv=1/(2n−2)`；主环 `u=(float)edx×inv`、`pair[2k]=(u,0.0)`、`pair[2k+1]=(u,1.0)`；
//!   索引字身份序 0..2n−1；尾段常量覆写 4 对 `(0,0.5)×2`、`(1.0,0.5)×2`——EV2 D 节
//!   「v=1.0f/0.5f 交替」勘误为内点 v=0.0/1.0、首末列 4 对 v=0.5；+0x58 12B 向量 resize
//!   零填充本帧体不写值）→ 清脏 `[+0x48]=0`（两路汇合）；
//!   ③ 每帧无条件：全局缓冲 `0x6fbf16a8` 惰初始化（`[0x6fbf16b4]` bit0 门＋FUN_6f77121f
//!   静态析构登记＝引擎内存管理机制，产品无观察差；**E13l 勘正消费＝清零站 0x6f87b589
//!   在一次性惰初始化支内〔门置位后永不再执行〕＝CRT atexit 进程级析构登记
//!   FUN_6f94dd30〔Storm 型化释放〕＋容器三 dword 首用清零，EV2「每帧体清」读法
//!   勘正**）→ 生成核二次写入缓冲（同 RNG 流）
//!   → 混合环 i=1..n−1（**点 0 锚定**）：`rec[i]=rec[i]×0.75f+buf[i]×0.25f`
//!   （各自 mulss 先行、addss 合成，两步 f32；**buf＝[0x6fbf16b0] 容器数据指针**
//!   ——e0313 行 198 精确化，混合环体 [0x6f87b5d0, 0x6f87b640) 12B/段步进）
//!   ——脏帧即使 UV 缓存命中也先重生成 rec 点再混合
//!   （帧序＝gen1→[缓存键]→gen2→blend）；
//! - **壳 `FUN_6f87b640(mgr, dt)`**：`[mgr+4]` 计数、**逆序 dec 遍历** count−1→0；
//!   `[mgr+0x28]` 旗表 0 跳过（销毁记录整帧不参与，含相位推进）；dt 值传参逐记录同值
//!   （emu M.order 处理序 [slot2, slot0]）；调用边＝环境总推进 `FUN_6f770670` 尾段 0x6f770705；
//! - `Duration`(+0x44) 无逐帧消费定谳维持（EV3 A 节复核：读站恰 2 getter 0x6f87a786/0x6f87a79c，
//!   写站创建体 0x6f87a3e9 与 CSplatEmitter 重置 0x6f87b965；每帧体全式零 +0x44 访问）。

use std::collections::BTreeMap;

use crate::script_runtime::jass_rng::TableRng;
use crate::slk::{parse_slk, SlkError};
use crate::world_runtime::softfloat::{int_to_f32, soft_div};

use super::{
    cvttss2si_i32, pack_argb_unclamped_f32, slk_cell_f32, slk_cell_i32, slk_cell_str,
    slk_header_map,
};

// ── E13k/E13l 引擎锚（SPLAT-STRIP-EV3 §B/§F 摘要钉值机械引用；注记面，产品零建模） ──

/// 条带尾段通道 1 消费站 `0x6f87b057`（`movzx eax,byte [esi+0x3b]`＝A 字节→通道 1，
/// 随后 `C1 E0 18` shl 0x18＝A<<24 位型对合；EV3 §6.1/§F）。
pub const ST_STRIP_COLOR_ALPHA_BYTE: u32 = 0x6f87_b057;
/// 条带尾段通道 2 消费站 `0x6f87b06d`（`mov eax,[esi+0x38]`＝全色 ARGB→通道 2）。
pub const ST_STRIP_COLOR_FULL: u32 = 0x6f87_b06d;
/// 记录级 color getter `FUN_6f87a730`（`*out=[rec+0x38]`）。
pub const FN_COLOR_GETTER_REC: u32 = 0x6f87_a730;
/// 索引级 color getter `FUN_6f87a740`（`[mgr+8][idx]`→[rec+0x38]；GetLightningColor*
/// 共享读核）。
pub const FN_COLOR_GETTER_INDEXED: u32 = 0x6f87_a740;
/// 记录级双 setter `FUN_6f87b1d0`／索引级 `FUN_6f87b1e0`（均**无置脏站**＝置色不
/// 置脏；EV3 §F 域名定谳＝[rec+0x38] LightningColor，记录私有域〔域外零命中〕，
/// ctor 清 0 `0x6f879f04`／SLK 装填 `0x6f87a3c0`／b830 域清 0／c7ef movq 邻读＝
/// 生命周期 10 站收口）。
pub const FN_COLOR_SETTER_REC: u32 = 0x6f87_b1d0;
pub const FN_COLOR_SETTER_INDEXED: u32 = 0x6f87_b1e0;
/// 全局噪声向量容器基 `[0x6fbf16a8]`（12B＝{count@+0x0, cap@+0x4,
/// 数据指针@+0x8}；EV3 §B 容器定谳）。
pub const ADDR_NOISE_CONTAINER: u32 = 0x6fbf_16a8;
/// 容器数据指针槽 `[0x6fbf16b0]`（混合环 buf 读站 `0x6f87b5d0`；atexit 释放器体
/// 读站 `0x6f94dd31`＝三站普查）。
pub const ADDR_NOISE_CONTAINER_BUF: u32 = 0x6fbf_16b0;
/// 惰初始化一次性门 `[0x6fbf16b4]`（bit0；b55f 读/b57a 回写两站普查）。
pub const ADDR_NOISE_LAZY_GATE: u32 = 0x6fbf_16b4;
/// 惰初始化块清容器站 `0x6f87b589`（`mov [0x6fbf16b0],0`——**在一次性支内**＝
/// EV2「每帧体清」读法勘正；惰初始化块 [0x6f87b558, 0x6f87b59b)）。
pub const ST_NOISE_CONTAINER_ZERO: u32 = 0x6f87_b589;
/// atexit 析构登记释放器 `FUN_6f94dd30`（25B：读 [0x6fbf16b0]→非空→Storm 型化释放
/// `FUN_6f1205ce(ptr, TD, −2, 0)`＝E-0328 族对合）。
pub const FN_NOISE_ATEXIT_RELEASER: u32 = 0x6f94_dd30;
/// Storm 型描述符名串地址 `0x6fb7df54`＝`'.?AVC3Vector@NTempest@@'`（释放器实参钉）。
pub const ADDR_TD_C3VECTOR_NAME: u32 = 0x6fb7_df54;
/// 混合环常量：rec 权重 0.75f 源 `[0x6f9654a0]`／buf 权重 0.25f 源 `[0x6f9517a0]`
/// （装载站 b5c1/b5b4；EV3 §B/e0313c §4 对合）。
pub const ADDR_MIX_CONST_REC_075: u32 = 0x6f96_54a0;
pub const ADDR_MIX_CONST_BUF_025: u32 = 0x6f95_17a0;
/// 混合环体界（[0x6f87b5d0, 0x6f87b640)；12B/段步进站 `0x6f87b632 add edx,0xc`；
/// 写回 [rec+0x54] 生成点向量）。
pub const MIX_RING_BEGIN: u32 = 0x6f87_b5d0;
pub const MIX_RING_END: u32 = 0x6f87_b640;

// ── E13m 宽度域 SLK 装填链＋死站登记（SPLAT-STRIP-EV4 §A；注记面，产品零建模） ──

/// 创建体 Width 写站 `0x6f87a3ad`（`movss [eax+0x1c],xmm0`，源＝栈参 [ebp+0x14]；
/// 闪电带 [0x6f879ed0,0x6f87b640) 线性普查 movss 写 [reg+0x1c] 恰 2＝{a3ad,b398}
/// 〔解码 1982 指令无早停〕，无伴随置脏站＝此前已置脏〔A/B/AvgSegLen 写后三脏站
/// a365/a389/a3a0〕）。
pub const ST_WIDTH_WRITE_CREATE: u32 = 0x6f87_a3ad;
/// 创建装填体 Width 装载站 `0x6f87a39b`（`movss xmm0,[ebp+0x14]`；装填段站序
/// AvgSegLen+0x18(a396)→Width+0x1c(a3ad)→color+0x38(a3c0)→NoiseScale+0x3c(a3c9)
/// →TexCoordScale+0x40(a3d9)→Duration+0x44(a3e9)）。
pub const ST_WIDTH_LOAD_CREATE: u32 = 0x6f87_a39b;
/// AddLightningEx 层 `FUN_6f764610`（[0x6f764610,0x6f7646cd)：row 按名查找
/// FUN_6f76a310(ecx=[`ADDR_CLIGHTNING_ROW_TABLE`])／兜底 FUN_6f762860／row+0x54
/// 有效门（无效返 −1）；压栈序 Duration(465f)→TexCoordScale(676)→NoiseScale(681)
/// →Width(693)→AvgSegLen(69e)＋color [row+0x28]@668）。
pub const FN_ADD_LIGHTNING_EX_LAYER: u32 = 0x6f76_4610;
/// 层内 Width 压栈站 `0x6f764693`（`movss ← [row+0x24]`＝SLK 列源；压壳站 0x6f764698；
/// caller 全谱恰 1＝0x6f7646a8 call 创建壳）。
pub const ST_ROW_WIDTH_LOAD: u32 = 0x6f76_4693;
/// CLightningInfo 行注册表 `0x6fbee030`（层内查找 ecx 基；行 13 列装载方
/// FUN_6f766cb0＝Width 第 6 列，e0313 行 72 在档）。
pub const ADDR_CLIGHTNING_ROW_TABLE: u32 = 0x6fbee_030;
/// 创建壳 `FUN_6f76d450`（[0x6f76d450,0x6f76d4cd) 栈参 1:1 平移 ret 0x1c；Width 读站
/// [`ST_SHELL_WIDTH_LOAD`] `[ebp+0xc]`／存站 `0x6f76d47c` `[esp+4]`＝创建体
/// [ebp+0x14]）。
pub const FN_WIDTH_SHELL: u32 = 0x6f76_d450;
/// 壳内 Width 读站 `0x6f76d477`（`movss xmm0,[ebp+0xc]`）。
pub const ST_SHELL_WIDTH_LOAD: u32 = 0x6f76_d477;
/// 记录级 Width setter `FUN_6f87b390`（29B [0x6f87b390,0x6f87b3ad)：`movss
/// [ecx+0x1c],xmm0` ret 4 无置脏；**四通道零引用死站**＝E8/E9 rel32＋0F8x 长条件
/// 跳转补通道＋全六段 dword 绝对引用全零（EV5 §3.1 复证，EV4 三通道负结论维持）；
/// **成因定谳＝未接线 API 残留**（EV5 §3.4：(a) 非内联＝内联需 caller，四通道零
/// 引用且运行期宽度唯一写站＝创建体 [`ST_WIDTH_WRITE_CREATE`]；(b) 非替换＝读站
/// 全为直接域消费无独立读函数（[`WIDTH_READ_STATIONS`]）；(c) 编译器完整产出记录级
/// setter（movss+ret 4 无置脏——对合 AvgSegLen setter FUN_6f87b1b0 自带置脏站
/// 0x6f87b1bd）但布线层（柄壳族 0x6f76f5xx/虚表/native 表）零入口＝选择性接线
/// 残留面；(d) 版本对比单基线不可测＝登记不越证）；家族 wiring 图见
/// [`WIDTH_SETTER_FAMILY_WIRING`]；产品无对应方法＝宽度创建期定死）。
pub const FN_WIDTH_SETTER_DEAD: u32 = 0x6f87_b390;

// ── E13t 死站家族 wiring 图＋宽度域读写面（SPLAT-STRIP-EV5 §3；登记面，产品零建模） ──

/// 死站体内 Width 写指令站 `0x6f87b398`（`f30f1141 1c` movss [ecx+0x1c],xmm0＝
/// [rec+0x1c] 写站恰 2 之第二站；第一站＝创建体 [`ST_WIDTH_WRITE_CREATE`]＝运行期
/// 唯一活写站）。
pub const ST_WIDTH_WRITE_DEAD_BODY: u32 = 0x6f87_b398;
/// 记录域 Width 读站恰 5（EV5 §3.3 全带普查）：0x6f87a312∈创建体回读／ad58/ade0/
/// ae61/aebe∈条带体半宽基消费（EV3 §D 对合）＝无独立 Width getter 体＋JASS native
/// 表零 Width 入口（e0313 行 25）＋SLK Width 列存在（行 72）。
/// **E13ac/EV6 §F 逐站定性**见 [`WIDTH_READ_STATION_ROLES`]（本数组＝其 `station` 列
/// 单源派生，不复制第二份地址）。
pub const WIDTH_READ_STATIONS: [u32; 5] = [
    WIDTH_READ_STATION_ROLES[0].station,
    WIDTH_READ_STATION_ROLES[1].station,
    WIDTH_READ_STATION_ROLES[2].station,
    WIDTH_READ_STATION_ROLES[3].station,
    WIDTH_READ_STATION_ROLES[4].station,
];

/// 宽度域读站行（EV6 §F 五站逐站定性；`bytes`＝e0313s 摘要 §6 pin 原值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidthReadStationRole {
    /// 读站。
    pub station: u32,
    /// 字节钉（摘要 §6 `[pin]` 原值）。
    pub bytes: &'static str,
    /// 站定性（EV6 §F 逐站语义）。
    pub role: &'static str,
}

/// 宽度域读站五站定性＝**quad 两行 × ±支四枚半宽消费全谱**＋创建期缺省门：
/// a312＝缺省宽度门读／ad58＝首行半宽基／ade0＝第二行负向半宽／ae61＝+支顶点／
/// aebe＝−支顶点（读侧；写出侧站表＝`render::lightning_strip::TAIL_STATION_ROLES`）。
pub const WIDTH_READ_STATION_ROLES: [WidthReadStationRole; 5] = [
    WidthReadStationRole {
        station: 0x6f87_a312,
        bytes: "8b461c",
        role: "创建体 FUN_6f87a1f0＝**缺省宽度门读**：mov eax,[esi+0x1c]→test（0x6f87a318）→jne（0x6f87a31a）→0 走缺省支 0x6f87a31c（push edi; lea ecx,[esi+0x10]…＝按记录几何自算缺省宽）≠0 用预置宽（SLK 写站 a3ad 在后）＝SLK 宽度缺省语义字节级定谳",
    },
    WidthReadStationRole {
        station: 0x6f87_ad58,
        bytes: "f30f10471c",
        role: "条带体 sqrt 归一化段（EV3 §D 窗 [acb1,ada8) 内）＝**首行半宽基**：退化支/正常支汇合点 movss xmm0,[edi+0x1c]→xmm1/2/3（法线分量）×w→首行三轴加项（ada8..addb 消费）",
    },
    WidthReadStationRole {
        station: 0x6f87_ade0,
        bytes: "f30f10471c",
        role: "**第二顶点行负向半宽**：法线×w→[esp+0xc]/[esp+0x1c]/xmm4 三处减项→×0.5f→写 [eax+ecx+0xc/0x10/0x14]",
    },
    WidthReadStationRole {
        station: 0x6f87_ae61,
        bytes: "f30f10471c",
        role: "**+支顶点**：折叠点+法线×w→×0.5f→12B 顶点写 [vc+edx−0xc..0)（movq 站 aeaa／z 站 aeba）",
    },
    WidthReadStationRole {
        station: 0x6f87_aebe,
        bytes: "f30f10471c",
        role: "**−支顶点**：折叠点−法线×w→×0.5f→12B 顶点写 [vc+edx..+0xc)（movq 站 af04／z 站 af13）",
    },
];
/// 缺省宽度门三站字节钉（[`WIDTH_READ_STATION_ROLES`] 行 1）：test 0x6f87a318／
/// jne 0x6f87a31a／缺省自算支 0x6f87a31c。
pub const ST_WIDTH_DEFAULT_GATE_TEST: u32 = 0x6f87_a318;
pub const ST_WIDTH_DEFAULT_GATE_JNE: u32 = 0x6f87_a31a;
pub const ST_WIDTH_DEFAULT_BRANCH: u32 = 0x6f87_a31c;

/// setter/getter 家族 wiring 行（EV5 §3.2：[0x6f87b130,0x6f87b3ad) 邻域逐函数
/// E8/dword 双通道普查）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidthSetterFamilyRow {
    /// 家族函数入口。
    pub addr: u32,
    /// true＝活体（E8 恰 1）；false＝死体（E8 零＋dword 零）。
    pub alive: bool,
    /// 活体唯一 E8 caller 站（死体＝0）。
    pub caller: u32,
    /// 业务注记。
    pub note: &'static str,
}

/// 家族 wiring 图 13 行（EV5 §3.2）：活体三件＝b1e0（索引式 Color setter 核←sister
/// 壳 FUN_6f76f580）／b200（索引式回调装配体←resolver 壳 FUN_6f76f5a0）／b310
/// （157B←创建体站 0x6f87a3f4）；死体十件（b130/b180/b1b0〔AvgSegLen setter〕/
/// b1d0〔记录级 Color setter〕/b230/b250/b290/b2b0/b2d0/b390）全部 E8 零＋dword
/// 零＝整块未接线＝**系统性残留面**（布线层只接索引式两件＋创建体一件；b390 非孤立
/// 死站＝同块残留）。
pub const WIDTH_SETTER_FAMILY_WIRING: [WidthSetterFamilyRow; 13] = [
    WidthSetterFamilyRow {
        addr: 0x6f87_b130,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b180,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b1b0,
        alive: false,
        caller: 0,
        note: "死体＝AvgSegLen setter（自带置脏站 0x6f87b1bd；E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b1d0,
        alive: false,
        caller: 0,
        note: "死体＝记录级 Color setter（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b1e0,
        alive: true,
        caller: 0x6f76_f593,
        note: "活体＝索引式 Color setter 核←sister 壳 FUN_6f76f580（SetLightningColor 族）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b200,
        alive: true,
        caller: 0x6f76_f5af,
        note: "活体＝索引式回调装配体←resolver 壳 FUN_6f76f5a0",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b230,
        alive: false,
        caller: 0,
        note: "死体＝记录级装配体（E8=0 dword=0；E13b 已录 0 E8 直呼＝表/虚候选）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b250,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b290,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b2b0,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b2d0,
        alive: false,
        caller: 0,
        note: "死体（E8=0 dword=0）",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b310,
        alive: true,
        caller: 0x6f87_a3f4,
        note: "活体＝157B←创建体站 0x6f87a3f4",
    },
    WidthSetterFamilyRow {
        addr: 0x6f87_b390,
        alive: false,
        caller: 0,
        note: "死体＝Width setter 本体（[FN_WIDTH_SETTER_DEAD]；四通道零）",
    },
];

// ── E13v 回调 esi 目标实现体＋resolver 16 宿主域（SPLAT-STRIP-EV5 §5/§6；登记面，
//    产品 transform＝显式 resolver 注入口径非引擎复刻不变） ──

/// 回调体 1（主目标）`0x6f6b7310`（对象挂接端点供给回调族；取点虚调用 vt+0x7c@
/// 0x6f6b7376 `ff527c`；取点读源 [`FN_CB_ENDPOINT_HELPER_A`]@0x6f6b738e）。
pub const FN_STRIP_CALLBACK_MAIN: u32 = 0x6f6b_7310;
/// 回调体 2 `0x6f6246f0`（同构；取点虚调用 vt+0xb8@0x6f62475d `ff90b8000000`；
/// 取点读源 A@0x6f62473f／B [`FN_CB_ENDPOINT_HELPER_B`]@0x6f624765）。
pub const FN_STRIP_CALLBACK_B: u32 = 0x6f624_6f0;
/// 回调体 3 `0x6f624870`（同构；取点虚调用 vt+0xb8@0x6f6248ba＋+0xe4 域@
/// 0x6f6248e8 `8b80e4000000`）。
pub const FN_STRIP_CALLBACK_C: u32 = 0x6f624_870;
/// 句柄→记录解析体 `FUN_6f044150`（三体同构：ctx 句柄对 [ctx+0x24]∧[0x28]／
/// [0x30]∧[0x34]（−1=缺省）→解析→对象虚调用取点）。
pub const FN_CB_HANDLE_RESOLVE: u32 = 0x6f04_4150;
/// 取点读源助手 A `FUN_6f66edb0`（体1@0x6f6b738e／体2@0x6f62473f 路径）。
pub const FN_CB_ENDPOINT_HELPER_A: u32 = 0x6f66_edb0;
/// 取点读源助手 B `FUN_6f03b720`（体2@0x6f624765／体3@0x6f6248c2 路径）。
pub const FN_CB_ENDPOINT_HELPER_B: u32 = 0x6f03_b720;
/// 回调目标 NULL 哨兵（resolver 站 `xor edx,edx`＝无变换直通；出参预置记录现值
/// 原样写回）。
pub const STRIP_CALLBACK_TARGET_NULL: u32 = 0;

// ── E13y 回调属主类 RTTI 三件（SPLAT-STRIP-EV6 §B；EV5 §G2 销案＝登记面，产品
//    transform 仍＝显式 resolver 注入口径非引擎复刻不变） ──

/// 回调体全长界行（EV6 §2.1：`ret 4`＋int3 界钉）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripCallbackBodyBound {
    /// 体入口。
    pub begin: u32,
    /// 体界（ret 后 int3 起点）。
    pub end: u32,
    /// 体字节数。
    pub len: u32,
    /// 体语义（EV6 §B 定谳句）。
    pub role: &'static str,
}

/// 三体全长体界（[`FN_STRIP_CALLBACK_MAIN`] 565B／[`FN_STRIP_CALLBACK_B`] 378B／
/// [`FN_STRIP_CALLBACK_C`] 343B）。
pub const STRIP_CALLBACK_BODY_BOUNDS: [StripCallbackBodyBound; 3] = [
    StripCallbackBodyBound {
        begin: 0x6f6b_7310,
        end: 0x6f6b_7545,
        len: 565,
        role: "body1＝主目标（两 handle 对→双端点 CUnit 链→ctx vt+0x7c 多态端点计算派发；bit0 [ctx+0x20] 支走 FUN_6f66edb0 快路）",
    },
    StripCallbackBodyBound {
        begin: 0x6f624_6f0,
        end: 0x6f624_86a,
        len: 378,
        role: "body2＝插值快路优先变体（校验过→快路 12B 拷贝；未过/未挂→CUnit 链）",
    },
    StripCallbackBodyBound {
        begin: 0x6f624_870,
        end: 0x6f624_9c7,
        len: 343,
        role: "body3＝无校验直走变体（test esi/edi→CUnit 链）",
    },
];
/// 句柄→agent→**CUnit 指针取链**站 `0x6f044164`（`8b4054` mov eax,[eax+0x54]∈
/// [`FN_CB_HANDLE_RESOLVE`] 27B 体；前序 `FUN_6f037350`(id=[ctx],type=[ctx+4]) 双表解析
/// ＋`cmp [eax+0x20],0` 释放门）⇒回调取点对象链＝ctx 句柄对→agent→CUnit。
pub const ST_CB_AGENT_TO_UNIT: u32 = 0x6f04_4164;
/// 单位有效性门 `FUN_6f667a80`（87B [0x6f667a80,0x6f667ad7)）：edi==0→0／双表解析／
/// `cmp [eax+0xc],'lga+'` 类标签门／`cmp [ecx+0x20],0` 门／`call [edi vt+0x1c]`（unit
/// slot7）→`FUN_6f667470`（`mov eax,0x2b773375; ret`＝**'u3sw+'** 型签）比对／
/// `test [edi+0x5c],0x100` cmovne 0→**返 edi＝CUnit**（[unit+0x5c]&0x100 旗门＝E-0250
/// 行37 0xd0004 门同域）。
pub const FN_CB_UNIT_VALIDITY_GATE: u32 = 0x6f66_7a80;
/// 类标签 dword：`'lga+'`＝0x2b61676c（[`FN_CB_UNIT_VALIDITY_GATE`] 比对站 0x6f667a98）／
/// `'aga+'`＝0x2b616761（CAgentBaseAbs 第二标签）。
pub const TAG_CLASS_AGENT_BASE: u32 = 0x2b61_676c;
pub const TAG_CLASS_AGENT_BASE_ALT: u32 = 0x2b61_6761;
/// 型签 dword `'u3sw+'`＝0x2b773375（unit slot7 getter 恒返；全 .text 恰三站＝
/// {0x6f667470/0x6f66adb0 双 getter＋0x6f67693d}）。
pub const TAG_UNIT_TYPE_SIGNATURE: u32 = 0x2b77_3375;
/// 型签 getter 双件（`mov eax,0x2b773375; ret`）：0x6f667470（有效性门内比对）／
/// 0x6f66adb0（CUnit vt+0x1c＝slot7 目标体）。
pub const FN_UNIT_TYPE_SIGNATURE_GETTER: u32 = 0x6f66_7470;
pub const ST_UNIT_FLAG_GATE: u32 = 0x6f66_7ac0;

/// 取点接口类 RTTI＝**CUnit**（`.?AVCUnit@@`）：vftable／COL／TD 三锚（E-0240 在档
/// 互证零重证；E-0256 单位体）。
pub const RTTI_CUNIT_VFTABLE: u32 = 0x6fa4_a704;
pub const RTTI_CUNIT_COL: u32 = 0x6fac_2c58;
pub const RTTI_CUNIT_TD: u32 = 0x6fba_dc1c;

/// CUnit vt 槽谱行（EV6 §2.6 活档直读七槽；业务名逐槽 E-0250 行 37/45/312/840 对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitVtSlotRow {
    /// vt 槽偏移。
    pub slot: u32,
    /// 槽目标体。
    pub target: u32,
    /// 槽语义。
    pub role: &'static str,
}

/// CUnit vftable [`RTTI_CUNIT_VFTABLE`] 槽谱（回调族消费四槽：vt+0xb8 位置提供者＝
/// 端点供给核心槽、vt+0xe4 速度、vt+0x118 混合、vt+0x1c 型签）。
pub const CUNIT_VT_SLOT_SPECTRUM: [UnitVtSlotRow; 7] = [
    UnitVtSlotRow {
        slot: 0x1c,
        target: 0x6f66_adb0,
        role: "slot7＝'u3sw+' 型签 getter（[TAG_UNIT_TYPE_SIGNATURE]）",
    },
    UnitVtSlotRow {
        slot: 0x7c,
        target: 0x6f6a_0f60,
        role: "slot31（域体；回调族不消费）",
    },
    UnitVtSlotRow {
        slot: 0xa0,
        target: 0x6f67_a8c0,
        role: "slot40＝取当前 id（E-0250 行37 对合）",
    },
    UnitVtSlotRow {
        slot: 0xa8,
        target: 0x6f47_1940,
        role: "slot42＝终局槽域（E-0250 终局槽同区）",
    },
    UnitVtSlotRow {
        slot: 0xb8,
        target: 0x6f66_8da0,
        role: "slot46＝**位置提供者**（`lea eax,[ecx+0x164]`＝内联成员提供者；E-0250 行840 逐字对合/E-0253 互证）",
    },
    UnitVtSlotRow {
        slot: 0xe4,
        target: 0x6f65_0050,
        role: "slot57＝速度 getter（x87 出参；E-0250 行312 同槽）",
    },
    UnitVtSlotRow {
        slot: 0x118,
        target: 0x6f66_b120,
        role: "slot70＝混合（E-0250 行312 同槽）",
    },
];
/// 位置提供者体 `0x6f668da0`（`lea eax,[ecx+0x164]; ret`＝CUnit 内联成员提供者；
/// [`CUNIT_VT_SLOT_SPECTRUM`] slot 0xb8 行）＋其 out 结构 vt+0x1c 链（插值快路径）。
pub const FN_UNIT_POSITION_PROVIDER: u32 = 0x6f66_8da0;
pub const UNIT_POSITION_MEMBER_OFF: u32 = 0x164;
/// 中间解析类 RTTI＝**CAgentBaseAbs**（`.?AVCAgentBaseAbs@@`）：vftable／COL 两锚＋
/// 池标签串 [`ADDR_CA_AGENT_BASE_RTTI_NAME`]（＝同名 RTTI 串，池 FUN_6f04d150 标签）。
pub const RTTI_CAGENTBASEABS_VFTABLE: u32 = 0x6f95_288c;
pub const RTTI_CAGENTBASEABS_COL: u32 = 0x6fa6_c50c;
pub const ADDR_CA_AGENT_BASE_RTTI_NAME: u32 = 0x6fb7_a624;
/// 构造站三钉：vftable 写 0x6f03a1cb（`mov [ebx],0x6f95288c`）／双标签写
/// 0x6f03a1e7（`[+0xc]='lga+'`）／0x6f03a1ee（`[+0x10]='aga+'`）；第二构造通道
/// `0x6f03a383`（`mov [ecx+0xc],'lga+'`）＋`[+4]=id`／`[+8]=arg2`／`[+0x54]`＝CUnit
/// 指针域（写方族沿留）。
pub const ST_CA_TOR_VFTABLE_WRITE: u32 = 0x6f03_a1cb;
pub const ST_CA_TOR_TAG_AGENT: u32 = 0x6f03_a1e7;
pub const ST_CA_TOR_TAG_AGENT_ALT: u32 = 0x6f03_a1ee;
pub const ST_CA_TOR2_TAG_WRITE: u32 = 0x6f03_a383;
pub const CA_FIELD_UNIT_PTR: u32 = 0x54;
/// body1 端点派发槽（`mov edx,[edi]; call [edx+0x7c]`(ecx=ctx, 栈 src/&start/dst/&end)
/// ＝ctx 多态端点计算派发站 0x6f6b7376）与插值快路体 [`FN_CB_ENDPOINT_HELPER_A`]
/// （200B，单位插值渲染位置快路：全局时查→[0x6fbb81d4/0x6fbb81d8]→[unit vt+0xb8]
/// 位置提供者→[provider vt+0x1c]→变换链→12B 出参）。
pub const CB_CTX_ENDPOINT_DISPATCH_SLOT: u32 = 0x7c;
pub const ST_CB_CTX_ENDPOINT_DISPATCH: u32 = 0x6f6b_7376;

/// resolver 站 edx 源行（EV5 §5.2：16 站 mov edx,imm32／xor edx,edx 字节钉对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripCallbackTargetRow {
    /// resolver 安装站（mov/xor 后继站址）。
    pub station: u32,
    /// edx 源＝回调目标体（0＝NULL 直通）。
    pub target: u32,
}

/// 16 站回调目标表（EV5 §5.2；目标集计数＝[`FN_STRIP_CALLBACK_MAIN`]×6／
/// [`STRIP_CALLBACK_TARGET_NULL`]×8／[`FN_STRIP_CALLBACK_B`]×1／
/// [`FN_STRIP_CALLBACK_C`]×1 合计 16＝回调唯一目标集；签名 (ecx=ctx 对象,
/// edx=&start 12B 出参,栈=&end 12B 出参)＝逐帧对象位置供给变换）。
pub const STRIP_CALLBACK_TARGET_STATIONS: [StripCallbackTargetRow; 16] = [
    StripCallbackTargetRow {
        station: 0x6f4cb_350,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f4d_288c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f503_c40,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f508_e2c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f5d_6ad3,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f5d_6af0,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f5d_c22f,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f5d_c24c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f629_aa0,
        target: 0x6f624_6f0,
    },
    StripCallbackTargetRow {
        station: 0x6f629_ac0,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f629_ae3,
        target: 0x6f624_870,
    },
    StripCallbackTargetRow {
        station: 0x6f62f_51c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f62f_53c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f62f_55f,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f6b_8470,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f6b_9a5c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
];

/// resolver 安装宿主行（EV5 §6.1：宿主界/E8 caller=0/串锚机械面；两级表＝安装宿主
/// ＋含宿主。**E13z/EV6 §C**＝`family` 列补定名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolverHostRow {
    /// 安装宿主入口。
    pub host: u32,
    /// 宿主内安装站（＝[`STRIP_CALLBACK_TARGET_STATIONS`] 对应行）。
    pub station: u32,
    /// 含宿主界注记（零串锚宿主＝域归类登记不越证，上游归属归对象域取证窗）。
    pub note: &'static str,
    /// **安装父类 RTTI 族名**（EV6 §C 全表定名；＝[`RESOLVER_HOST_FAMILIES`] 行 `rtti`）。
    pub family: &'static str,
}

/// 安装父类族行（EV6 §C 八族 RTTI 全定名：`.rdata` dword 反扫十六站恰八对相邻双槽
/// body@vt+0x9c／NULL@vt+0xa0，回走 vtable 基→COL→TD 得族名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolverHostFamily {
    /// 族 RTTI 名。
    pub rtti: &'static str,
    /// body 安装壳（也是父类 vt+0x9c 槽体）。
    pub body_shell: u32,
    /// NULL 安装壳（父类 vt+0xa0 槽体）。
    pub null_shell: u32,
    /// body 槽址（vt+0x9c）。
    pub body_slot: u32,
    /// NULL 槽址（vt+0xa0）。
    pub null_slot: u32,
    /// COL 地址。
    pub col: u32,
}

/// 八族族表（全为弹道/特效闪电族＝CMissile 族域 E-0250 行715 在档；槽偏移
/// +0x9c/+0xa0 八表全对合＝共享基类安装/撤销槽对）。
pub const RESOLVER_HOST_FAMILIES: [ResolverHostFamily; 8] = [
    ResolverHostFamily {
        rtti: "CEffectChainLightning",
        body_shell: 0x6f4cb_340,
        null_shell: 0x6f4d_2880,
        body_slot: 0x6f9c_9264,
        null_slot: 0x6f9c_9268,
        col: 0x6fa9_80b4,
    },
    ResolverHostFamily {
        rtti: "CMissileSpiritLink",
        body_shell: 0x6f503_c30,
        null_shell: 0x6f508_e20,
        body_slot: 0x6f9e_3428,
        null_slot: 0x6f9e_342c,
        col: 0x6faa_04e4,
    },
    ResolverHostFamily {
        rtti: "CMissileDrain",
        body_shell: 0x6f5d_6ac0,
        null_shell: 0x6f5d_c220,
        body_slot: 0x6fa2_03c4,
        null_slot: 0x6fa2_03c8,
        col: 0x6fab_4d50,
    },
    ResolverHostFamily {
        rtti: "CMissileForkedLightning",
        body_shell: 0x6f5d_6ae0,
        null_shell: 0x6f5d_c240,
        body_slot: 0x6fa3_0ef4,
        null_slot: 0x6fa3_0ef8,
        col: 0x6fab_a108,
    },
    ResolverHostFamily {
        rtti: "CMissileLightningAttack",
        body_shell: 0x6f629_a90,
        null_shell: 0x6f62f_510,
        body_slot: 0x6fa3_c0d0,
        null_slot: 0x6fa3_c0d4,
        col: 0x6fab_da24,
    },
    ResolverHostFamily {
        rtti: "CMissileManaBurn",
        body_shell: 0x6f629_ab0,
        null_shell: 0x6f62f_530,
        body_slot: 0x6fa3_f16c,
        null_slot: 0x6fa3_f170,
        col: 0x6fab_e844,
    },
    ResolverHostFamily {
        rtti: "CMissileManaFlare",
        body_shell: 0x6f629_ad0,
        null_shell: 0x6f62f_550,
        body_slot: 0x6fa3_f254,
        null_slot: 0x6fa3_f258,
        col: 0x6fab_e948,
    },
    ResolverHostFamily {
        rtti: "CRopeBase",
        body_shell: 0x6f6b_8460,
        null_shell: 0x6f6b_9a50,
        body_slot: 0x6fa5_0a48,
        null_slot: 0x6fa5_0a4c,
        col: 0x6fac_a490,
    },
];
/// 安装协议（EV6 §C）：`FUN_6f76f5a0`(ecx=目标句柄 `[this+off]`, edx=回调体/NULL,
/// 栈=父对象 this＝ctx)；off∈{0x78,0xb4,0xa0}＝父对象目标句柄域（`cmp −1` 缺省门）；
/// 壳零 E8 caller＝**壳本身是父类 vt 槽体**（不是调用面）。
pub const PANEL_INSTALL_OFFSETS: [u32; 3] = [0x78, 0xb4, 0xa0];
/// 八表 body 槽共享前驱 `0x6f6b2b50`（撤销/基座函数推定；体未转录＝EV6 §G1 沿留）。
pub const FN_INSTALL_SLOT_SHARED_PRED: u32 = 0x6f6b_2b50;

/// resolver 16 宿主域表（EV5 §6.1；E8 caller 全 0＝安装面非调用面；域锚＝
/// [`RESOLVER_HOST_DAMAGE_DOMAIN`] 内 3×push [`ADDR_WIDGET_DAMAGE_DATA_NAME`]；
/// **EV6 §C 归类定谳**＝16 宿主全落八族＝弹道/特效闪电族全表，EV5「域归类登记不越证」
/// 销案）。
pub const RESOLVER_HOST_TABLE: [ResolverHostRow; 16] = [
    ResolverHostRow {
        host: 0x6f4cb_340,
        station: 0x6f4cb_350,
        note: "22B 小壳；串锚=[]",
        family: "CEffectChainLightning",
    },
    ResolverHostRow {
        host: 0x6f4d_2880,
        station: 0x6f4d_288c,
        note: "含宿主 0x6f4d2740..864 292B；串锚=[]",
        family: "CEffectChainLightning",
    },
    ResolverHostRow {
        host: 0x6f503_c30,
        station: 0x6f503_c40,
        note: "22B 小壳；串锚=[]",
        family: "CMissileSpiritLink",
    },
    ResolverHostRow {
        host: 0x6f508_e20,
        station: 0x6f508_e2c,
        note: "含宿主 0x6f508540..b7d 1597B；串锚=[]",
        family: "CMissileSpiritLink",
    },
    ResolverHostRow {
        host: 0x6f5d_6ac0,
        station: 0x6f5d_6ad3,
        note: "25B 小壳；串锚=[]",
        family: "CMissileDrain",
    },
    ResolverHostRow {
        host: 0x6f5d_6ae0,
        station: 0x6f5d_6af0,
        note: "22B 小壳；串锚=[]",
        family: "CMissileForkedLightning",
    },
    ResolverHostRow {
        host: 0x6f5d_c220,
        station: 0x6f5d_c22f,
        note: "含宿主 0x6f5dc110..1e5 213B；串锚=[]",
        family: "CMissileDrain",
    },
    ResolverHostRow {
        host: 0x6f5d_c240,
        station: 0x6f5d_c24c,
        note: "同域双安装宿主（含宿主同 0x6f5dc110..1e5）；串锚=[]",
        family: "CMissileForkedLightning",
    },
    ResolverHostRow {
        host: 0x6f629_a90,
        station: 0x6f629_aa0,
        note: "含宿主 0x6f628c40..ce3 163B；串锚=[]",
        family: "CMissileLightningAttack",
    },
    ResolverHostRow {
        host: 0x6f629_ab0,
        station: 0x6f629_ac0,
        note: "同域三连安装宿主之一；串锚=[]",
        family: "CMissileManaBurn",
    },
    ResolverHostRow {
        host: 0x6f629_ad0,
        station: 0x6f629_ae3,
        note: "同域三连安装宿主之一；串锚=[]",
        family: "CMissileManaFlare",
    },
    ResolverHostRow {
        host: 0x6f62f_510,
        station: 0x6f62f_51c,
        note: "三小壳之一 18B；串锚=[]",
        family: "CMissileLightningAttack",
    },
    ResolverHostRow {
        host: 0x6f62f_530,
        station: 0x6f62f_53c,
        note: "三小壳之一 18B；串锚=[]",
        family: "CMissileManaBurn",
    },
    ResolverHostRow {
        host: 0x6f62f_550,
        station: 0x6f62f_55f,
        note: "三小壳之一 18B；串锚=[]",
        family: "CMissileManaFlare",
    },
    ResolverHostRow {
        host: 0x6f6b_8460,
        station: 0x6f6b_8470,
        note: "widget 伤害数据域（含宿主 [RESOLVER_HOST_DAMAGE_DOMAIN] 183B＝3×push 0x6fbb1e7c）",
        family: "CRopeBase",
    },
    ResolverHostRow {
        host: 0x6f6b_9a50,
        station: 0x6f6b_9a5c,
        note: "含宿主 0x6f6b9940..a62 290B；串锚=[]",
        family: "CRopeBase",
    },
];
/// `.?AUWidgetDamageData@@` 型名串 `0x6fbb1e7c`（活档直读＝resolver 宿主域锚）。
pub const ADDR_WIDGET_DAMAGE_DATA_NAME: u32 = 0x6fbb_1e7c;
/// widget 伤害数据域含宿主 `0x6f6b81c0`（[0x6f6b81c0..277) 183B；内含安装宿主
/// [`RESOLVER_HOST_TABLE`] 0x6f6b8460 行）。
pub const RESOLVER_HOST_DAMAGE_DOMAIN: u32 = 0x6f6b_81c0;

// ── E13q 噪声填充体逐指令锚（SPLAT-STRIP-EV4 §E；注记面，行为零改动） ──

/// 闪电域 BSS RNG 状态体 `0x6fbf16a0`（EV4 §E 新锚：填充体三轴抖动 [`FN_NOISE_RNG_NEXT`]
/// 三调共用 ecx=0x6fbf16a0；＝E12 六槽归属定谳的闪电专用槽同址）。
pub const ADDR_SEGMENT_RNG_SLOT: u32 = 0x6fbf_16a0;
/// RNG 步进体 `FUN_6f199400`（填充体调用普查恰 3＝三轴各一）。
pub const FN_NOISE_RNG_NEXT: u32 = 0x6f19_9400;
/// (double)(unsigned) 修正表 `0x6f9517c0`（双精度二元 {0.0@+0, 2^32@+8}；`shr
/// ecx,0x1f` 逻辑移@0x6f87a4ad＋`addsd [ecx*8+表]`@0x6f87a4b5/0x6f87a60e＝无符号
/// 惯用法；Ghidra 伪码 `[-(i>>31)]` 显示形 vs 字节逻辑移正向索引＝修正表读法以
/// 字节为准〔EV4 §F6 勘正候选〕）。
pub const ADDR_DOUBLE_CORRECTION_TABLE: u32 = 0x6f95_17c0;
/// 2.0f 常量 `[0x6f95ad98]`（段数式 +2.0f 站 0x6f87a485＋抖动对称轴 2.0f−x 双用）。
pub const ADDR_F32_2_0: u32 = 0x6f95_ad98;
/// 容器 resize 体 `FUN_6f0d3620`（填充体调用恰 1＝resize(点数)＝trunc(len/ASL+2)+1；
/// 条带面同族引用＝EV4 §3.4 GL 绘制提交增容门）。
pub const FN_NOISE_RESIZE: u32 = 0x6f0d_3620;
/// 截断助手 `FUN_6f7712e0`（FONT-W2 在档；填充体段数截断站 0x6f87a48d 调用恰 1；
/// inf/NaN 支返 EAX=0＝E9c 病态面在档）。
pub const FN_TRUNC_HELPER: u32 = 0x6f77_12e0;

/// `CLightningInfo`（`vt = 0x6fa5a6ec`）单行记录。
#[derive(Debug, Clone, PartialEq)]
pub struct LightningDataRow {
    pub name: String,
    pub comment: String,
    pub dir: String,
    pub file: String,
    /// `Dir + "\\" + file`（当 `file` 非空；`Dir == ""` 仍拼 `"\\"`）；`file` 缺失则 `None`。
    pub texture_path: Option<String>,
    pub avg_seg_len: f32,
    pub width: f32,
    /// `+0x28` ARGB dword（各列低字节：`A<<24|R<<16|G<<8|B`）。
    pub color: u32,
    pub noise_scale: f32,
    pub tex_coord_scale: f32,
    pub duration: f32,
    /// `+0x54` 有效旗（SLK 命中为 `true`，兜底为 `false`）。
    pub valid: bool,
}

/// `Splats\LightningData.slk` 表（13 列读入器）。
#[derive(Debug, Clone, Default)]
pub struct LightningDataTable {
    rows: BTreeMap<String, LightningDataRow>,
}

impl LightningDataTable {
    /// 从 `Splats\LightningData.slk` 原文字节解析全部行（`FUN_6f766cb0` 13 列）。
    pub fn from_slk_bytes(bytes: &[u8]) -> Result<Self, SlkError> {
        let doc = parse_slk(bytes)?;
        let col_of = slk_header_map(&doc);
        let idx = |k: &str| col_of.get(&k.to_ascii_lowercase()).copied();
        let c_name = idx("Name");
        let c_comment = idx("comment");
        let c_dir = idx("Dir");
        let c_file = idx("file");
        let c_seg = idx("AvgSegLen");
        let c_w = idx("Width");
        let c_a = idx("A");
        let c_r = idx("R");
        let c_g = idx("G");
        let c_b = idx("B");
        let c_noise = idx("NoiseScale");
        let c_tex = idx("TexCoordScale");
        let c_dur = idx("Duration");

        let (max_row, _) = doc.extent();
        let mut rows = BTreeMap::new();
        for r in 1..=max_row {
            let Some(name) = c_name.and_then(|c| slk_cell_str(doc.cell(c, r))) else {
                continue;
            };
            if name.is_empty() {
                continue;
            }
            let dir = c_dir
                .and_then(|c| slk_cell_str(doc.cell(c, r)))
                .unwrap_or_default();
            let file_opt = c_file.and_then(|c| slk_cell_str(doc.cell(c, r)));
            let texture_path = file_opt
                .as_ref()
                .filter(|f| !f.is_empty())
                .map(|f| format!("{dir}\\{f}"));
            let a = c_a.map_or(0, |c| (slk_cell_i32(doc.cell(c, r)) as u32) & 0xFF);
            let rc = c_r.map_or(0, |c| (slk_cell_i32(doc.cell(c, r)) as u32) & 0xFF);
            let g = c_g.map_or(0, |c| (slk_cell_i32(doc.cell(c, r)) as u32) & 0xFF);
            let b = c_b.map_or(0, |c| (slk_cell_i32(doc.cell(c, r)) as u32) & 0xFF);
            let row = LightningDataRow {
                name: name.clone(),
                comment: c_comment
                    .and_then(|c| slk_cell_str(doc.cell(c, r)))
                    .unwrap_or_default(),
                dir,
                file: file_opt.unwrap_or_default(),
                texture_path,
                avg_seg_len: c_seg.map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                width: c_w.map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                color: (a << 24) | (rc << 16) | (g << 8) | b,
                noise_scale: c_noise.map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                tex_coord_scale: c_tex.map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                duration: c_dur.map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                valid: true,
            };
            rows.insert(name, row);
        }
        Ok(Self { rows })
    }

    pub fn insert_row(&mut self, row: LightningDataRow) {
        self.rows.insert(row.name.clone(), row);
    }

    pub fn get(&self, name: &str) -> Option<&LightningDataRow> {
        self.rows.get(name)
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// 闪电实例记录（`0x8c` B，`FUN_6f879ed0`）。
#[derive(Debug, Clone, PartialEq)]
pub struct LightningRecord {
    /// `+0x0..+0x8` start.x,y／`+0x8` start.z（条带提交体 z 写回站 `0x6f87aa33`
    /// `mov [edi+8],eax`；E13e 增补 §B 勘正消费＝resolver 契约含 z）。
    pub start: [f32; 3],
    /// `+0xc..+0x14` end.x,y／`+0x14` end.z（条带提交体 z 写回站 `0x6f87aa3f`
    /// `mov [edi+0x14],eax`；记录基写站普查恰 {0x0,0x8,0xc,0x14,0x48} 五站完备，
    /// E13e 增补 §B）。
    pub end: [f32; 3],
    /// `+0x18` AvgSegLen（条带族 setter `FUN_6f87b1b0` 写站 `0x6f87b1b8`＋自带置脏
    /// `0x6f87b1bd`＝域偏移补钉，E13g 增补 §E 在档对合）。
    pub avg_seg_len: f32,
    /// `+0x1c` Width（条带 quad 半宽基乘数＝E13i sqrt 归一化法线 ×[rec+0x1c]；
    /// **E13m/EV4 §A SLK 域定谳**＝LightningData.slk Width 列→CLightningInfo
    /// row+0x24→AddLightningEx 层压栈 [`ST_ROW_WIDTH_LOAD`]→创建壳 [`FN_WIDTH_SHELL`]
    /// 栈参平移→创建体写站 [`ST_WIDTH_WRITE_CREATE`]（装载站 [`ST_WIDTH_LOAD_CREATE`]，
    /// 无伴随置脏站＝此前已置脏）；**创建期定死**＝MoveLightning 族（FUN_6f87a7f0）
    /// 零 +0x1c 写站＝移线不动宽度＋JASS native 表零 Width 写入口（e0313 行 25 对合）
    /// ＋记录级 setter [`FN_WIDTH_SETTER_DEAD`]＝零引用死站〔EV5 §3 成因定谳＝
    /// 未接线 API 残留：四通道零引用＋家族 wiring 图 [`WIDTH_SETTER_FAMILY_WIRING`]
    /// 十件同块零接线＝系统性残留面；读站全为直接域消费 [`WIDTH_READ_STATIONS`]
    /// 〔**E13ac 五站逐站定性** [`WIDTH_READ_STATION_ROLES`]＝缺省门/首行基/第二行/+支/−支〕〕）。
    pub width: f32,
    /// `+0x38` **LightningColor**（E13k／EV3 §F 域名定谳）：ARGB 打包 dword，
    /// A=最高字节 `+0x3b`（packing `A<<24|R<<16|G<<8|B`＝`cvttss2si(c×255)&0xff`
    /// 逐分量无钳制，255.0f=[0x6f956ab0]）。生命周期 10 站收口＝ctor 清 0
    /// `0x6f879f04`／SLK 装填 `0x6f87a3c0`／双 getter（[`FN_COLOR_GETTER_REC`]
    /// ＋[`FN_COLOR_GETTER_INDEXED`]）／条带尾段通道 1/2 消费（[`ST_STRIP_COLOR_ALPHA_BYTE`]
    /// byte→通道 1·[`ST_STRIP_COLOR_FULL`] dword→通道 2）／双 setter
    /// （[`FN_COLOR_SETTER_REC`]/[`FN_COLOR_SETTER_INDEXED`]，**无置脏站＝置色不置
    /// 脏**）／b830 域清 0／c7ef movq 邻读；记录私有域（域外零命中）＝RTTI 负结论
    /// 对合（记录 ctor `mov dword [esi],0` 零 vt 写＝非多态形态）。
    pub color: u32,
    pub noise_scale: f32,
    pub tex_coord_scale: f32,
    pub duration: f32,
    /// `+0x48` 脏位（Create ctor/装填体、Move 端点写、记录 setter〔含 +0x18 setter
    /// `FUN_6f87b1b0` 自带置脏站；+0x38 双 setter `FUN_6f87b1d0/1e0` **无置脏站**
    /// ＝域名未定谳产品不建模，E13g 增补 §E〕置 1；SetColor 不置脏；条带提交体
    /// 写回站 `0x6f87aa42`；每帧体重生成后清 0＝门读站 0x6f87b3fc／清站 0x6f87b558）。
    pub dirty: bool,
    /// `+0x4c` 点向量 `{count, cap, array}`（重生成 resize 精确配额 count=cap=n；
    /// 混合环就地改写 i=1..n−1，点 0 锚定）。
    pub points: Vec<[f32; 3]>,
    /// `+0x58` 12B 元素向量（装配 resize 零填充，每帧体不写值）。
    pub verts_b: Vec<[f32; 3]>,
    /// `+0x64` UV 对向量（count=cap=2n；缓存键＝引擎 `[+0x68]` cap）。
    pub uv: Vec<[f32; 2]>,
    /// `+0x70` u16 索引字向量（装配=身份序 0..2n−1）。
    pub index_words: Vec<u16>,
    /// `+0x7c` UV 相位累计（每帧体步①：fmod(dt+phase, TexCoordScale)）。
    pub uv_phase: f32,
    pub texture_path: Option<String>,
    pub active: bool,
    /// `+0x80` 条带回调域保留槽（ctor `FUN_6f879ed0` 站 `0x6f879f7d` 零初始化；ctor 内
    /// 读站 `0x6f87a069` 在档；域角色未定谳＝零值承载，E13b／e0313m §2.5）。
    pub strip_slot80: u32,
    /// `+0x84` 条带提交回调函数指针（ctor 站 `0x6f879f87` 零初始化；`0`=空→提交体
    /// `0x6f87a9e9 je 0x6f87aa49` 跳过分派直达全局门；装配体写面＝[`Self::install_strip_callback_pair`]
    /// ／[`LightningManager::install_strip_callback_indexed`]，E13b／e0313m §2.5b；
    /// **E13v/EV5 §5 目标集定谳**＝引擎唯一目标集 [`STRIP_CALLBACK_TARGET_STATIONS`]
    /// 16 站 {0x6f6b7310×6/NULL×8/0x6f6246f0×1/0x6f624870×1}＝**对象挂接端点供给
    /// 回调族**（签名 (ecx=ctx,edx=&start 12B 出参,栈=&end 12B 出参)；NULL＝无变换
    /// 直通；**E13y/EV6 §B 属主类定谳**＝取点接口类 **CUnit**（[`RTTI_CUNIT_VFTABLE`]
    /// 槽 46 位置提供者＝端点供给核心）＋中间解析类 **CAgentBaseAbs**
    /// （[`RTTI_CAGENTBASEABS_VFTABLE`] 'lga+'/'aga+' 双标签）＋安装父类八族
    /// （[`RESOLVER_HOST_FAMILIES`]）⇒业务名＝**单位挂接端点供给回调族**＝两端点逐帧
    /// 跟随两 CUnit 的插值渲染位置；产品本域＝显式 resolver 注入口径非引擎复刻）。
    pub strip_callback: u32,
    /// `+0x88` 条带提交回调 ctx（分派站 `0x6f87aa1d call esi` 时 ecx=ctx；
    /// 装配体 FUN_6f87b200 站 `0x6f87b213`／FUN_6f87b230 站 `0x6f87b241` 写面）。
    pub strip_callback_ctx: u32,
}

impl LightningRecord {
    /// **记录级装配体 `FUN_6f87b230`**（ret 4；E13b／e0313m §2.5b）：从源结构拷
    /// `{callback, ctx}` 对入 `[this+0x84]`/`[this+0x88]`（站 `0x6f87b238`
    /// `mov [this+0x84],[arg]+0`／`0x6f87b241` `mov [this+0x88],[arg]+4`）。
    /// 引擎 0 E8 直呼＝表/虚候选沿留；头钉 `558bec8b5508`。
    pub fn install_strip_callback_pair(&mut self, callback: u32, ctx: u32) {
        self.strip_callback = callback;
        self.strip_callback_ctx = ctx;
    }
}

/// 闪电管理器（`[FUN_6f770f50()+0x34]`；句柄=`索引 + 1`，`0`＝空）。
#[derive(Debug, Clone)]
pub struct LightningManager {
    pub table: LightningDataTable,
    pub records: Vec<LightningRecord>,
    pub free_indices: Vec<usize>,
    /// **E9b/E13l 全局噪声向量容器**（引擎 `[0x6fbf16a8..0x6fbf16b4)` 12B＝
    /// {count, cap, 数据指针@+0x8＝[`ADDR_NOISE_CONTAINER_BUF`] `[0x6fbf16b0]`}；
    /// EV3 §B 勘正消费：**清零站 [`ST_NOISE_CONTAINER_ZERO`] 0x6f87b589 在一次性惰
    /// 初始化支内**（门 [`ADDR_NOISE_LAZY_GATE`] bit0 置位后永不再执行）＝CRT atexit
    /// 进程级析构登记（释放器 [`FN_NOISE_ATEXIT_RELEASER`]＝Storm 型化释放
    /// `FUN_6f1205ce(ptr, '.?AVC3Vector@NTempest@@'@0x6fb7df54, −2, 0)`，E-0328 族
    /// 对合）＋容器三 dword 首用清零——EV2「每帧体清」读法勘正。填充方＝生成核
    /// `FUN_6f87a410` 每记录二次写入；**EV4 §E 填充体逐指令定谳（E13q）**＝折线点列
    /// 重填：A=[rec+0..0x8]／B=[rec+0xc..0x14] 端点→len=sqrt（cvtps2pd→CRT sqrt→
    /// f64 域精确）→段数 n=[`FN_TRUNC_HELPER`] 截断→(double)(unsigned) 修正表
    /// [`ADDR_DOUBLE_CORRECTION_TABLE`] {0.0@+0, 2^32@+8}→resize [`FN_NOISE_RESIZE`]
    /// (点数=n+1)→点0←A/点n←B（各 12B）→内点 i=1..n−1：p=A+d×(i×inv)（f64 乘→
    /// cvtpd2ps→f32）＋三轴抖动（RNG [`ADDR_SEGMENT_RNG_SLOT`] 经
    /// [`FN_NOISE_RNG_NEXT`]：u&0x7fffff|0x3f800000∈[1,2)，u<0→2.0f−x／u≥0→x−2.0f
    /// ⇒ (−1,1) 对称）×amp（NoiseScale×len）加点（调用普查＝sqrt/trunc/resize 恰 1、
    /// RNG 恰 3）；混合环（[`MIX_RING_BEGIN`..`MIX_RING_END`]）
    /// ＝rec 点×0.75f（[`ADDR_MIX_CONST_REC_075`]）＋**[0x6fbf16b0] 容器数据指针
    /// buf**×0.25f（[`ADDR_MIX_CONST_BUF_025`]）——e0313 行 198 精确化，12B/段步进。
    /// 产品 `Vec` 首用即分配＝引擎内存管理机制无观察差）。
    pub blend_buffer: Vec<[f32; 3]>,
    /// **E12 闪电专用 RNG 槽**（引擎 `0x6fbf16a0`，`{值, 索引字}`，核＝[`TableRng`]）。
    /// 开局状态定谳 `{0, 0}`（FXENV-EV3 B 节：播种站 `FUN_6f019200` `init(0)`、
    /// CRT 初始化表 `0x6f9509c8` 注册＝BSS 零态；EV2 T4 的 `{0xee721ed6, 0x34708874}`
    /// 是 T3 单台 18 步残留，emu S 节勘误定谳）。`seed_segment_rng`/`set_segment_rng_state`
    /// 保留显式覆盖口。**独立性＝六槽普查定谳（E12b；FHRES-EV §C／static §3/§3.1）**：不与
    /// JASS 全局流 `[0x6fbc5fb0]` 共用，且六槽各态独立——本槽＝闪电专用流（恰 4 站）；同族
    /// `0x6fbe4044` 'SpRi'＝媒体·动画选序（原「精灵选序」句所指槽；E-0306/E-0332）、`0x6fbe610c`
    /// ＝音频域（含 GetTickCount 再播种）、`0x6fbe3f74`＝随机数支撑库内部流、`0x6fbe3f94`＝
    /// 实例渲染·特效带变差流、`0x6fbe6dc4`＝帧带流（E-0328/EV3 B 引用普查）。
    pub segment_rng: Option<TableRng>,
    /// 审计轨迹：地面高查询序 `(x, y)`（验证先终点后起点）。
    pub ground_z_log: Vec<(f32, f32)>,
    /// 审计轨迹：可见性查询序 `(x, y)`（验证先起点后终点）。
    pub visibility_log: Vec<(f32, f32)>,
    /// 审计轨迹：`advance` 逐帧处理序（壳 `FUN_6f87b640` 逆序遍历观察，emu M.order）。
    pub advance_order_log: Vec<usize>,
}

impl Default for LightningManager {
    fn default() -> Self {
        Self {
            table: LightningDataTable::default(),
            records: Vec::new(),
            free_indices: Vec::new(),
            blend_buffer: Vec::new(),
            segment_rng: Some(TableRng::from_state(0, 0)),
            ground_z_log: Vec::new(),
            visibility_log: Vec::new(),
            advance_order_log: Vec::new(),
        }
    }
}

impl LightningManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// `AddLightning@0x6f1da010`：先取终点 `(x2, y2)` 后取起点 `(x1, y1)` 地面高，再走 `AddLightningEx`。
    #[allow(clippy::too_many_arguments)]
    pub fn add_lightning(
        &mut self,
        code_name: Option<&str>,
        check_visibility: bool,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        mut ground_z: impl FnMut(f32, f32) -> f32,
        vis_fn: impl FnMut(f32, f32) -> bool,
    ) -> i32 {
        self.ground_z_log.push((x2, y2));
        let z2 = ground_z(x2, y2);
        self.ground_z_log.push((x1, y1));
        let z1 = ground_z(x1, y1);
        self.add_lightning_ex(code_name, check_visibility, x1, y1, z1, x2, y2, z2, vis_fn)
    }

    /// `AddLightningEx@0x6f1da090`。
    #[allow(clippy::too_many_arguments)]
    pub fn add_lightning_ex(
        &mut self,
        code_name: Option<&str>,
        check_visibility: bool,
        x1: f32,
        y1: f32,
        z1: f32,
        x2: f32,
        y2: f32,
        z2: f32,
        mut vis_fn: impl FnMut(f32, f32) -> bool,
    ) -> i32 {
        let Some(name) = code_name.filter(|s| !s.is_empty()) else {
            return 0;
        };
        if check_visibility {
            self.visibility_log.push((x1, y1));
            let v1 = vis_fn(x1, y1);
            if !v1 {
                self.visibility_log.push((x2, y2));
                if !vis_fn(x2, y2) {
                    return 0;
                }
            }
        }
        let Some(row) = self.table.get(name).filter(|r| r.valid).cloned() else {
            return 0;
        };
        let rec = LightningRecord {
            start: [x1, y1, z1],
            end: [x2, y2, z2],
            avg_seg_len: row.avg_seg_len,
            width: row.width,
            color: row.color,
            noise_scale: row.noise_scale,
            tex_coord_scale: row.tex_coord_scale,
            duration: row.duration,
            dirty: true,
            points: Vec::new(),
            verts_b: Vec::new(),
            uv: Vec::new(),
            index_words: Vec::new(),
            uv_phase: 0.0,
            texture_path: row.texture_path,
            active: true,
            // E13b：ctor FUN_6f879ed0 站 0x6f879f7d/0x6f879f87 写 [rec+0x80]/[rec+0x84]=0
            // 零初始化（+0x88 ctx 域随记录零态）。
            strip_slot80: 0,
            strip_callback: 0,
            strip_callback_ctx: 0,
        };
        let idx = if let Some(reuse) = self.free_indices.pop() {
            self.records[reuse] = rec;
            reuse
        } else {
            let i = self.records.len();
            self.records.push(rec);
            i
        };
        (idx + 1) as i32
    }

    /// `MoveLightning@0x6f1f0d60`：同序先终点后起点取地面高再走 `MoveLightningEx`。
    #[allow(clippy::too_many_arguments)]
    pub fn move_lightning(
        &mut self,
        handle: i32,
        check_visibility: bool,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        mut ground_z: impl FnMut(f32, f32) -> f32,
        vis_fn: impl FnMut(f32, f32) -> bool,
    ) -> bool {
        if handle <= 0 {
            return false;
        }
        self.ground_z_log.push((x2, y2));
        let z2 = ground_z(x2, y2);
        self.ground_z_log.push((x1, y1));
        let z1 = ground_z(x1, y1);
        self.move_lightning_ex(handle, check_visibility, x1, y1, z1, x2, y2, z2, vis_fn)
    }

    /// `MoveLightningEx@0x6f1f0de0`。
    #[allow(clippy::too_many_arguments)]
    pub fn move_lightning_ex(
        &mut self,
        handle: i32,
        check_visibility: bool,
        x1: f32,
        y1: f32,
        z1: f32,
        x2: f32,
        y2: f32,
        z2: f32,
        mut vis_fn: impl FnMut(f32, f32) -> bool,
    ) -> bool {
        if handle <= 0 {
            return false;
        }
        if check_visibility {
            self.visibility_log.push((x1, y1));
            let v1 = vis_fn(x1, y1);
            if !v1 {
                self.visibility_log.push((x2, y2));
                if !vis_fn(x2, y2) {
                    return false;
                }
            }
        }
        let idx = (handle - 1) as usize;
        let Some(rec) = self.records.get_mut(idx) else {
            return false;
        };
        rec.start = [x1, y1, z1];
        rec.end = [x2, y2, z2];
        rec.dirty = true;
        true
    }

    /// `DestroyLightning@0x6f1df6d0 → FUN_6f87a930`：
    /// 原版双销别名怪癖精确复刻——不检查是否已失活，清旗并无条件压入 `free_indices`。
    pub fn destroy_lightning(&mut self, handle: i32) -> bool {
        if handle <= 0 {
            return false;
        }
        let idx = (handle - 1) as usize;
        let Some(rec) = self.records.get_mut(idx) else {
            return false;
        };
        rec.active = false;
        self.free_indices.push(idx);
        true
    }

    /// `SetLightningColor@0x6f1f5e00`（无钳制打包）。
    pub fn set_lightning_color(&mut self, handle: i32, r: f32, g: f32, b: f32, a: f32) -> bool {
        if handle <= 0 {
            return false;
        }
        let idx = (handle - 1) as usize;
        let Some(rec) = self.records.get_mut(idx) else {
            return false;
        };
        rec.color = pack_argb_unclamped_f32(r, g, b, a);
        true
    }

    /// `GetLightningColorA/R/G/B` 共享读核（`soft_div(int_to_f32(byte), 255.0f)`）。
    fn get_channel(&self, handle: i32, shift: u32) -> f32 {
        if handle <= 0 {
            return 0.0;
        }
        let idx = (handle - 1) as usize;
        let Some(rec) = self.records.get(idx) else {
            return 0.0;
        };
        let byte = ((rec.color >> shift) & 0xFF) as i32;
        soft_div(int_to_f32(byte), 255.0f32)
    }

    pub fn get_lightning_color_a(&self, handle: i32) -> f32 {
        self.get_channel(handle, 24)
    }
    pub fn get_lightning_color_r(&self, handle: i32) -> f32 {
        self.get_channel(handle, 16)
    }
    pub fn get_lightning_color_g(&self, handle: i32) -> f32 {
        self.get_channel(handle, 8)
    }
    pub fn get_lightning_color_b(&self, handle: i32) -> f32 {
        self.get_channel(handle, 0)
    }

    pub fn get(&self, handle: i32) -> Option<&LightningRecord> {
        if handle <= 0 {
            return None;
        }
        self.records.get((handle - 1) as usize)
    }

    // ===== E13b 条带提交回调装配面（FHRES-EV §B；e0313m §2.5b 钉） =====

    /// **索引式装配体 `FUN_6f87b200`**（0x6f87b200..0x6f87b221，ret 0xc；头钉
    /// `558bec8b4908`）：按管理器记录表 `[ecx+eax*4]` 取记录（站 `0x6f87b210`
    /// `mov eax,[ecx+eax*4]`），写 `[rec+0x88]=ctx`（站 `0x6f87b213`）→
    /// `[rec+0x84]=callback`（站 `0x6f87b219`）。引擎 E8 调用面恰一站
    /// `0x6f76f5af`∈`FUN_6f76f5a0`（0x6f76f5xx 柄壳族，业务未定谳＝沿留）。
    pub fn install_strip_callback_indexed(
        &mut self,
        index: usize,
        callback: u32,
        ctx: u32,
    ) -> bool {
        let Some(rec) = self.records.get_mut(index) else {
            return false;
        };
        rec.strip_callback_ctx = ctx; // 0x6f87b213 mov [eax+0x88],esi（先写 ctx）
        rec.strip_callback = callback; // 0x6f87b219 mov [eax+0x84],edx（后写 callback）
        true
    }

    // ===== E9 段几何生成（E-0313 增补 D 节；emu T3 4/4） =====

    /// 播种专用 RNG（`FUN_6f1ae7e0` init；E-0322 钉值 `{seed, (seed%61)<<2 | …}`）。
    /// 引擎开机默认＝播种站 `FUN_6f019200` 的 `init(0)`（E12），本方法供显式覆盖。
    pub fn seed_segment_rng(&mut self, seed: u32) {
        self.segment_rng = Some(TableRng::from_seed(seed));
    }

    /// 显式状态注入（宿主/测试固定口径）。
    pub fn set_segment_rng_state(&mut self, value: u32, index_word: u32) {
        self.segment_rng = Some(TableRng::from_state(value, index_word));
    }

    /// **生成核 `FUN_6f87a410(rec, out)`**（E-0313 增补 D 节；`d = B − A`）：
    /// `len = sqrt(d·d)`——精度路径 `cvtss2sd → _libm_sse2_sqrt_precise → cvtsd2ss`
    /// ＝f64 开方后回 f32（点积 mulss×3＋addss×2 链，T3 对角支已逐位对拍；
    /// 非对角求和序向量未钉）；段点数 `n = trunc(len/ASL + 2.0f) + 1`；
    /// `pts[0]=A`、`pts[n−1]=B`；中间点 `i=1..n−2` 每点三次取随机数（专用 RNG 槽）：
    /// `f = (rand & 0x7fffff) | 0x3f800000 ∈[1,2)`，`rand<0 ⇒ 2.0f − f，否则 f − 2.0f`
    /// （∈(−1,1]，符号位选支）；`pts[i] = A + d×(float)i×inv + noise×(NoiseScale×len)`，
    /// `inv = 1.0f/(n−1)`＝1/段数，乘序＝先 `d×i`、再 `×inv` 两步 f32，噪声写回后
    /// 原地三分量各自加（**结合序依契约 D 节文字、非向量**——T3 起点 A=(0,0,0)
    /// 分不出「先加基向量再原地加噪声」与「A 加（基向量加噪声）」）。
    ///
    /// **病态输入（E9c；引擎侧定谳＝FHRES-EV §A／static §1／emu V0–V5）**——引擎对 ASL
    /// `[rec+0x18]` 无零守卫（0x6f87a480 `divss` 前守卫站 0），截断助手 inf/NaN 支返 `EAX=0`
    /// （0x6f771475）⇒ `n=eax+1` 分三类边界：
    /// - **A 类 `n==1`**（ASL=0 → len÷0＝±inf／`len` 非有限〔NaN·±inf〕／−1<len÷ASL<1；emu V1/V2/V3）
    ///   ＝`pts[0]=A` 后 `pts[n−1]=pts[0]` 以 B 覆写首元素（负索引折回）、中段环出口
    ///   `cmp i,(n−1)=0` 对自增 i 永不成立＝**无界环**（281 步 RNG 截停仍在环；每轮 3 RNG＋
    ///   12B 点写 `array+12i` 前进＝**越界写推进域**，配额外 canary 变字实证）；
    /// - **B 类 `n≤0`**（trunc≤−1；emu V4 `ASL=−1.4`／V5 `ASL=−1`）＝**崩溃域**：`n=0` 走 resize
    ///   `FUN_6f0d3620` 零释放三清（array=NULL）→ `pts[0]` 首存 `[NULL]`（执行台零页映射＝落零页；
    ///   真机零页不映射＝首存即崩）＋`pts[n−1]` 野写 `0xfffffff4` 崩 @0x6f87a500；`n<0` 走 grow
    ///   助手 `12×count` 回绕巨请求（双拒：realloc+alloc）→ count 先写 → 填充环自 array=0 零写
    ///   崩 @0x6f0d36ce；
    /// - **C 类 `n≥2`**＝正常路径（emu V0 基线复钉：trunc=7／n=8／18 步 RNG／末态
    ///   `{0xee721ed6, 0x34708874}`／`pts[0]=A`、`pts[7]=B`）。
    ///
    /// **产品保护面（显式口径，非引擎复刻）**：截断后 `n<2` 返 `None` 不产几何、不加断言、
    /// 不写猜测分支——引擎三类病态**全部无守卫走向崩溃域、无 `None` 等价物**；本条只升注释，
    /// 行为面（点数公式／RNG 步进／`n<2` 分支）零改动。
    ///
    /// **EV4 §E 逐指令对合（E13q）**：体 [0x6f87a410,0x6f87a6bd) 685B 全转录＝折线点列
    /// 重填——段数截断站 0x6f87a48d（[`FN_TRUNC_HELPER`]）→(double)(unsigned) 修正表
    /// [`ADDR_DOUBLE_CORRECTION_TABLE`]（`shr ecx,0x1f`@0x6f87a4ad 逻辑移＋
    /// `addsd [ecx*8+表]`@0x6f87a4b5/0x6f87a60e；C 类 n≥2 域值恒等＝产品 `as f32`
    /// 转换无观察差，负域＝E9c 守卫面不达）→resize（[`FN_NOISE_RESIZE`]，点数）→
    /// 端点装填/内点 lerp/三轴抖动（RNG [`ADDR_SEGMENT_RNG_SLOT`]）逐式＝上文契约
    /// 文字承载，行为零改动。
    pub fn geometry_core(rec: &LightningRecord, rng: &mut TableRng) -> Option<Vec<[f32; 3]>> {
        let d = [
            rec.end[0] - rec.start[0],
            rec.end[1] - rec.start[1],
            rec.end[2] - rec.start[2],
        ];
        let l2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        let len = (f64::from(l2).sqrt()) as f32;
        let n = cvttss2si_i32(len / rec.avg_seg_len + 2.0f32) + 1;
        if !(n >= 2) {
            return None;
        }
        let n = n as usize;
        let inv = 1.0f32 / ((n - 1) as f32);
        let nsl = rec.noise_scale * len;
        let mut pts = Vec::with_capacity(n);
        pts.push(rec.start);
        for i in 1..n - 1 {
            let mut noise = [0.0f32; 3];
            for v in &mut noise {
                let r = rng.next_u32();
                // f=(rand & 0x7fffff) | 0x3f800000 ∈[1,2)；rand 符号位选支 ∈(−1,1]
                let f = f32::from_bits((r & 0x007F_FFFF) | 0x3F80_0000);
                *v = if r & 0x8000_0000 != 0 {
                    2.0f32 - f
                } else {
                    f - 2.0f32
                };
            }
            let fi = i as f32;
            // 乘序两步 f32：d×i 先、×inv 后；先 A 加基向量，再原地加噪声
            let mut p = [
                rec.start[0] + d[0] * fi * inv,
                rec.start[1] + d[1] * fi * inv,
                rec.start[2] + d[2] * fi * inv,
            ];
            p[0] += noise[0] * nsl;
            p[1] += noise[1] * nsl;
            p[2] += noise[2] * nsl;
            pts.push(p);
        }
        pts.push(rec.end);
        Some(pts)
    }

    /// 对句柄记录跑生成核并步进专用 RNG。开局默认已按 E12 播种 `{0,0}`；
    /// `segment_rng` 为 `None` 仅显式置空可达（防御路径，非引擎态）。
    /// 完整每帧链路（相位/脏位门/UV 装配/抖动）走 [`LightningManager::advance`]。
    pub fn generate_geometry(&mut self, handle: i32) -> Option<Vec<[f32; 3]>> {
        let rec = self.get(handle)?.clone();
        let mut rng = self.segment_rng.take()?;
        let pts = Self::geometry_core(&rec, &mut rng);
        self.segment_rng = Some(rng);
        pts
    }

    // ===== E9b 每帧链路（E-0313 增补 FXENV-EV3 A 节；emu F 5/U 16/M 2） =====

    /// **管理器逐记录壳 `FUN_6f87b640(mgr, dt)`**：`[mgr+4]` 计数、**逆序 dec 遍历**
    /// i=count−1→0；`[mgr+0x28]` 旗表 0 跳过（＝`active=false`，销毁记录整帧不参与，
    /// 含相位推进）；dt 值传参逐记录同值（emu M.order 处理序 [slot2, slot0]）。
    /// 引擎调用边＝环境总推进 `FUN_6f770670` 尾段 0x6f770705。
    ///
    /// `segment_rng == None` 仅显式置空可达（引擎槽恒已初始化），整帧跳过＝防御路径。
    pub fn advance(&mut self, dt: f32) {
        let Some(rng) = self.segment_rng.as_mut() else {
            return;
        };
        for i in (0..self.records.len()).rev() {
            if !self.records[i].active {
                continue;
            }
            Self::advance_record(&mut self.records[i], rng, &mut self.blend_buffer, dt);
            self.advance_order_log.push(i);
        }
    }

    /// **每帧体 `FUN_6f87b3b0(rec, dt)`**（EV3 A 节全式；返回＝重生成/抖动是否执行）：
    ///
    /// ① fmod 相位：`TexCoordScale == 0 → uv_phase = 0`（ucomiss 相等支，±0 同判）；
    /// 否则 f32 和 `dt + uv_phase`（addss 先行）→ cvtps2pd → CRT fmod（f64，保号可负
    /// 无钳制，NaN 除数走 fmod 支得 NaN）→ double→f32 舍入存回。
    /// ② 脏位门：`dirty` 时重生成（生成核写入点向量，resize 精确配额 count=cap=n），
    /// UV/索引装配仅在缓存键失配（引擎 `cmp 2n,[esi+0x68]`＝UV cap；产品 `uv.len()`
    /// 在每次装配后恒==cap，故等价）时执行——**缓存命中帧重生成照跑**；然后清脏
    /// （0x6f87b558 两路汇合）。装配：`inv=1/(2n−2)`、主环 `u=(float)edx×inv`、
    /// `pair[2k]=(u,0.0)`、`pair[2k+1]=(u,1.0)`、索引字身份序、尾段常量覆写 4 对
    /// `(0,0.5)×2`/`(1.0,0.5)×2`、`verts_b` 12B 零填充不写值。
    /// ③ 每帧无条件：全局缓冲（惰初始化门产品无观察差）二次生成（同 RNG 流）→
    /// 混合环 i=1..n−1（点 0 锚定）：`rec[i]=rec[i]×0.75f+buf[i]×0.25f`（各自 mulss
    /// 先行、addss 合成，两步 f32）。
    ///
    /// 病态输入（截断后 `n<2`，仅 ASL≤0/非有限 len 可达）：引擎侧**无守卫**——`n==1` 入无界环
    /// 越界写推进（V1–V3）、`n≤0` 入崩溃域（V4/V5），无 `None` 等价物（E9c；FHRES-EV §A／emu
    /// V0–V5）⇒ 产品不写猜测分支——①已推进，②③不动、脏位保持、返 `false`（消费注记二口径延续）。
    /// `Duration`(+0x44) 无逐帧消费（EV3 A 节复核），本函数零触碰。
    fn advance_record(
        rec: &mut LightningRecord,
        rng: &mut TableRng,
        blend_buffer: &mut Vec<[f32; 3]>,
        dt: f32,
    ) -> bool {
        // ① fmod 相位（0x6f87b3c2 ucomiss/la/test 0x44/jnp；清 0 支 vs fmod 支）
        if rec.tex_coord_scale == 0.0 {
            rec.uv_phase = 0.0;
        } else {
            let sum = dt + rec.uv_phase;
            rec.uv_phase = (f64::from(sum) % f64::from(rec.tex_coord_scale)) as f32;
        }
        // ② 脏位门（0x6f87b3fc cmp [esi+0x48],0; je 0x6f87b55f）
        if rec.dirty {
            let Some(pts) = Self::geometry_core(rec, rng) else {
                return false; // 病态输入：引擎无守卫入崩溃域（E9c V1–V5），余段不动（脏位保持）
            };
            let n = pts.len();
            rec.points = pts;
            // UV/索引装配（0x6f87b411..b554；缓存键 0x6f87b442 cmp 2n,[esi+0x68]）
            if 2 * n != rec.uv.len() {
                let inv = 1.0f32 / ((2 * n - 2) as f32);
                let mut uv = vec![[0.0f32; 2]; 2 * n];
                for k in 0..n {
                    let edx = 2 * k;
                    let u = (edx as f32) * inv;
                    uv[edx] = [u, 0.0];
                    uv[edx + 1] = [u, 1.0];
                }
                // 尾段常量覆写 4 对（0x6f87b4ee v=0.5f / 0x6f87b51d u=1.0f）
                uv[0] = [0.0, 0.5];
                uv[1] = [0.0, 0.5];
                uv[2 * n - 2] = [1.0, 0.5];
                uv[2 * n - 1] = [1.0, 0.5];
                rec.uv = uv;
                rec.index_words = (0..(2 * n) as u16).collect();
                // +0x58 12B 元素 resize 零填充；本帧体不写值（emu U.vecB-zero）
                rec.verts_b = vec![[0.0f32; 3]; 2 * n];
            }
            rec.dirty = false; // 0x6f87b558 mov [esi+0x48],0（两路汇合清脏）
        }
        // ③ 每帧无条件（0x6f87b55f..b638）：缓冲惰初始化门（产品首用即分配；
        // E13l 勘正＝清零站 0x6f87b589 在一次性支内、门置位后永不再执行）→
        // 二次生成（0x6f87b5a1 push 0x6fbf16a8；同 RNG 流）→ 抖动混合环
        // （0x6f87b5d0 读 [0x6fbf16b0] 容器数据指针＝buf；rec 点×0.75f
        // [0x6f9654a0]＋buf×0.25f [0x6f9517a0]，12B/段步进）
        let Some(buf_pts) = Self::geometry_core(rec, rng) else {
            return false; // 病态输入：同②不猜分支（引擎侧同入崩溃域，E9c；净帧点数恒≥2，实际不可达）
        };
        *blend_buffer = buf_pts;
        let n = rec.points.len();
        // 混合环 i=1..n−1（点 0 锚定不抖）：各自 mulss 先行、addss 合成，两步 f32
        for i in 1..n {
            let p = rec.points[i];
            let b = blend_buffer[i];
            rec.points[i] = [
                p[0] * 0.75 + b[0] * 0.25,
                p[1] * 0.75 + b[1] * 0.25,
                p[2] * 0.75 + b[2] * 0.25,
            ];
        }
        true
    }
}
