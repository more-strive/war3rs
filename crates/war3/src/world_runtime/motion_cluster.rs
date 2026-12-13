//! 多成员簇聚类／质心／群组限速与朝向归一化／两阶段清簇（C30/C31 消费；2026-12-02
//! B9-W 写码窗，纯消费零新取证）。
//!
//! 证据：`docs/evidence/e0250.md` 增补八 C30/C31；`evidence/summaries/e0250j-pathclose-asm.txt`
//! `FUN_6f117f00`（聚类）／`FUN_6f1177b0`（T=min）／`FUN_6f1162a0`（限速门）；
//! `evidence/summaries/e0250i-pathev-asm.txt` `FUN_6f116640`（质心）／`FUN_6f053df0`
//! （朝向归一化）；真字节对拍 `evidence/summaries/e0250j-pathclose-emu.txt` Sec 3/4。
//!
//! # 面
//!
//! - [`euclid_clusters`]＝`FUN_6f117f00` 纯欧氏连通分量（阈 `0x28=40`／`flag&0x100→0x5a=90`）。
//! - [`centroid`]＝`FUN_6f116640`：softfloat 累加成员位 × `soft_rcp(n)`。
//! - [`group_speed_cap`]＝`FUN_6f1177b0`：`T=min(非 0x200000 成员 [P+0x88])`，
//!   `[P+0x88]=flush_div32(bits(speed))`。
//! - [`limit_gate`]＝`FUN_6f1162a0`：`!(K+0x80&8) ∧ 全部成员 !(rec&0x210000) ∧ !(P+0xdb&1)`。
//! - [`normalize_facing`]＝`FUN_6f053df0`：文档模型 `frac(x·rcp(|y|))·|y|`（softfloat）。
//! - [`ClusterClearState`]＝两阶段清簇触发链（`K+0x80&0x1000` 门 + 到点解绑 + 次帧清簇）。
//!
//! # 边界
//!
//! - **领队选取 `FUN_6f118e20`／礼让判定 `FUN_6f117a40` 体已入库**（E-0250
//!   增补十一〔WSIM-EV14 R258〕＝414B/14 块＋709B/20 块，伪码＋asm 落 raw
//!   wsimev14-j；「体不在库」登记未决解除；R259 落注）——领队位与礼让身份
//!   仍不建模（逐句转录留按需下钻）；T=min 对「礼让者为最大速」的向量仍稳健。
//!   **E-0250 增补十四消费**（WSIM-W16/R271；事实面单源＝`docs/evidence/
//!   e0250.md` 增补十四零重复转录；＝W15「布点簇三体 motion 域承载面接转
//!   归属域窗」裁定兑现）：`FUN_6f118e20` local_8 asm 复核勘正＝**[−0x8]＝
//!   未置位道最优索引槽**（初值 0；EV16 增补十三「local_8＝距离值」读法
//!   不成立——距离槽=[−0x18]，双道比较门项旗 `[entry+0xa8]+0x88&0x200000`
//!   分道；**返回＝`CMP EBX,-1/CMOVNZ`＝置位道命中（≠−1）优先** asm 级）；
//!   `FUN_6f117a40` 中段 `FUN_6f11a720` 全形＝**并行三数组（idx@+0x4 步 4／
//!   dist@+0x34·aux@+0x38 步 8）距离键升序选择排序体**（count≤1 早退；
//!   外环游标 −8·−4+DEC EDI；argmax==i_end 跳换；四换位站 idx/dist/aux
//!   三数组按距离键同步交换）＝每段将 [0..i_end] 最大距离置于 i_end＝
//!   **索引 0=最小距离**对合本面 117a40 逆序消费环（count→0 先取最小距离
//!   项）；礼让身份仍不建模（项旗业务名静态不可取维持〔lesson 61 域界〕＝
//!   布点簇项旗业务名归 motion 域窗沿留·静态到顶）。
//!   编队方向 `FUN_6f11a030`/`FUN_6f11a0e0` 已体级闭（E-0250 增补九①；WSIM-W11
//!   消费对齐，承载仍不建模）：166B diff 链（target−prev 软减×2→|diff|²→
//!   COMISS `[0x6fbb81d4]` 门→角度门 FUN_6f1b6f70→`[K+0x70]`=朝向＋无条件
//!   `[K+0x80]|=0x10000` 脏旗；callers={FUN_6f11a0e0, FUN_6f11a5a0}）；57B
//!   瞄点回写（`[K+0x54/0x58]`←target＋bit0x200 未置→FUN_6f116d00；caller=
//!   FUN_6f115ef0）。布点簇批量重算 `FUN_6f116d00` 已体级闭（E-0250 增补十一
//!   〔WSIM-EV14 R258〕＝297B/9 块：`[K+0x38]==1` 早支双缺省写＋FUN_6f115a50×16
//!   ＋FUN_6f1192d0/6f1199c0→逐槽 FUN_6f116e30＋`[K+0x80]`bit0x20 门选锚
//!   DAT_6fbc6724/6fbc6730＋软减 FUN_6f0528b0 合成＋尾 FUN_6f116560；caller
//!   恰一 FUN_6f11a0e0＝臂形对合升格；布点锚点业务名静态不可取维持沿留；
//!   R259 落注）。布点锚点值面定谳（E-0250 增补十二④ join＝详注单源
//!   `docs/evidence/e0340.md` 增补六⑦〔WSIM-EV15 R261〕；R262 落注）：锚对
//!   DAT_6fbc6724/6fbc6730 装填链＝CRT atof thunk 族 0x6f0038b0..0x6f003900
//!   五连 {mov edx,<串>;mov ecx,<槽>;jmp 0x6f053bf0;int3}——0x6f0038d0/
//!   0x6f0038e0 两 thunk 均 edx=0x6f961568("5.5")→双锚同源 atof("5.5")=5.5f
//!   默认（邻槽 0x6fbc6718←"4.0"/671c←"0.95"/672c←"2.5"）；锚点对读体
//!   FUN_6f11ac10（34B/1 块）＝`*out=[K+0x80]&0x20?DAT_6fbc6730:DAT_6fbc6724`
//!   （与 FUN_6f116d00 门选锚同形独立 accessor；xrefs 全表各五站 {0x6f0038d5,
//!   0x6f116dda,0x6f116de8,0x6f11ac1f,0x6f11ac2a}/{0x6f0038e5,0x6f116dce,
//!   0x6f116de8,0x6f11ac1a,0x6f11ac2a}）；.data 静态文件值≠运行期 atof 装填
//!   值两态分立（DAT_6fbb82c4=0.03f 先例同形）；布点锚点业务名静态不可取
//!   维持。阈值两态分立：`.data` 静态初值 `[0x6fbb81d4]`=0x3fa3faf7/
//!   `[0x6fbb81d8]`=0xf181f53f≠运行期 1.0（N8 他机）。
//! - 路径聚类支 `FUN_6f10ef30`（context B）不建模（未建）。
//! - 群组对象归并支 `[K+0x7c]` 不建模（本模块只看成员）。
//! - **AI 布点回调体 `FUN_6f8a5e90` 收账（E-0250 增补二十消费〔WSIM-W21/
//!   R292〕，2026-12-13；登记面注记零行为；单源 `docs/evidence/e0250.md`
//!   增补二十零重复转录）**：164B/10 块 thiscall（ECX=候选单位，EDX=布点
//!   上下文）＝EV22/E-0250 增补十九 `FUN_6f8ace50` 臂「FUN_6f661060
//!   (FUN_6f8a5e90,&local_58) 布点回调」本体闭〔该枚举查询宿主注落
//!   [`motion_supply`] 域〕。门 {[ctx]≠0 ∨ ([ECX+0x5c]&0x2000000 且
//!   !&0x4000000)}→FUN_6f03b720 栈对象→FUN_6f03c310 可视锁搜索七参→
//!   **半径上钳** [ctx+0x14]=min([ctx+0x14], FUN_6f107730()[+0x9c]+100)
//!   （mgr 读访问器＝`motion_pathfind`「查询读访问器」节跨域服务形态 join）
//!   →返值≠−1∧现优距离比较（FUN_6f053b90 int→float 两测）→择优写
//!   {[ctx+0x10]=候选距离,[ctx+0xc]=候选单位}恒返 1＝布点择优回调链
//!   本体（半径 +100 预算与可视锁搜索＝既有布点簇面邻接，业务名静态
//!   到顶维持沿留）。

use super::softfloat::{int_to_f32, soft_add, soft_mul, soft_rcp, soft_sub};

/// IEEE-754 位型 ÷32（flush：`((u+0xFD800000)&0xFFFFFFFF)`，符号位为负则 0）——
/// `FUN_6f03f3e0`／`FUN_6f03f100` 的 `flush÷32` 原语。
pub fn flush_div32(u: u32) -> u32 {
    let diff = u.wrapping_sub(0x0300_0000);
    let sign = ((diff ^ u) >> 31) & 1;
    if sign != 0 {
        0
    } else {
        u.wrapping_add(0xFD80_0000)
    }
}

/// 成员（provider 域现位＋世界速度＋记录旗）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClusterMember {
    /// provider 域现位（世界÷32）。
    pub pos: [f32; 2],
    /// 世界单位/秒速度（对象库 `umvs`）。
    pub speed_world: f32,
    /// 记录旗 `rec+0x28`（bit21=0x200000＝礼让停步）。
    pub rec_flags: u32,
}

/// `[P+0x88]` 群组限速量：`flush_div32(bits(speed_world))`。
pub fn provider_speed_cap(speed_world: f32) -> f32 {
    f32::from_bits(flush_div32(speed_world.to_bits()))
}

/// `FUN_6f117f00` 纯欧氏连通分量聚类：相距 ≤ `theta`（provider 格）的成员连通。
/// `theta` 缺省 40，`flag&0x100` 时 90（调用方给值）。返回各簇成员下标（升序）。
pub fn euclid_clusters(members: &[ClusterMember], theta: f32) -> Vec<Vec<usize>> {
    let n = members.len();
    let mut seen = vec![false; n];
    let mut out = Vec::new();
    for i in 0..n {
        if seen[i] {
            continue;
        }
        seen[i] = true;
        let mut comp = Vec::new();
        let mut stack = vec![i];
        while let Some(a) = stack.pop() {
            comp.push(a);
            for b in 0..n {
                if seen[b] {
                    continue;
                }
                let dx = members[a].pos[0] - members[b].pos[0];
                let dy = members[a].pos[1] - members[b].pos[1];
                if (dx * dx + dy * dy).sqrt() <= theta {
                    seen[b] = true;
                    stack.push(b);
                }
            }
        }
        comp.sort_unstable();
        out.push(comp);
    }
    out
}

/// `FUN_6f116640` 质心：softfloat 逐成员累加位，再 × `soft_rcp(n)`。
pub fn centroid(members: &[ClusterMember], idxs: &[usize]) -> [f32; 2] {
    let mut sx = 0.0_f32;
    let mut sy = 0.0_f32;
    for &i in idxs {
        sx = soft_add(sx, members[i].pos[0]);
        sy = soft_add(sy, members[i].pos[1]);
    }
    let inv = soft_rcp(int_to_f32(idxs.len() as i32));
    [soft_mul(sx, inv), soft_mul(sy, inv)]
}

/// `FUN_6f1177b0` 群组限速 `T=min(非 0x200000 成员 [P+0x88])`（provider 域）。
/// 无有效成员时返回哨兵 `DAT_6fb59478`（这里取 `f32::INFINITY` 承载「未钳」语义）。
pub fn group_speed_cap(members: &[ClusterMember], idxs: &[usize]) -> f32 {
    let mut t = f32::INFINITY;
    for &i in idxs {
        if members[i].rec_flags & 0x0020_0000 != 0 {
            continue;
        }
        let v = provider_speed_cap(members[i].speed_world);
        if v < t {
            t = v;
        }
    }
    t
}

/// `FUN_6f1162a0` 群组限速门：`!(K+0x80&8)` 且全部成员 `!(rec&0x210000)` 且
/// `!(P+0xdb&1)` 时返 `true`（可装群限速）。
pub fn limit_gate(
    members: &[ClusterMember],
    idxs: &[usize],
    k_flags_80: u32,
    p_db: &dyn Fn(usize) -> bool,
) -> bool {
    if k_flags_80 & 8 != 0 {
        return false;
    }
    for &i in idxs {
        if members[i].rec_flags & 0x0021_0000 != 0 {
            return false;
        }
        if p_db(i) {
            return false;
        }
    }
    true
}

/// `FUN_6f053df0` 朝向归一化：`r = frac(x·rcp(|y|))·|y|`（softfloat），单次夹回
/// `(-|y|, |y|)`。`period`＝归一化周期（引擎 `2π`）。
pub fn normalize_facing(x: f32, period: f32) -> f32 {
    let ay = f32::from_bits(period.to_bits() & 0x7fff_ffff);
    let inv = soft_rcp(ay);
    let q = soft_mul(x, inv);
    let fr = soft_sub(q, q.trunc());
    let r = soft_mul(fr, ay);
    if r >= ay {
        soft_sub(r, ay)
    } else if r <= -ay {
        soft_add(r, ay)
    } else {
        r
    }
}

/// 单成员簇两阶段清簇触发链状态（`FUN_6f1188a0→6f119910/6f118360→6f116110`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClusterClearState {
    /// `K+0x38` 成员数。
    pub k_n: u32,
    /// 单成员记录旗 `rec+0x28`（到点解绑置 `0x10000`）。
    pub rec_flag: u32,
    /// 成员 P 是否仍绑定（`[P+0x9c/+0xa0]` 非 -1）。
    pub bound: bool,
    /// `mgr+0x3b8` 簇链是否仍在。
    pub mgr_present: bool,
    /// `K+0x80` 簇旗（bit 0x1000＝帧首立即清簇门）。
    pub k_flags_80: u32,
}

/// 单帧清簇观测。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClearFrame {
    pub k_n: u32,
    pub rec_flag: u32,
    pub bound: bool,
    pub mgr_present: bool,
}

impl ClusterClearState {
    /// 单成员簇初态（K.n=1、P 绑定、mgr 在场）。
    pub fn new_single(k_flags_80: u32) -> Self {
        Self {
            k_n: 1,
            rec_flag: 0,
            bound: true,
            mgr_present: true,
            k_flags_80,
        }
    }

    /// 走一帧：`arrived_this_frame`＝该成员本帧到点（判定体返 1）。
    ///
    /// 顺序：帧首 `K+0x80&0x1000` 门（立即清簇）→ 到点帧解绑（K.n 仍 1）→
    /// 次帧检测零成员清簇。返回本帧末观测。
    pub fn step(&mut self, arrived_this_frame: bool) -> ClearFrame {
        // 帧首 bit 0x1000 门：无领队对象时直接清簇（FUN_6f116110）。
        if self.k_flags_80 & 0x1000 != 0 && self.k_n > 0 {
            self.k_n = 0;
            self.bound = false;
            self.rec_flag = 0;
            self.mgr_present = false;
            return self.frame();
        }
        if self.k_n > 0 && self.bound {
            if arrived_this_frame {
                // 到点帧：解绑 P（[P+0x9c/+0xa0]=-1）置 rec.flag 0x10000，K.n 仍 1。
                self.bound = false;
                self.rec_flag |= 0x0001_0000;
            }
        } else if self.k_n > 0 && !self.bound {
            // 次帧：成员已解绑 ⇒ 8360→9910 摘除返 0 ⇒ 6110 清簇。
            self.k_n = 0;
            self.rec_flag = 0;
            self.mgr_present = false;
        }
        self.frame()
    }

    fn frame(&self) -> ClearFrame {
        ClearFrame {
            k_n: self.k_n,
            rec_flag: if self.k_n > 0 { self.rec_flag } else { 0 },
            bound: self.bound,
            mgr_present: self.mgr_present,
        }
    }
}
