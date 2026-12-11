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
//! ＋E13ad/E13ae/E13af/E13aj 消费注记（SPLAT-STRIP-EV7 §A–§C/§G，第 70 轮 W7 纯消费窗）：
//!   E13ad 共享前驱体＋安装体全形〔[`FN_INSTALL_SLOT_SHARED_PRED`]＝按记录 id 的**索引色
//!   衰减/夹取更新体**（93B；slot38 语义定谳）＋安装协议三参 (ecx=记录索引, edx=回调体/
//!   NULL, 栈=父对象 this)→getter→[`FN_ASSEMBLE_INDEXED`] {+0x88,+0x84} 双域〕；
//!   E13ae CAgentBaseAbs+0x54 字段定性＝**引用计数对象指针**（setter [`FN_CA_UNIT_PTR_SETTER`]
//!   `inc [obj+4]` 后写；构造清零 [`ST_CA_CTOR_ZERO_54`]；写入口 vt+0x30 slot12 thunk；
//!   唯一读方＝vt+0x20 slot8 13 键白名单转发器 `call [vt+0x18]` 槽6；同偏移异类 bit1 旗
//!   setter 隔离＝泛型偏移不可跨类统一）；E13af 快路后半段三体站序（[`FN_CB_ENDPOINT_HELPER_A`]
//!   200B 十站＋[`FN_CB_TIMEBASE_BODY`] 160B +0x234 xor 0x80000000 符号位＋三变换体
//!   [`FN_CB_XFORM1_BODY`]/[`FN_CB_XFORM2_BODY`]/[`FN_CB_ATTACH_BODY`］＋运行期未证四点
//!   UNPROVEN 声明）；E13aj 型签记法勘正＝4CC **'u3w+'**（EV6 'u3sw+' 五字符记法笔误，
//!   [`TAG_UNIT_TYPE_SIGNATURE`] LE `75 33 77 2b`）；`e0313t-splatstrip-ev7-static.txt`
//!   211/211，sha256 `14e13b11…0a55bb`）。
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
/// slot7）→`FUN_6f667470`（`mov eax,0x2b773375; ret`＝**'u3w+'** 型签〔E13aj/EV7 §G
/// 记法勘正＝4CC，非 'u3sw+' 五字符〕）比对／
/// `test [edi+0x5c],0x100` cmovne 0→**返 edi＝CUnit**（[unit+0x5c]&0x100 旗门＝E-0250
/// 行37 0xd0004 门同域）。
pub const FN_CB_UNIT_VALIDITY_GATE: u32 = 0x6f66_7a80;
/// 类标签 dword：`'lga+'`＝0x2b61676c（[`FN_CB_UNIT_VALIDITY_GATE`] 比对站 0x6f667a98）／
/// `'aga+'`＝0x2b616761（CAgentBaseAbs 第二标签）。
pub const TAG_CLASS_AGENT_BASE: u32 = 0x2b61_676c;
pub const TAG_CLASS_AGENT_BASE_ALT: u32 = 0x2b61_6761;
/// 型签 4CC **'u3w+'**＝0x2b773375（unit slot7 getter 恒返；全 .text 恰三站＝
/// {0x6f667470/0x66adb0 双 getter＋0x6f67693d}）。
/// **E13aj/EV7 §G 记法勘正**：EV6 §B 记法 `'u3sw+'`（五字符）＝**笔误（多插 s）**——
/// 全文件 `'u3w+'` 字节串恰 3 处、`'u3sw+'` **零处**；imm32 机械解码
/// 0x2b773375→LE `75 33 77 2b`＝`b"u3w+"`（4 字节，第 3 字符 `w` 无 `s`）；
/// 与 `'lga+'`(0x2b61676c)/`'aga+'`(0x2b616761) 同族 4CC 记法一致。
/// CUnit 槽7 型签的类名字义不在此推断（E-0250 在档口径不变）。
pub const TAG_UNIT_TYPE_SIGNATURE: u32 = 0x2b77_3375;
/// 型签 4CC LE 字节序（`TAG_UNIT_TYPE_SIGNATURE.to_le_bytes()`）＝`b"u3w+"`。
pub const TAG_UNIT_TYPE_SIGNATURE_BYTES: [u8; 4] = [0x75, 0x33, 0x77, 0x2b];
/// 同族 4CC LE 字节序：`'lga+'`／`'aga+'`（机械换字对拍锚）。
pub const TAG_CLASS_AGENT_BASE_BYTES: [u8; 4] = [0x6c, 0x67, 0x61, 0x2b];
pub const TAG_CLASS_AGENT_BASE_ALT_BYTES: [u8; 4] = [0x61, 0x67, 0x61, 0x2b];
/// 型签 imm32 全文件三站（EV7 §7.1 双通道普查：`'u3w+'` 3 处全 .text／`'u3sw+'` 0 处；
/// 同族普查计数＝`'lga+'` 881 站／`'aga+'` 19 站）。
pub const U3W4_IMM_STATIONS: [u32; 3] = [0x6f66_7471, 0x6f66_adb1, 0x6f67_693d];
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
        role: "slot7＝'u3w+' 型签 getter（[TAG_UNIT_TYPE_SIGNATURE]；E13aj 4CC 记法勘正）",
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
/// `+0x54` 字段定性（**E13ae/EV7 §B**）：**引用计数对象指针（不是裸句柄）**——
/// setter [`FN_CA_UNIT_PTR_SETTER`] 对非零实参先 `inc [eax+4]`（TRefCnt 引用计数递增）
/// 再写 `[ecx+0x54]`；零则直存 0。写入口＝**vt+0x30 slot12 thunk**（[`FN_CA_SLOT12_THUNK_JMP`]
/// E9 尾跳→[`FN_CA_SLOT12_THUNK_BODY`] 21B）；唯一读方＝**vt+0x20 slot8 标签白名单
/// 转发器** [`FN_CA_SLOT8_FORWARDER`]（150B，13 键比较树命中→读 +0x54→`call [vt+0x18]`
/// 槽6 转发＝E-0267 §4 在档面复核）。**跨类勿统一**：`+0x54` 是泛型偏移——同偏移异类
/// `FUN_6f046410`／`FUN_6f046430`＝另一位域的 bit1 低位旗 setter（or/and 2），属另一类族，
/// 不可按 +0x54 统一语义。槽6 接收方类名（E-0267 记 CTriggerRegion）＝跨档归属沿留
/// （EV7 §H2，不重证）。
pub const CA_FIELD_UNIT_PTR: u32 = 0x54;
// E13ae 引用计数指针 setter 族逐站（SPLAT-STRIP-EV7 §2 摘要钉值机械引用）。
/// +0x54 setter `FUN_6f03aa50`（24B [0x6f03aa50,0x6f03aa68)）：test a1→非零走
/// `inc [eax+4]` 引用计数递增→写 `[ecx+0x54]`；零则直存 0→`ret 4`。
pub const FN_CA_UNIT_PTR_SETTER: u32 = 0x6f03_aa50;
/// `test eax,eax` 站 `0x6f03aa56`（[85c0]）。
pub const ST_CA_UNIT_PTR_TEST: u32 = 0x6f03_aa56;
/// 引用计数递增站 `0x6f03aa61`（[ff4004] `inc [eax+4]`＝TRefCnt +1）。
pub const ST_CA_UNIT_PTR_INC_REFCNT: u32 = 0x6f03_aa61;
/// 零直存站 `0x6f03aa5a`（[894154] `mov [ecx+0x54],eax`＝eax=0 支）。
pub const ST_CA_UNIT_PTR_ZERO_WRITE: u32 = 0x6f03_aa5a;
/// 非零写站 `0x6f03aa64`（[894154] 同码＝inc 后写）。
pub const ST_CA_UNIT_PTR_SET: u32 = 0x6f03_aa64;
/// 基构造清零站 `0x6f039d91`（`c7465400000000` `mov [esi+0x54],0`∈基构造 FUN_6f039d40）。
pub const ST_CA_CTOR_ZERO_54: u32 = 0x6f03_9d91;
/// 基构造 `FUN_6f039d40`（CAgentBaseAbs 构造域；CRlAgent 基 vftable 0x6f952834）。
pub const FN_CA_BASE_CTOR: u32 = 0x6f03_9d40;
/// 基 CRlAgent vftable（EV7 §2.1 活档直读；CAgentBaseAbs 6 层继承链首层）。
pub const VT_CRLAGENT_BASE: u32 = 0x6f95_2834;
/// vt+0x30（slot12）槽位＝写入口。槽值 `0x6f03a8b0`＝E9 尾跳 trampoline
/// （[e9dbfaffff]→0x6f03a390）。
pub const CA_SLOT12_OFFSET: u32 = 0x30;
pub const FN_CA_SLOT12_THUNK_JMP: u32 = 0x6f03_a8b0;
/// 槽12 thunk 体 `FUN_6f03a390`（21B）：`mov ecx,[esi+0x10]`（标签域）→
/// `call FUN_6f02f1e0`（经 TLS 管理器 +0x70 对象 vt 首槽解析）→push eax→
/// `call FUN_6f03aa50`（setter）→ret。
pub const FN_CA_SLOT12_THUNK_BODY: u32 = 0x6f03_a390;
/// 标签域读站 `0x6f03a393`（[8b4e10]）。
pub const ST_CA_SLOT12_TAG_READ: u32 = 0x6f03_a393;
/// 解析调用站 `0x6f03a396`（[e8454effff] rel32 −0xb1bb→FUN_6f02f1e0）。
pub const ST_CA_SLOT12_LOOKUP: u32 = 0x6f03_a396;
/// setter 调用站 `0x6f03a39e`（[e8ad060000] rel32 +0x6ad→FUN_6f03aa50）。
pub const ST_CA_SLOT12_SETTER_CALL: u32 = 0x6f03_a39e;
/// vt+0x20（slot8）槽位＝唯一读方。转发器体 `FUN_6f03a3b0`（150B）。
pub const CA_SLOT8_OFFSET: u32 = 0x20;
pub const FN_CA_SLOT8_FORWARDER: u32 = 0x6f03_a3b0;
/// 记录键读站 `0x6f03a3b7`（[8b5608] `mov edx,[esi+8]`）。
pub const ST_CA_F8_KEY_READ: u32 = 0x6f03_a3b7;
/// +0x54 读站 `0x6f03a433`（[8b4954] `mov ecx,[ecx+0x54]`）。
pub const ST_CA_F8_PTR_READ: u32 = 0x6f03_a433;
/// 槽6 转发站 `0x6f03a43e`（[ff5018] `call [eax+0x18]`＝vt+0x18 slot6）。
pub const ST_CA_F8_FORWARD_CALL: u32 = 0x6f03_a43e;
/// 槽6 转发槽偏移（vt+0x18；E-0267 §4 槽6 路由体 0x6f042c20 在档）。
pub const CA_SLOT6_FORWARD_OFFSET: u32 = 0x18;
/// +0x54 写方 E8 全谱恰 4 站（EV7 §2.6）：三站同族引用计数指针写站（写各自对象
/// +0x54）＋[`ST_CA_SLOT12_SETTER_CALL`]（本域槽12 thunk）。
pub const CA_UNIT_PTR_E8_WRITERS: [u32; 4] = [0x6f02_f02c, 0x6f02_f142, 0x6f03_081e, 0x6f03_a39e];
/// 同偏移异类隔离登记（防误并）：`FUN_6f046410` 直式／`FUN_6f046430` 经双表解析式
/// ＝`or [x+0x54],2`／`and [x+0x54],~2` bit1 低位旗 setter，属另一类族——泛型偏移
/// 不可跨类统一语义。
pub const FN_FLAG54_OR2_DIRECT: u32 = 0x6f04_6410;
pub const FN_FLAG54_OR2_TABLE: u32 = 0x6f04_6430;
pub const ST_FLAG54_OR: u32 = 0x6f04_6419;
pub const ST_FLAG54_AND: u32 = 0x6f04_6421;
pub const ST_FLAG54_OR2_TABLED: u32 = 0x6f04_6446;
pub const ST_FLAG54_AND2_TABLED: u32 = 0x6f04_644e;
/// body1 端点派发槽（`mov edx,[edi]; call [edx+0x7c]`(ecx=ctx, 栈 src/&start/dst/&end)
/// ＝ctx 多态端点计算派发站 0x6f6b7376）与插值快路体 [`FN_CB_ENDPOINT_HELPER_A`]
/// （200B，单位插值渲染位置快路：全局时查→[0x6fbb81d4/0x6fbb81d8]→[unit vt+0xb8]
/// 位置提供者→[provider vt+0x1c]→变换链→12B 出参）。
pub const CB_CTX_ENDPOINT_DISPATCH_SLOT: u32 = 0x7c;
pub const ST_CB_CTX_ENDPOINT_DISPATCH: u32 = 0x6f6b_7376;

// ── E13af 快路后半段变换链（SPLAT-STRIP-EV7 §3 站序表＋运行期未证四点；登记面，
//    产品 transform＝显式 resolver 注入口径非引擎复刻不变；三变换体数值仅静态转录） ──

/// 快路体 `FUN_6f66edb0`（200B [0x6f66edb0,0x6f66ee78)）**静态已证站序十站**
/// （EV7 §3.1 逐 pin）：time→g1→b8（slot46 位置提供者）→prov（slot7 型签）→
/// xform→bind→attach→软加 z/y/x 三站→12B 出参＝单位插值渲染位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CbFastPathStation {
    /// 站址。
    pub station: u32,
    /// 字节钉（摘要 §3.1 `[pin]` 原值）。
    pub bytes: &'static str,
    /// 站语义。
    pub role: &'static str,
}

/// 快路十站序（`time` 调 [`FN_CB_TIMEBASE_BODY`]；`xform`→[`FN_CB_XFORM1_BODY`]／
/// `bind`→[`FN_CB_XFORM2_BODY`]／`attach`→[`FN_CB_ATTACH_BODY`]；三次软加＝
/// [`FN_CB_SOFTADD`] 逐轴 z/y/x）。
pub const CB_FASTPATH_STATIONS: [CbFastPathStation; 10] = [
    CbFastPathStation {
        station: 0x6f66_edbf,
        bytes: "e84cffffff",
        role: "call FUN_6f66ed10（时间/朝向基，rel32 −0xb4）",
    },
    CbFastPathStation {
        station: 0x6f66_edc4,
        bytes: "a1d481bb6f",
        role: "装本地向量 [0x6fbb81d4]（三全局捏合之一；静态 None＝未初始化尾部）",
    },
    CbFastPathStation {
        station: 0x6f66_eddb,
        bytes: "ff90b8000000",
        role: "call [ctx vt+0xb8]＝CUnit slot46 位置提供者",
    },
    CbFastPathStation {
        station: 0x6f66_ede9,
        bytes: "ff521c",
        role: "call [provider vt+0x1c]＝slot7 型签",
    },
    CbFastPathStation {
        station: 0x6f66_edf8,
        bytes: "e8f3382100",
        role: "call FUN_6f8826f0（第一变换体，rel32 +0x2138f3）",
    },
    CbFastPathStation {
        station: 0x6f66_ee07,
        bytes: "e82407e7ff",
        role: "call FUN_6f4df530（第二变换体＝矩阵合成，rel32 −0x18f8dc）",
    },
    CbFastPathStation {
        station: 0x6f66_ee27,
        bytes: "e8b4adffff",
        role: "call FUN_6f669be0（附着点体，rel32 −0x524c）",
    },
    CbFastPathStation {
        station: 0x6f66_ee38,
        bytes: "e8933b9eff",
        role: "软加 z（FUN_6f0529d0，rel32 −0x61c46d）",
    },
    CbFastPathStation {
        station: 0x6f66_ee49,
        bytes: "e8823b9eff",
        role: "软加 y",
    },
    CbFastPathStation {
        station: 0x6f66_ee59,
        bytes: "e8723b9eff",
        role: "软加 x",
    },
];
/// 时间/朝向基体 `FUN_6f66ed10`（160B [0x6f66ed10,0x6f66edb0)）：读 `[ctx+0x230]/
/// +0x234/+0x238/+0x23c` 四 dword（其中 **+0x234 经 `xor 0x80000000` 符号位翻转**
/// 后作第二分量）→ FUN_6f61be20/FUN_6f46f440（朝向/帧选择链）→ 三 float 写出参。
pub const FN_CB_TIMEBASE_BODY: u32 = 0x6f66_ed10;
/// 四域读站（EV7 §3.2 逐 pin）。
pub const ST_CB_TQ_230: u32 = 0x6f66_ed20;
pub const ST_CB_TQ_234: u32 = 0x6f66_ed26;
pub const ST_CB_TQ_238: u32 = 0x6f66_ed38;
pub const ST_CB_TQ_23C: u32 = 0x6f66_ed43;
/// 符号位翻转站 `0x6f66ed2c`（[3500000080] `xor eax,0x80000000`）。
pub const ST_CB_TQ_XOR_SIGN: u32 = 0x6f66_ed2c;
/// 时间基体朝向/帧选择链两 callee（业务名＝EV7 §H4 沿留，登记不越证）。
pub const FN_CB_TIMEBASE_CALL_A: u32 = 0x6f61_be20;
pub const FN_CB_TIMEBASE_CALL_B: u32 = 0x6f46_f440;
/// 快路三全局捏合址（EV7 §3.7：`.data` 未初始化尾部＝**静态 None**；全 .text 零条
/// 直接写指令＝初值只可能来自装载器/bootstrap 或 .data 初值映射＝运行期沿留）。
pub const ADDR_CB_FASTPATH_G1: u32 = 0x6fbb_81d4;
pub const ADDR_CB_FASTPATH_G2: u32 = 0x6fbb_81d8;
/// 第一变换体 `FUN_6f8826f0`（分支站 `cmp [ebp+0xc],0`；第 3 栈参==0 时）：
/// `call 0x6f773db0`（向量取负）→`call FUN_6f054150`（四元数旋转）→FUN_6f0527e0
/// 五连（矩阵列装配）→出 3×3 旋转阵。
pub const FN_CB_XFORM1_BODY: u32 = 0x6f88_26f0;
pub const ST_CB_XF1_BRANCH: u32 = 0x6f88_26f9;
pub const ST_CB_XF1_JNE: u32 = 0x6f88_2719;
pub const FN_CB_XFORM1_NEGATE: u32 = 0x6f77_3db0;
pub const ST_CB_XF1_NEG_CALL: u32 = 0x6f88_271e;
pub const FN_CB_XFORM1_QUAT: u32 = 0x6f05_4150;
pub const ST_CB_XF1_QUAT_CALL: u32 = 0x6f88_2732;
/// 第二变换体 `FUN_6f4df530`（矩阵合成）：依次读 0x20/0x14/0x08/0x1c/0x10/0x04/
/// 0x18/0x0c 八域→逐对 [`FN_CB_MATRIX_COL_ASSEMBLE`]→[`FN_CB_SOFTADD`] 两两软加→
/// 8×3 阵装配（旋转×平移复合）。
pub const FN_CB_XFORM2_BODY: u32 = 0x6f4d_f530;
pub const ST_CB_BD_ROW1: u32 = 0x6f4d_f599;
pub const ST_CB_BD_ROW2: u32 = 0x6f4d_f5c8;
/// 矩阵列装配原语 `FUN_6f0527e0`（逐对装配；EV7 §3.3/§3.4 站序 callee）。
pub const FN_CB_MATRIX_COL_ASSEMBLE: u32 = 0x6f05_27e0;
/// 软加原语 `FUN_6f0529d0`（快路三站＋第二变换体两两软加共用）。
pub const FN_CB_SOFTADD: u32 = 0x6f05_29d0;
/// 附着点体 `FUN_6f669be0`（186B [..,0x6f669c9a)）：`call [ctx vt+0xb8]`→
/// [`FN_CB_ENDPOINT_HELPER_B`]（附着点默认体）→三 float 写 [esi..+8]→若第三参非零：
/// `call [ctx vt+0xe4]`（slot57 速度）→`fstp [esi+8]`（x87 出参存 z）→
/// `test [ctx+0x20],0x1000`→三轴软加世界偏移常量。
pub const FN_CB_ATTACH_BODY: u32 = 0x6f66_9be0;
pub const ST_CB_AT_B8: u32 = 0x6f66_9bf1;
pub const ST_CB_AT_DEFAULT_CALL: u32 = 0x6f66_9bf9;
/// 速度域读站 `0x6f669c33`（[8b80e4000000] `mov eax,[eax+0xe4]`＝CUnit slot57）。
pub const ST_CB_AT_SPEED_READ: u32 = 0x6f66_9c33;
pub const ST_CB_AT_SPEED_CALL: u32 = 0x6f66_9c48;
/// x87 z 出参站 `0x6f669c4a`（[d95e08] `fstp [esi+8]`）。
pub const ST_CB_AT_FSTP_Z: u32 = 0x6f66_9c4a;
/// 世界偏移旗门站 `0x6f669c4d`（[f7472000100000] `test [ecx+0x20],0x1000`）。
pub const ST_CB_AT_FLAG_TEST: u32 = 0x6f66_9c4d;
/// 世界偏移常量三址（EV7 §3.5 三轴软加 0x6f0529d0 实参域）。
pub const ADDR_CB_WORLD_OFFSET_XYZ: (u32, u32, u32) = (0x6fbe_c4c0, 0x6fbe_c4c4, 0x6fbe_c4c8);
/// 附着点默认体 `FUN_6f03b720`（40B）：清 [esi+0..8]→call FUN_6f03d790（位置提供者
/// 链）→ret 4（＝[`FN_CB_ENDPOINT_HELPER_B`] 同体，EV7 §3.6 复核）。
pub const FN_CB_ATTACH_DEFAULT_BODY: u32 = 0x6f03_b720;
pub const ST_CB_AP_ZERO: u32 = 0x6f03_b728;
pub const ST_CB_AP_CALL: u32 = 0x6f03_b73c;

/// **E13af 运行期未证边界四点（UNPROVEN 显式声明，不越证）**（EV7 §3.7）：
/// ① [`ADDR_CB_FASTPATH_G1`]/[`ADDR_CB_FASTPATH_G2`] 静态初值不可读（`.data` 虚拟
/// 大小 0xa163c > 原始 0x5f000，两址落未初始化尾部）；② 全 .text 对两全局**零条直接
/// 写指令**；③ [`FN_UNIT_POSITION_PROVIDER`] `lea eax,[ecx+0x164]` 返回成员地址，
/// 运行期取值未证；④ 三变换体（[`FN_CB_XFORM1_BODY`]/[`FN_CB_XFORM2_BODY`]/
/// [`FN_CB_ATTACH_BODY`]）的数值正确性仅静态转录，运行期行为未证。
pub const CB_FASTPATH_UNPROVEN_NOTES: [&str; 4] = [
    "[0x6fbb81d4]/[0x6fbb81d8] 静态初值不可读（.data 未初始化尾部＝运行期装载/零初始化值）",
    "全 .text 对两全局零条直接写指令（初值只可能来自装载器/bootstrap 或 .data 初值映射）",
    "FUN_6f668da0（槽46 位置提供者）lea eax,[ecx+0x164] 返回成员地址，运行期取值未证",
    "四元数/矩阵三体（6f8826f0/6f4df530/6f669be0）数值正确性仅静态转录，运行期行为未证",
];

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
/// 安装协议（EV6 §C 壳视角＋**E13ad/EV7 §1.3 安装体定谳**）：宿主壳 `mov ecx,[this+off]`
/// →`cmp −1` 缺省门→`call FUN_6f76f5a0`；安装体实参协议＝**(ecx=记录索引, edx=回调体/
/// NULL, 栈=父对象 this)**（栈参机械推导：push 序 [父this]→[edx]→[ecx]→callee 视角
/// [ebp+8]=最后 push 的 ecx＝记录索引、[ebp+0xc]=edx＝回调、[ebp+0x10]=父 this＝ctx，
/// 与 [`FN_ASSEMBLE_INDEXED`] `mov esi,[ebp+0x10]` 转录对合）；off∈{0x78,0xb4,0xa0}＝
/// 父对象目标句柄域；壳零 E8 caller＝**壳本身是父类 vt 槽体**（不是调用面）；
/// 装配体写 {+0x88=ctx,+0x84=callback} 双域。
pub const PANEL_INSTALL_OFFSETS: [u32; 3] = [0x78, 0xb4, 0xa0];
/// 八表 body 槽共享前驱 `0x6f6b2b50`（**E13ad/EV7 §A slot38 语义定谳＝按记录 id 的
/// 索引色衰减/夹取更新体**，93B 实体 [0x6f6b2b50,0x6f6b2bad)＝八族 vt+0x98 slot38）；
/// EV6 §G1「体未转录/撤销基座推定」销案。载体形态＝纯 vtable 槽体（E8/E9 直接调用
/// **零站**；dword 引用恰 9 站全 .rdata＝CRope@@ 基表 0x6f9b618c+0x98＋八族主表 +0x98，
/// 见 [`SHARED_PRED_DWORD_REFS`]；逐站见 [`SHARED_PRED_STATIONS`]）。
pub const FN_INSTALL_SLOT_SHARED_PRED: u32 = 0x6f6b_2b50;

// ── E13ad 共享前驱体＋安装体全形（SPLAT-STRIP-EV7 §A 摘要钉值机械引用；登记面） ──

/// 共享前驱体逐站行（EV7 §1.1 逐 pin；体尾 0x6f6b2bac `c3`，0x6f6b2bad..af int3 填充）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SharedPredStation {
    /// 站址。
    pub station: u32,
    /// 字节钉（摘要 §1.1 `[pin]` 原值）。
    pub bytes: &'static str,
    /// 站语义。
    pub role: &'static str,
}

/// 共享前驱体（slot38）逐站：取 id→−1 门→settle→取字节量→负差夹零→sister 壳回写。
pub const SHARED_PRED_STATIONS: [SharedPredStation; 11] = [
    SharedPredStation {
        station: 0x6f6b_2b5a,
        bytes: "ff9088000000",
        role: "call [vt+0x88]＝slot34 取记录 id",
    },
    SharedPredStation {
        station: 0x6f6b_2b62,
        bytes: "83ffff",
        role: "cmp edi,-1 缺省门（id 无效直接出）",
    },
    SharedPredStation {
        station: 0x6f6b_2b67,
        bytes: "8d55fc",
        role: "lea edx,[ebp-4]（局部槽出参）",
    },
    SharedPredStation {
        station: 0x6f6b_2b6a,
        bytes: "c745fc00000000",
        role: "mov [ebp-4],0（出参预置）",
    },
    SharedPredStation {
        station: 0x6f6b_2b73,
        bytes: "e868b30b00",
        role: "call FUN_6f76dee0（settle 站，rel32 +0xbb368）",
    },
    SharedPredStation {
        station: 0x6f6b_2b7c,
        bytes: "8b8094000000",
        role: "mov eax,[vt+0x94]＝slot37",
    },
    SharedPredStation {
        station: 0x6f6b_2b82,
        bytes: "ffd0",
        role: "call eax（取字节量）",
    },
    SharedPredStation {
        station: 0x6f6b_2b8b,
        bytes: "2bc8",
        role: "sub ecx,eax（现值字节−slot37 返量）",
    },
    SharedPredStation {
        station: 0x6f6b_2b92,
        bytes: "0f48c8",
        role: "cmovs ecx,eax＝负差夹零",
    },
    SharedPredStation {
        station: 0x6f6b_2b95,
        bytes: "884dff",
        role: "mov [ebp-1],cl（夹取后字节）",
    },
    SharedPredStation {
        station: 0x6f6b_2ba2,
        bytes: "e8d9c90b00",
        role: "call FUN_6f76f580（sister 壳回写，rel32 +0xbc9d9）",
    },
];
/// 共享前驱体 settle 体 `FUN_6f76dee0`（记录取色链；实参 (id, &localslot)）。
pub const FN_SHARED_PRED_SETTLE: u32 = 0x6f76_dee0;
/// 共享前驱体 dword 引用九站全 .rdata（EV7 §1.2：E8/E9 直接调用零站＝纯槽体；
/// 首站＝CRope@@ 基表 0x6f9b618c+0x98，余八站＝八族主表 +0x98）。
pub const SHARED_PRED_DWORD_REFS: [u32; 9] = [
    0x6f9b_6224,
    0x6f9c_9260,
    0x6f9e_3424,
    0x6fa2_03c0,
    0x6fa3_0ef0,
    0x6fa3_c0cc,
    0x6fa3_f168,
    0x6fa3_f250,
    0x6fa5_0a44,
];
/// CRope@@ 基 vtable（共享前驱体 dword 引用首站所指；0x6f9b6224=基表+0x98）。
pub const VT_CROPE_BASE: u32 = 0x6f9b_618c;
/// 安装体 `FUN_6f76f5a0`（24B [0x6f76f5a0,0x6f76f5b8)，ret 4）**全调用形**：
/// `push [ebp+8]`（父 this→第三栈参）→`push edx`（回调体/NULL）→`push ecx`（记录索引）
/// →`call [`[`FN_LIGHTNING_MGR_GETTER`]`]`（TLS 单例管理器 getter）→`mov ecx,eax`→
/// `call [`[`FN_ASSEMBLE_INDEXED`]`]`（索引式装配体）→`ret 4`。
/// **实参协议＝(ecx=记录索引, edx=回调体/NULL, 栈=父对象 this)**（EV7 §1.3 定谳；
/// EV6 §C 壳视角「ecx=目标句柄 [this+off]」为宿主壳层读法，两读法对合＝字段值即
/// 记录索引）。
pub const FN_INSTALL_SLOT_BODY: u32 = 0x6f76_f5a0;
/// 安装体逐站（EV7 §1.3 逐 pin）。
pub const ST_INSTALL_BODY_PUSH_CTX: u32 = 0x6f76_f5a3;
pub const ST_INSTALL_BODY_PUSH_EDX: u32 = 0x6f76_f5a6;
pub const ST_INSTALL_BODY_PUSH_ECX: u32 = 0x6f76_f5a7;
pub const ST_INSTALL_BODY_GETTER_CALL: u32 = 0x6f76_f5a8;
pub const ST_INSTALL_BODY_MOVECX: u32 = 0x6f76_f5ad;
pub const ST_INSTALL_BODY_ASM_CALL: u32 = 0x6f76_f5af;
pub const ST_INSTALL_BODY_RET: u32 = 0x6f76_f5b5;
/// TLS 单例常量体 `FUN_6f770f50`（6B `mov eax,0x6fbee150; ret`）＋单例址。
pub const FN_TLS_SINGLETON_CONST: u32 = 0x6f77_0f50;
pub const ADDR_TLS_MANAGER_SINGLETON: u32 = 0x6fbee_150;
/// 管理器惰建 ctor `FUN_6f879fa0`（逐 dword 清零 [ecx+0x00..+0x2c]＝12 dword；
/// 分配 0x30 站 0x6f120628、'new' 标签 0x6f952094）。
pub const FN_MANAGER_LAZY_CTOR: u32 = 0x6f87_9fa0;
/// 索引式装配体 `FUN_6f87b200`（36B，ret 0xc＝3 栈参）逐站（EV7 §1.5）：
/// `mov esi,[ebp+0x10]`（ctx＝父 this）→`mov eax,[ecx+eax*4]`（索引取记录，基址
/// [ecx+8]→表）→**`mov [eax+0x88],esi`**（回调 ctx）＋**`mov [eax+0x84],edx`**
/// （回调体）→`ret 0xc`。装配体双域句＝{+0x88=ctx,+0x84=callback}（与条带提交体
/// 分派站读域对合＝`render::lightning_strip` `ST_CTX_LOAD`/`ST_CALLBACK_LOAD`）。
pub const ST_ASM200_CTX_LOAD: u32 = 0x6f87_b20d;
/// 索引式 Color setter `FUN_6f87b1e0`（22B，ret 8）写站 `0x6f87b1ef`
/// （`mov [ecx+0x38],eax`＝记录 +0x38 色域写＝[`FN_COLOR_SETTER_INDEXED`] 复核）。
pub const ST_COLOR_SETTER_INDEXED_WRITE: u32 = 0x6f87_b1ef;
/// sister 壳 `FUN_6f76f580` E8 全谱恰 2 站（EV7 §1.6）：0x6f1f5e76（他域）＋
/// **0x6f6b2ba2＝共享前驱体末站**（本域；壳体 [0x6f76f580,0x6f76f59c) 28B）。
pub const SISTER_SHELL_E8_CALLERS: [u32; 2] = [0x6f1f_5e76, 0x6f6b_2ba2];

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
    /// 装配体 FUN_6f87b200 站 `0x6f87b213`／FUN_6f87b230 站 `0x6f87b241` 写面；
    /// **E13ad/EV7 §1.5 双域句**＝索引式装配体写 {`+0x88`=ctx＝父对象 this（安装体
    /// 第三栈参）,`+0x84`=callback＝安装体 edx 参}，索引取自安装体 ecx 参（记录索引，
    /// 按 [mgr+8] 表取记录）＝[`FN_INSTALL_SLOT_BODY`] 三参协议落点）。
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
