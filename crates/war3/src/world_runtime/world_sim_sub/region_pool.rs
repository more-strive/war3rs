//! 区域条目池与槽容器族（E-0231 增补（WSIM-EV6 R234）§WS21 六体转录消费＋
//! §WS24 请求面挂接对合；对局台账 R236 WSIM-W4 纯消费写码窗 2026-12-11——
//! 零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//! §WS25 池内层闭环消费（WSIM-EV7 R237；对局台账 R238 WSIM-W5）——池内层
//! 登记面正文＝[`super::region_pool_inner`]（构造体正名／池取简形孤儿体／
//! 分配器在档 join／[CIpse+0x234] getter 读方族／CPmRegion vftable 八槽·
//! vt+0x0c thunk·句柄绑定体／工厂臂字节级）；本件两常量随之正名（零行为）。
//!
//! 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV6·R234）」§WS21/§WS24；
//! 期望值源＝`evidence/summaries/e0231-ev6-static.txt`（sha256 `592402b7…df31d`，
//! 205/205 双跑同哈希）；探针 `evidence/parsers/probe_e0231ev6_static.py`。
//! 目标 `Game.dll` sha256 `e04d1716…0c3a`。
//!
//! # WS21 六体取舍（建模/登记分界）
//!
//! - **建模**（纯函数机械转录，期望值=测试内独立算术不经产品代码）：
//!   [`slot_capacity_po2_floor`]（FUN_6f046aa0 [1,64] 钳 po2 地板）＋
//!   [`slot_capacity_align`]（FUN_6f046870 内补差上进圆整）；
//! - **登记面**（引擎容器域不建模，维持 R231/R233 取舍）：池取原语
//!   FUN_6f0f8610（池对象=CPmRegion@NIpse、默认特征字 'amp^'/'rmp^'＝
//!   E-0250G 工厂双键对臂闭环）、槽数组重分配 FUN_6f046f10（CPmRegion*
//!   槽表）、容器初始化体 FUN_6f046870、CWidget 位置/区域宿主 FUN_6f6360d0
//!   （WS16 位门第二实例＋E-0267 域第二查询面入口）、CPoPos vt+0x0c 复位体
//!   FUN_6f10b490（请求描述符 bit31 域＋双请求面——描述符=引擎容器域）。
//!
//! # 与既有域的 const join
//!
//! 槽重排体 FUN_6f047290＝[`crate::world_runtime::player_trig_geom::
//! geom_region::LgaResolveChainStations::FN_SLOT_REBUILD`] 同址（WS18 链
//! 域）；区域查询入口 FUN_6f02f3f0＝E-0267 域空间枚举器（render
//! splat_host/doodad_audio 两消费域在档；本域=第二查询面入口登记）；
//! 池分配原语 FUN_6f04d150＝CDataAllocator::Allocate（WS25 在档 join：
//! E-0017／E-0055／E-0115／E-0133 早档命中即引；全库池标签分配原语同族，
//! tag −2 形）；WS19 comp 节点池键族
//! ('b  >'/'jrp>')＝[`super::dispatch48`] 同表——**两池键族分立不混同**
//! （WS21 定谳行）。

use crate::world_runtime::player_trig_geom::geom_region::LgaResolveChainStations;

// ── WS21·池取原语（FUN_6f0f8610 全形） ──

/// 区域条目池取原语（FUN_6f0f8610；ret 0x4）。
///
/// ABI＝ECX 出参槽（`*in_ECX=对象`）/EDX 上下文透传/栈 [EBP+8] 臂门（≠0 时
/// 虚调 `[对象vt+0x0c](EDX)`）——站 [`POOL_TAKE_ABI_STATIONS`]。
pub const FN_REGION_POOL_TAKE: u32 = 0x6f0f_8610;
/// 池取原语站序（摘要 S1 asm 五站：MOV EDI,EDX→CALL 池上下文→CALL 弹出→
/// CALL [EDX]（vt+0x0c 虚调）→RET 0x4）。
pub const POOL_TAKE_ABI_STATIONS: [u32; 5] = [
    0x6f0f_8619,
    0x6f0f_861d,
    0x6f0f_8624,
    0x6f0f_8636,
    0x6f0f_863c,
];
/// 池上下文 getter（FUN_6f0f92c0：`return DAT_6fbc5fb0+0x5d8`）——
/// **池挂在 CIpse 运动管理器 +0x5d8 槽**（WS21 定谳）。
pub const FN_POOL_CONTEXT: u32 = 0x6f0f_92c0;
/// CIpse 运动管理器单例 `DAT_6fbc5fb0`（WS21 双请求面挂接域；
/// [`super::rebuild_flush`] Ipse mgr 销毁域同槽）。
pub const IPSE_MGR_SINGLETON: u32 = 0x6fbc_5fb0;
/// 池槽偏移（CIpse mgr+0x5d8）。
pub const POOL_SLOT_OFFSET: u32 = 0x5d8;
/// 池弹出体（FUN_6f0f8fe0：freelist `[池+0x14]` 弹出；空则
/// [`FN_POOL_ALLOC_NEW`] 新建→`super::region_pool_inner::FN_POOL_OBJECT_CTOR`
/// 构造——WS25 正名：R236 旧记「挂链」系 caller 侧误读）。
pub const FN_POOL_POP: u32 = 0x6f0f_8fe0;
/// 池新建（FUN_6f04d150(0, s___AVCPmRegion_NIpse___6fb7e7f0, 0xfffffffe)）＝
/// CDataAllocator::Allocate（WS25 在档 join：E-0017／E-0055／E-0115／E-0133
/// 早档命中即引——R232/R236 沿留「分配器体未开」实为查库缺口非证据空洞；
/// 全库池标签分配原语同族，tag −2 形）。
pub const FN_POOL_ALLOC_NEW: u32 = 0x6f04_d150;
/// 池新建 RTTI 名串 token（CPmRegion@NIpse——池对象类定谳＝'lga+' 区域条目
/// 对象类，与 FUN_6f046f10 槽表元素 RTTI 同类域）。
pub const POOL_OBJECT_RTTI: &str = "s___AVCPmRegion_NIpse___6fb7e7f0";
/// 池 freelist 槽（[池+0x14] 弹出头）。
pub const POOL_FREELIST_SLOT: u32 = 0x14;
/// 借出计数槽（[池+0x18]++）。
pub const POOL_LENT_COUNT_SLOT: u32 = 0x18;
/// 在用计数槽（[池+0x1c]++）。
pub const POOL_INUSE_COUNT_SLOT: u32 = 0x1c;
/// 池对象默认特征字主键（obj+0x10＝`'amp^'`＝0x5e706d61）。
pub const DEFAULT_FEATURE_PRIMARY: u32 = 0x5e70_6d61;
/// 池对象默认特征字伴键（obj+0x14＝`'rmp^'`＝0x5e706d72）。
pub const DEFAULT_FEATURE_SECONDARY: u32 = 0x5e70_6d72;
/// 池对象零清槽（obj+0x8/+0xc＝0）。
pub const POOL_OBJECT_ZERO_SLOTS: [u32; 2] = [0x8, 0xc];
/// 默认特征字槽对（obj+0x10/+0x14——摘要 S5 `puVar1[4]/[5]` 双写站）。
pub const POOL_OBJECT_FEATURE_SLOTS: [u32; 2] = [0x10, 0x14];
/// E-0250G 工厂双键对臂站（FUN_6f102000 `('amp^','rmp^')` 臂 call
/// [`FN_REGION_POOL_TAKE`]＝**池默认键对与工厂键对同族闭环**；WS21 命中即引
/// e0250g L5201 在档零重证）。**WS25 字节级补钉**（站表＝
/// `super::region_pool_inner` 工厂臂节）：`CMP EAX,'amp^'`→`CMP [ECX+4],
/// 'rmp^'`→`PUSH EDX`（臂值）→`MOV EDX,ECX`（上下文＝描述对象）→`LEA ECX,
/// [EBP-4]`（出参槽）→`CALL` rel32 −39681＝本站。
pub const FACTORY_DUAL_KEY_SITE: u32 = super::region_pool_inner::FACTORY_CALL_STATION;

// ── WS21·扩容对与容器初始化（FUN_6f046aa0/6f046f10/6f046870） ──

/// po2 地板钳（FUN_6f046aa0；体级机械转录＝[`slot_capacity_po2_floor`]）。
///
/// `n>63→64`；`n&(n-1)` 剥最低位循环＝最大 ≤n 的 2^k；`n==0→1`——
/// **[1,64] 钳 po2 地板（非上进）**（WS21 定谳行）。
pub const FN_SLOT_GROW_ALIGN: u32 = 0x6f04_6aa0;
/// CPmRegion\* 槽数组重分配（FUN_6f046f10；引擎容器域不建模＝登记面）。
///
/// 容器 {+0 容量, +4 计数, +8 数据指针, +0xc 内联单槽}；`n<2 且数据=内联→
/// 仅写容量`（内联零拷）；容量>1→Ordinal_405（new\[\] 重分配）否则
/// Ordinal_401（new\[\]）；拷 min(n,旧计数)；旧堆块 Ordinal_403 释放；
/// 容量=n——**区域槽表＝CPmRegion@NIpse 指针数组定谳**。
pub const FN_SLOT_GROW_COPY: u32 = 0x6f04_6f10;
/// 槽表元素 RTTI 名 token（`s__PAVCPmRegion_NIpse___6fb7b008` 在钉）。
pub const SLOT_ARRAY_ELEMENT_RTTI: &str = "s__PAVCPmRegion_NIpse___6fb7b008";
/// 槽容器布局槽表（+0 容量/+4 计数/+8 数据指针/+0xc 内联单槽）。
pub const SLOT_CONTAINER_LAYOUT: [u32; 4] = [0x0, 0x4, 0x8, 0xc];
/// 区域槽容器初始化体（FUN_6f046870；SEH 框架——登记面，容量圆整核＝
/// [`slot_capacity_align`] 转录）。
///
/// ECX 容器头清零→{+0x10,+0x14}=param_2 尺寸对直拷（`in_ECX[4]/[5]`）→
/// `计数<param_3 ∧ 容量<param_3` 门→容量=[`slot_capacity_align`]（po2 地板
/// 上进补差）→FUN_6f046f10→计数=param_3→槽 memset 0→**param_5==0 门→
/// FUN_6f047290 补挂**（param_5≠0＝只建表不挂接臂）——WS18 callers 反向
/// 承载坐实。
pub const FN_SLOT_CONTAINER_INIT: u32 = 0x6f04_6870;
/// 容器尺寸对直拷槽（in_ECX[4]/in_ECX[5]＝+0x10/+0x14）。
pub const CONTAINER_SIZE_COPY_SLOTS: [u32; 2] = [0x10, 0x14];
/// 槽重排体（FUN_6f047290——param_5==0 门补挂目标；const join
/// [`LgaResolveChainStations::FN_SLOT_REBUILD`] 同址）。
pub const FN_SLOT_REBUILD_JOIN: u32 = LgaResolveChainStations::FN_SLOT_REBUILD;

/// po2 地板钳（FUN_6f046aa0 体级转录）：`n>63→64`；`n&(n-1)` 剥最低位循环；
/// `n==0→1`。
///
/// 期望值域＝测试内独立算术机械对拍（不经本函数）；[1,64] 钳、非上进。
#[must_use]
pub fn slot_capacity_po2_floor(n: u32) -> u32 {
    if n > 63 {
        return 64;
    }
    let mut v = n;
    while v & v.wrapping_sub(1) != 0 {
        v &= v - 1;
    }
    if v == 0 {
        1
    } else {
        v
    }
}

/// 容量圆整核（FUN_6f046870 内补差段转录）：`n<=1→n`；否则
/// `f=[slot_capacity_po2_floor](n)`，`n%f==0→n`，否则
/// `n+(f−n%f)`（上进至 f 的倍数）。
///
/// 引擎伪码原形：`uVar2 = (uVar1 - param_3 % uVar1) + param_3`（raw
/// out-20261211041347 job h 伪码逐句）。
#[must_use]
pub fn slot_capacity_align(n: u32) -> u32 {
    if n <= 1 {
        return n;
    }
    let floor = slot_capacity_po2_floor(n);
    let rem = n % floor;
    if rem == 0 {
        n
    } else {
        (floor - rem) + n
    }
}

// ── WS21·CWidget 位置/区域宿主（FUN_6f6360d0） ──

/// CWidget 位置/区域宿主体（FUN_6f6360d0；重排宿主二）。
///
/// 体内 `"CWidget.cpp":0x215` 分配串在钉（Ordinal_401(0x18,"CWidget.cpp",
/// 0x215,0)）＝**widget 侧宿主类属定谳**；param_2 字段推进链
/// (+0x10/+0x14/+0x1c≠−99999.0 门 FUN_6f186d00/+0x28 FUN_6f6a1200/
/// +0x40..+0x4c 五 vt 槽)＋现位读 FUN_6f03b720（local_30/2c）。
pub const FN_WIDGET_POS_HOST: u32 = 0x6f63_60d0;
/// CWidget.cpp 分配行号 token（Ordinal_401 第三参 0x215）。
pub const WIDGET_ALLOC_LINE: u32 = 0x215;
/// CWidget.cpp 分配串 token（体内 "CWidget.cpp" 在钉）。
pub const WIDGET_SOURCE_FILE: &str = "CWidget.cpp";
/// 区域表懒建门槽（`in_ECX[0xd]==0`→建）。
pub const WIDGET_LAZY_GUARD_SLOT: u32 = 0xd;
/// 懒建槽参 dword 组（FUN_6f046870(3 槽 {0xc2,0x10,0xc}, 0)——语义名沿留）。
pub const WIDGET_SLOTS_LAZY_3: [u32; 3] = [0xc2, 0x10, 0xc];
/// 重排槽参 dword 组·3 槽形（[iVar5+100]&1 分支；语义名沿留）。
pub const WIDGET_SLOTS_REBUILD_3: [u32; 3] = [0xc2, 0x10, 8];
/// 重排槽参 dword 组·4 槽形（同分支；语义名沿留）。
pub const WIDGET_SLOTS_REBUILD_4: [u32; 4] = [0xc2, 0x10, 8, 4];
/// 懒建/重排分支旗偏移（`[iVar5+100]&1`＝+100 bit0）。
pub const WIDGET_REBUILD_BRANCH_OFFSET: u32 = 100;
/// 位置哨兵门（+0x1c≠−99999.0→FUN_6f186d00 推进）。
pub const WIDGET_POS_SENTINEL: f32 = -99999.0;
/// 现位读体（FUN_6f03b720；local_30/2c 出参）。
pub const FN_WIDGET_POS_READ: u32 = 0x6f03_b720;
/// WS16 位门第二实例·软减站对（soft_sub(DAT_6fbb82bc+0x6c/0x70)——
/// 软减普查 1358 站在册）。
pub const WIDGET_SOFTSUB_STATIONS: [u32; 2] = [0x6f63_6396, 0x6f63_63cf];
/// WS16 位门第二实例·param_4 臂软减站（vt+0x138 后 FUN_6f633000 前置）。
pub const WIDGET_SOFTSUB_STATION_P4: u32 = 0x6f63_619d;
/// 区域查询回调体（FUN_6f636960；体未开＝沿留，E-0267 域邻接）。
pub const FN_WIDGET_QUERY_CALLBACK: u32 = 0x6f63_6960;
/// 区域查询入口（FUN_6f02f3f0(0,0,FUN_6f636960,&rect)）＝**E-0267 域第二
/// 查询面入口**（增补 d 核转；空间枚举器——render splat_host/doodad_audio
/// EnumDestructablesInRect 两消费域同址在档）。
pub const FN_REGION_QUERY_ENTRY: u32 = 0x6f02_f3f0;

// ── WS21·CPoPos vt+0x0c 复位体（FUN_6f10b490，代理 init） ──

/// CPoPos vt+0x0c 复位体（FUN_6f10b490；asm 级转录登记面）。
///
/// 序＝`FUN_6f10d6a0(prov)` 锚同步前置→哨兵/零六写在档现值核对一致零改动
/// （e0250 L1032：+0x78/+0x7c=DAT_6fb66dec=−128000.5、+0x80/+0x84/+0x90/
/// +0x8c=DAT_6fbb81d4）→`[prov+0x88]=[[FUN_6f10bcc0(prov)]]`→请求描述符
/// （8 dword 零块＋[+0x20]=0＋**[+0x24]=bit31?0xfffffffe:0xffffffff**
/// （TEST [prov+0x14] bit31→CMOVNZ）＋[+0x28]=0xffffffff）→双请求面
/// （详见 [`PROXY_RESET_REQUEST_SLOTS`]）→ret 4。
/// **请求描述符=引擎容器域不建模**（维持 R231 取舍）；WS25 语义闭环：描述符
/// +0x24/+0x28 请求键的消费体＝句柄绑定体 FUN_6f1a76f0（池臂 vt+0x0c
/// thunk 进站；bit31 置→键 −2 复登记支／清→键 −1 新句柄支——登记正文＝
/// `super::region_pool_inner`）。
pub const FN_PROXY_POS_RESET: u32 = 0x6f10_b490;
/// 锚同步前置体（FUN_6f10d6a0——[`FN_ANCHOR_SYNC`]（0x6f10d7e0）三 caller
/// 之一，WS24 定谳；E-0250 C10 仿射写尾同址域）。
pub const FN_PROXY_ANCHOR_SYNC: u32 = 0x6f10_d6a0;
/// [prov+0x88] 解引用装载站对（`[[FUN_6f10bcc0(prov)]]`；站
/// 0x6f10b4ce/0x6f10b4dd）。
pub const PROXY_RESET_PROV88_STATIONS: [u32; 2] = [0x6f10_b4ce, 0x6f10_b4dd];
/// 复位体内第一请求面空间槽取数站（`FUN_6f108190`＝`[CIpse+0x234]` getter
/// ——体级登记正文＝`super::region_pool_inner::FN_MGR_SLOT234_GETTER`；R236
/// 旧常量名 `FN_REQUEST_MGR_RESOLVE`「请求管理器解析体·体未开」于 R238
/// 正名）。
pub const PROXY_RESET_MGR234_GETTER: u32 = super::region_pool_inner::FN_MGR_SLOT234_GETTER;
/// 请求描述符 bit31 选择站对（TEST [prov+0x14] bit31→CMOVNZ：
/// **[desc+0x24]=bit31?0xfffffffe:0xffffffff**；站 0x6f10b4f7/0x6f10b504）。
pub const PROXY_DESC_BIT31_STATIONS: [u32; 2] = [0x6f10_b4f7, 0x6f10_b504];
/// 请求描述符 slot map（+0x20=0／+0x24=bit31 选择／+0x28=−1；8 dword 零块
/// ＝[EBP-0x30] XMM0 双 MOVDQU）。
pub const PROXY_DESC_SLOT_20: u32 = 0x20;
pub const PROXY_DESC_SLOT_24: u32 = 0x24;
pub const PROXY_DESC_SLOT_28: u32 = 0x28;
/// 描述符 slot +0x24 两支值（bit31 置=0xfffffffe／清=0xffffffff）。
pub const PROXY_DESC_BIT31_SET: u32 = 0xffff_fffe;
pub const PROXY_DESC_BIT31_CLEAR: u32 = 0xffff_ffff;
/// 双请求面槽对（请求1=[prov+0x94] 站 0x6f10b535 经
/// [`PROXY_RESET_MGR234_GETTER`]＝[CIpse+0x234]→FUN_6f0f9680；请求2=
/// [prov+0x98] 站 0x6f10b551 经 [`LgaResolveChainStations::FN_SPACE_MGR_GETTER`]
/// =[CIpse+0x238]→FUN_6f0f9680——mgr=DAT_6fbc5fb0 CIpse 域，与 WS16 域
/// （DAT_6fbb82bc Agile 原点槽）分立两管理器域再证；两 getter 相邻槽对
/// +0x234/+0x238＝WS25）。
pub const PROXY_RESET_REQUEST_SLOTS: [u32; 2] = [0x94, 0x98];
pub const PROXY_RESET_REQUEST_STATIONS: [u32; 2] = [0x6f10_b535, 0x6f10_b551];
/// 仅第二条目 enter 位族旗（`[条目+0x34]|=0x1000000`；站 0x6f10b55a——const
/// join [`LgaResolveChainStations::SLOT_REBUILD_ENTRY_FLAG_SLOT`]/
/// [`crate::world_runtime::player_trig_geom::geom_region::
/// RegionWriteChainStations::CELL_FLAG_ENTER`] 同旗域）。
pub const PROXY_SECOND_ENTRY_FLAG: u32 = 0x100_0000;
pub const PROXY_SECOND_ENTRY_FLAG_STATION: u32 = 0x6f10_b55a;
/// 尾段站（ret 4 前末站 0x6f10b56a——摘要 S1 asm 表）。
pub const PROXY_RESET_TAIL_STATION: u32 = 0x6f10_b56a;

#[cfg(test)]
mod tests {
    use super::*;

    /// po2 地板/容量圆整独立算术对拍（期望值=测试内独立实现，不经产品代码
    /// ——手抄公式机械对拍纪律；WS21 raw 伪码逐句）。
    #[test]
    fn po2_floor_and_align_independent_recount() {
        // 独立参照：朴素实现（剥位循环换位扫描）。
        let naive_floor = |n: u32| -> u32 {
            if n == 0 {
                return 1;
            }
            if n > 63 {
                return 64;
            }
            let mut p = 1u32;
            while p * 2 <= n {
                p *= 2;
            }
            p
        };
        for n in 0..200u32 {
            assert_eq!(
                slot_capacity_po2_floor(n),
                naive_floor(n),
                "WS21 FUN_6f046aa0 n={n}"
            );
            // 圆整核独立算术：n 的不大于 64 钳 po2 地板倍数上进。
            let expect = if n <= 1 {
                n
            } else {
                let f = naive_floor(n);
                if n % f == 0 {
                    n
                } else {
                    n + (f - n % f)
                }
            };
            assert_eq!(slot_capacity_align(n), expect, "WS21 FUN_6f046870 n={n}");
        }
        // 摘要/伪码锚向量（机械引）。
        assert_eq!(slot_capacity_po2_floor(0), 1, "伪码 if (param_1 == 0)");
        assert_eq!(slot_capacity_po2_floor(64), 64, "伪码 0x3f < →0x40");
        assert_eq!(slot_capacity_po2_floor(63), 32, "剥最低位");
        assert_eq!(slot_capacity_po2_floor(65), 64, "[1,64] 钳");
        assert_eq!(slot_capacity_align(5), 8, "floor 4 补差 3→8");
        assert_eq!(slot_capacity_align(63), 64, "floor 32 补差 1→64");
        assert_eq!(slot_capacity_align(4), 4, "整除不补差");
        assert_eq!(slot_capacity_align(1), 1, "伪码 1 < param_3 门");
    }
}
