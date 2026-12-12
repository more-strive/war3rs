// ===== C24: 路径层输出 A/B 航点数组与瞄点来源接口 =====

use super::*;

/// 路径层输出的 A/B 航点数组（`CLrPath` `[C+0x34..+0x78]` 抽象承载，provider 域）。
///
/// 按 `FUN_6f0f4520` 压入序：`waypoints_a` 逆序存储（`A[0]`＝终格/终点，
/// `A[len-1]`＝起格/起点），推进时 `index_a` 从靠近起点端向 `0`（终点）递减。
///
/// N1 已闭（E-0261 清账注记三〔WSIM-EV13 R256〕；R257 落注）：引擎侧数组 A
/// data 指针写站＝别名形——句柄缓冲 (re)allocator `FUN_6f1a7430`@0x6f1a74a6
/// （ECX=&数组对象；capacity 调整＋句柄池 `FUN_6f1a7410`→`FUN_6f1a73f0`；
/// 免费路径句柄=-1；带内 disp8 `89 4? 40` 直写零命中负观察）；0xC 步数组
/// reserve/append 通用体 `FUN_6f114670`（callers 39 含运动带直呼）。同偏移
/// 跨对象警记：`FUN_6f11d0b0` `[this+0x40]=unit`（移单请求对象）等各归其类
/// 非 CLrPath。产品 `Vec` 承载不涉引擎缓冲管理＝零行为面。
///
/// R258 独立 raw 复验 join（E-0250 增补十一〔WSIM-EV14〕；R259 落注）：`89 ?? 40`
/// disp32 带 0x6f110000..0x6f120000 恰 4 站 complete＋SIB 八形零＝3 真写＋1 伪影
/// （0x6f11b43a=`mov [0x6fbc6740],esi` 绝对 disp32 形）；三真写逐站对合——
/// `FUN_6f113aa0` 站 0x6f113b4f＝CAgentTimer 槽阵读档体域定名维持（DAT_6fbc6004
/// 走查 stride 0x70×16 槽＋FUN_6f04d4f0 流读×3＋FUN_6f1a78c0 注册对）、
/// `FUN_6f11a120`＝64B 点对写/清体（`[K+0x40]←[p+0x14]/[K+0x44]←[p+0x18]`、
/// p==0→双 −1、`[K+0x80]&=~0x1000`；caller 恰一 FUN_6f11a250）、`FUN_6f11d0b0`
/// ＝移单请求对象读法维持——本节 N1 定谳（`FUN_6f1a7430`@0x6f1a74a6 别名写站）
/// 零勘正。
#[derive(Debug, Clone, PartialEq)]
pub struct WaypointPath {
    /// `[C+0x34]` 航点数组 A（`[C+0x40]` 步 8，`[C+0x50]` 计数）。
    pub waypoints_a: Vec<[f32; 2]>,
    /// `[C+0x74]` 数组 A 当前下标（`None` 对应引擎 `0xffff_ffff`）。
    pub index_a: Option<usize>,
    /// `[C+0x54]` 前视缓冲 B（`[C+0x70]` 计数）。
    pub waypoints_b: Vec<[f32; 2]>,
    /// `[C+0x78]` 数组 B 当前下标（`None` 对应引擎 `0xffff_ffff`）。
    pub index_b: Option<usize>,
}

impl Default for WaypointPath {
    fn default() -> Self {
        Self::new_empty()
    }
}

impl WaypointPath {
    pub const fn new_empty() -> Self {
        Self {
            waypoints_a: Vec::new(),
            index_a: None,
            waypoints_b: Vec::new(),
            index_b: None,
        }
    }

    /// 退化/未装网格回退：A 空、B 仅含下单目标 1 项（对齐 `e0250i-pathev-emu.txt`
    /// 直行退化态 `A 计数=0 / B 计数=1 / A 索引=0xffffffff`）。
    pub fn from_goal_fallback(goal_prov: [f32; 2]) -> Self {
        Self {
            waypoints_a: Vec::new(),
            index_a: None,
            waypoints_b: vec![goal_prov],
            index_b: Some(0),
        }
    }

    /// 由 A\* 父链构造 A/B 航点数组（镜像 `FUN_6f0f4520` 格心 `+0.5` 与首末精确点替换）。
    ///
    /// 预算耗尽回退注记：`FUN_6f0f4860` (`0x6f0f4902..0x6f0f4930`) 在最佳节点
    /// `[pf+0x9c] != start` 时以最佳节点格心作终点对 `best_node` 调 `FUN_6f0f4520`
    /// 沿父链压入多点（增补六 事实AI 简述「取最佳节点格心再压入」对应此调用形）；
    /// 该回退支尚无 `uc_emu32` 真字节验收向量（登记为未决项）。
    pub fn from_astar_chain(
        result: &AStarSearchResult,
        start_prov: [f32; 2],
        goal_prov: [f32; 2],
    ) -> Self {
        if result.parent_chain.is_empty() || result.trivial_same_cell || result.out_of_bounds {
            return Self::from_goal_fallback(goal_prov);
        }
        let mut a: Vec<[f32; 2]> = result
            .parent_chain
            .iter()
            .map(|&idx| {
                let n = &result.nodes[idx as usize];
                [soft_add(n.x as f32, 0.5), soft_add(n.y as f32, 0.5)]
            })
            .collect();

        // FUN_6f0f4520: 末元素替换为精确起点；若首元素与终点同格则替换为精确终点
        if let Some(last) = a.last_mut() {
            *last = start_prov;
        }
        if let Some(first) = a.first_mut() {
            let gx = goal_prov[0].floor() as i32;
            let gy = goal_prov[1].floor() as i32;
            let fx = first[0].floor() as i32;
            let fy = first[1].floor() as i32;
            if fx == gx && fy == gy {
                *first = goal_prov;
            }
        }

        // 若链长 > 1，起始瞄点跳过起点自身，指向首个前进格 `len - 2`
        let start_idx = if a.len() >= 2 { a.len() - 2 } else { 0 };
        let b_goal = a[0];
        Self {
            waypoints_a: a,
            index_a: Some(start_idx),
            waypoints_b: vec![b_goal],
            index_b: Some(0),
        }
    }

    pub fn a_count(&self) -> usize {
        self.waypoints_a.len()
    }

    pub fn b_count(&self) -> usize {
        self.waypoints_b.len()
    }

    pub fn a_index_raw(&self) -> u32 {
        self.index_a.map_or(u32::MAX, |i| i as u32)
    }

    pub fn b_index_raw(&self) -> u32 {
        self.index_b.map_or(u32::MAX, |i| i as u32)
    }

    /// 取当前生效瞄点（优先数组 A 当前航点，空时回退前视缓冲 B）。
    pub fn current_aim(&self) -> Option<[f32; 2]> {
        if let Some(i) = self.index_a {
            if let Some(&pt) = self.waypoints_a.get(i) {
                return Some(pt);
            }
        }
        if let Some(i) = self.index_b {
            if let Some(&pt) = self.waypoints_b.get(i) {
                return Some(pt);
            }
        }
        None
    }

    /// 按当前位置推进航点下标（靠近中间航点时向 `index = 0` 切换下一航点），返回当前瞄点。
    ///
    /// **工程承载（非引擎值）**：引擎航点推进判定体 `FUN_6f112230`→`FUN_6f1123b0`→
    /// `FUN_6f1137c0`/`FUN_6f112890` 汇编在库但尚未立成契约与向量；本方法以调用方
    /// 显式给定的 `reach_radius` 做欧氏距离切换仅作 C24 接口的工程承载，已登记未决。
    pub fn advance_for_position(
        &mut self,
        pos_prov: [f32; 2],
        reach_radius: f32,
    ) -> Option<[f32; 2]> {
        while let Some(i) = self.index_a {
            if i == 0 {
                break;
            }
            let wp = self.waypoints_a[i];
            let dx = soft_sub(wp[0], pos_prov[0]);
            let dy = soft_sub(wp[1], pos_prov[1]);
            let dist = soft_sqrt(soft_add(soft_mul(dx, dx), soft_mul(dy, dy)));
            if dist <= reach_radius {
                self.index_a = Some(i - 1);
            } else {
                break;
            }
        }
        self.current_aim()
    }
}
