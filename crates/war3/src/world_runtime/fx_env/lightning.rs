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
//! ＋E13an/E13ao/E13ap/E13aq 消费注记（SPLAT-STRIP-EV8 §6–§9，第 73 轮 W9 纯消费窗；
//!   `lightning_strip.rs` 另载 E13ak/E13al/E13am/E13ar）：E13an 回调族生命周期闭环
//!   五句〔启动 s41→注册族码 0xd01d2/0xd01d3→分派 s3→取消 s13→结束 X〕＝
//!   [`resolver::FAMILY_LIFECYCLE_NOTES`]；E13ao 镜像对四句〔s14/15 内嵌子对象布局／
//!   s17 转储组成 IRRIIFFFII／s18/19 存档序列化镜像／版本门 6000〕＝
//!   [`resolver::FAMILY_MIRROR_NOTES`]；E13ap 对象域四句〔IG 三槽语义／八族构造链
//!   A/B 形＋ctor·分配器静态实例表／CRope 构造体 283B 字段初值〕＝
//!   [`resolver::FAMILY_OBJECT_DOMAIN_NOTES`]；E13aq 零浮点常量收窄＝DAT_6fbb81d4/
//!   81d8 **装载初值 0.0f（PE 零填充）·全 .text 只读三通道**（[`CB_FASTPATH_UNPROVEN_NOTES`]
//!   ①②改写＋快路站 role 同步）；`e0313u-splatstrip-ev8-static.txt` 255/255，sha256
//!   `61baba95…0952e8`）。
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

// ── 子模块注记：闪电管理器按证据面分文件承载（2026-12-11 第三轮拆分班补刀）——
// anchors（E13k/E13l 锚键：颜色/噪声/宽度 setter 族/回调体界/RTTI 标签/快路站表）、
// callbacks（时间/朝向基体与变换/挂接 CB 站表）、resolver（16 宿主→八族 RTTI 全表与共享谓词站）、
// data（LightningDataTable SLK 装载与 LightningRecord 记录）、manager（LightningManager 运行期）；
// 对外路径经 glob 再导出零变更 ──
mod anchors;
mod callbacks;
mod data;
mod manager;
mod resolver;

pub use anchors::*;
pub use callbacks::*;
pub use data::*;
pub use manager::*;
pub use resolver::*;
