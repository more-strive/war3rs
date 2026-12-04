// ===== 探针面（FUN_6f0f5a10 派发壳+三臂+块探针；R-A/R-B1） =====

use super::*;

/// 探针结局（四态；引擎返 0/1 两值，链未定与未证臂=模型显式扩态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeOutcome {
    /// 探针返 1（全通过）。
    Pass,
    /// 探针返 0（阻挡/域外）。
    Blocked,
    /// 格项低 24 位链 id——连通域标注层运行期构造面，模型不解析
    /// （`pathing::WalkabilityOutcome::RegionChain` 透传）。
    Undetermined,
    /// 模式 0 臂 `FUN_6f0f5ba0` 体未 dump——结构化未证，不返伪布尔。
    ArmUnproven,
}

/// 探针后端（`FUN_6f0f5a10` 派发面模型：模式+方向位→格探针）。
///
/// 派发序（两体字面）：模式 0→`FUN_6f0f5ba0`（未证臂）；1/2/3→对应臂；
/// 其余→返 0（`FUN_6f115480` default 与 `FUN_6f0f5a10` default 同形）。
/// 点形（环扫体/重验证经 5a10）方向位恒 0→臂内 default=块探针；
/// 线扫形传方向位真值→臂内方向跨度组合。
pub trait ProbeBackend {
    fn probe(&mut self, mode: u16, direction_bits: u32, cell: (i64, i64)) -> ProbeOutcome;
}

/// 方向位（`FUN_6f114090` 逐值转录：ECX=&from、EDX=&to）。
///
/// `to.x < from.x`→8（−x）/`from.x < to.x`→2（+x）；
/// `from.y <= to.y`：`from.y < to.y`→|4（+y）返；否则 |1（−y）返。
pub fn direction_bits(from: &[f32; 2], to: &[f32; 2]) -> u32 {
    let mut bits = 0u32;
    if to[0] < from[0] {
        bits = 8;
    } else if from[0] < to[0] {
        bits = 2;
    }
    if from[1] <= to[1] {
        if from[1] < to[1] {
            bits |= 4;
        }
        return bits;
    }
    bits | 1
}

/// 模式阈链（`FUN_6f0f6940`/`FUN_6f11c7d0` 同构逐值）：
/// `v < t0`→0；`< t1`→1；`< t2`→2；否则 3。阈值=BSS 显式供给（N8）。
pub fn query_mode_from_threshold(value: f32, t0: f32, t1: f32, t2: f32) -> u16 {
    if t0 <= value {
        if t1 <= value {
            // 3 − (v < t2)：v<t2→2、v≥t2→3。
            if value < t2 {
                2
            } else {
                3
            }
        } else {
            1
        }
    } else {
        0
    }
}

/// `WalkabilityGrid` 探针后端（跨度/块原语=显式供给格面）。
///
/// 跨度壳枚举序=升序 count 格（`pathing` E-0250 面承载；壳内逐向枚举
/// 未逐句=模型承载位）。域外格=阻挡（引擎域外 0 形；
/// `pathing::query_ring8` 同口径先例）。
pub struct WalkabilityProbe<'g> {
    grid: &'g WalkabilityGrid,
    query_mask: u32,
}

impl<'g> WalkabilityProbe<'g> {
    pub fn new(grid: &'g WalkabilityGrid, query_mask: u32) -> Self {
        Self { grid, query_mask }
    }

    /// 单格布尔（域外=Blocked；链=Undetermined）。
    fn cell_pass(&self, col: i64, row: i64) -> ProbeOutcome {
        if col < 0 || row < 0 || col >= self.grid.width as i64 || row >= self.grid.height as i64 {
            return ProbeOutcome::Blocked;
        }
        match self
            .grid
            .query_point(col as u32, row as u32, self.query_mask)
        {
            Some(WalkabilityOutcome::Free) => ProbeOutcome::Pass,
            Some(WalkabilityOutcome::Blocked) => ProbeOutcome::Blocked,
            Some(WalkabilityOutcome::RegionChain { .. }) => ProbeOutcome::Undetermined,
            None => ProbeOutcome::Blocked,
        }
    }

    /// `FUN_6f0f53d0` 模型：横程 count 格（row=y，cols x..x+count−1）。
    fn span_h(&self, x: i64, y: i64, count: i64) -> ProbeOutcome {
        self.fold_span((0..count).map(|i| (x + i, y)))
    }

    /// `FUN_6f0f5540` 模型：纵程 count 格（col=x，rows y..y+count−1）。
    fn span_v(&self, x: i64, y: i64, count: i64) -> ProbeOutcome {
        self.fold_span((0..count).map(|i| (x, y + i)))
    }

    /// `FUN_6f0f5340` 模型：块探针（x..x+cx−1 × y..y+cy−1 全通）。
    fn block(&self, x: i64, y: i64, cx: i64, cy: i64) -> ProbeOutcome {
        self.fold_span((0..cy).flat_map(|r| (0..cx).map(move |c| (x + c, y + r))))
    }

    fn fold_span(&self, cells: impl Iterator<Item = (i64, i64)>) -> ProbeOutcome {
        let mut undetermined = false;
        for (c, r) in cells {
            match self.cell_pass(c, r) {
                ProbeOutcome::Pass => {}
                ProbeOutcome::Blocked => return ProbeOutcome::Blocked,
                ProbeOutcome::Undetermined => undetermined = true,
                ProbeOutcome::ArmUnproven => unreachable!("cell_pass 不产 ArmUnproven"),
            }
        }
        if undetermined {
            ProbeOutcome::Undetermined
        } else {
            ProbeOutcome::Pass
        }
    }

    /// 臂 1（`FUN_6f0f5d90` 逐值；2 格跨度族）。
    fn arm_1(&self, x: i64, y: i64, d: u32) -> ProbeOutcome {
        match d {
            1 => self.span_v(x - 1, y - 1, 2),
            2 => self.span_h(x, y - 1, 2),
            3 => {
                if self.span_v(x - 2, y - 1, 3) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x, y, 2)
                }
            }
            4 => self.span_v(x - 1, y, 2),
            6 => {
                if self.span_v(x - 2, y, 3) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x, y - 2, 2)
                }
            }
            8 => self.span_h(x - 1, y - 1, 2),
            9 => {
                if self.span_v(x - 1, y - 1, 3) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 1, y, 2)
                }
            }
            0xc => {
                if self.span_v(x - 1, y, 3) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 1, y - 2, 2)
                }
            }
            _ => self.block(x - 1, y - 1, 2, 2),
        }
    }

    /// 臂 2（`FUN_6f0f60d0` 逐值；3 格跨度族）。
    fn arm_2(&self, x: i64, y: i64, d: u32) -> ProbeOutcome {
        match d {
            1 => self.span_v(x - 1, y - 1, 3),
            2 => self.span_h(x + 1, y - 1, 3),
            3 => {
                if self.span_v(x - 2, y - 1, 4) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x + 1, y, 3)
                }
            }
            4 => self.span_v(x - 1, y + 1, 3),
            6 => {
                if self.span_v(x - 2, y + 1, 4) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x + 1, y - 2, 3)
                }
            }
            8 => self.span_h(x - 1, y - 1, 3),
            9 => {
                if self.span_v(x - 1, y - 1, 4) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 1, y, 3)
                }
            }
            0xc => {
                if self.span_v(x - 1, y + 1, 4) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 1, y - 2, 3)
                }
            }
            _ => self.block(x - 1, y - 1, 3, 3),
        }
    }

    /// 臂 3（`FUN_6f0f6420` 逐值；4 格跨度族）。
    fn arm_3(&self, x: i64, y: i64, d: u32) -> ProbeOutcome {
        match d {
            1 => self.span_v(x - 2, y - 2, 4),
            2 => self.span_h(x + 1, y - 2, 4),
            3 => {
                if self.span_v(x - 3, y - 2, 5) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x + 1, y - 1, 4)
                }
            }
            4 => self.span_v(x - 2, y + 1, 4),
            6 => {
                if self.span_v(x - 3, y + 1, 5) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x + 1, y - 3, 4)
                }
            }
            8 => self.span_h(x - 2, y - 2, 4),
            9 => {
                if self.span_v(x - 2, y - 2, 5) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 2, y - 1, 4)
                }
            }
            0xc => {
                if self.span_v(x - 2, y + 1, 5) == ProbeOutcome::Blocked {
                    ProbeOutcome::Blocked
                } else {
                    self.span_h(x - 2, y - 3, 4)
                }
            }
            _ => self.block(x - 2, y - 2, 4, 4),
        }
    }
}

impl ProbeBackend for WalkabilityProbe<'_> {
    fn probe(&mut self, mode: u16, direction_bits: u32, cell: (i64, i64)) -> ProbeOutcome {
        let (x, y) = cell;
        match mode {
            0 => ProbeOutcome::ArmUnproven, // FUN_6f0f5ba0 体未 dump
            1 => self.arm_1(x, y, direction_bits),
            2 => self.arm_2(x, y, direction_bits),
            3 => self.arm_3(x, y, direction_bits),
            _ => ProbeOutcome::Blocked, // 两壳 default→返 0
        }
    }
}

/// 空探针后端（只重放探针几何不触格面；测试/审计用）。
#[derive(Default)]
pub struct RecordingProbe {
    /// 探针几何带（mode, dir_bits, cell, 结局）顺序追加。
    pub calls: Vec<(u16, u32, (i64, i64), ProbeOutcome)>,
    /// 逐格结局表（缺省=Blocked；键=(col,row)）。
    pub cell_results: std::collections::BTreeMap<(i64, i64), ProbeOutcome>,
    /// 探针级覆写表（键=探针点格；命中优先于块求值——访问序钉值脚本面）。
    pub probe_overrides: std::collections::BTreeMap<(i64, i64), ProbeOutcome>,
}

impl RecordingProbe {
    pub fn with_cells(cells: impl IntoIterator<Item = ((i64, i64), ProbeOutcome)>) -> Self {
        Self {
            calls: Vec::new(),
            cell_results: cells.into_iter().collect(),
            probe_overrides: std::collections::BTreeMap::new(),
        }
    }

    fn cell(&self, c: (i64, i64)) -> ProbeOutcome {
        self.cell_results
            .get(&c)
            .copied()
            .unwrap_or(ProbeOutcome::Blocked)
    }

    /// 跨度/块原语（供 RecordingProbe 重放臂几何；与 `WalkabilityProbe`
    /// 同映射）。
    fn span_probe(&self, x: i64, y: i64, count: i64, vertical: bool) -> ProbeOutcome {
        let mut out = ProbeOutcome::Pass;
        for i in 0..count {
            let c = if vertical { (x, y + i) } else { (x + i, y) };
            match self.cell(c) {
                ProbeOutcome::Pass => {}
                ProbeOutcome::Blocked => return ProbeOutcome::Blocked,
                _ => out = ProbeOutcome::Undetermined,
            }
        }
        out
    }

    fn block_probe(&self, x: i64, y: i64, cx: i64, cy: i64) -> ProbeOutcome {
        let mut out = ProbeOutcome::Pass;
        for r in 0..cy {
            for c in 0..cx {
                match self.cell((x + c, y + r)) {
                    ProbeOutcome::Pass => {}
                    ProbeOutcome::Blocked => return ProbeOutcome::Blocked,
                    _ => out = ProbeOutcome::Undetermined,
                }
            }
        }
        out
    }

    fn arm(&self, mode: u16, x: i64, y: i64, d: u32) -> ProbeOutcome {
        // 臂几何三族（与 WalkabilityProbe 同表；此处只为几何重放）。
        match mode {
            1 => match d {
                1 => self.span_probe(x - 1, y - 1, 2, true),
                2 => self.span_probe(x, y - 1, 2, false),
                3 => {
                    if self.span_probe(x - 2, y - 1, 3, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x, y, 2, false)
                    }
                }
                4 => self.span_probe(x - 1, y, 2, true),
                6 => {
                    if self.span_probe(x - 2, y, 3, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x, y - 2, 2, false)
                    }
                }
                8 => self.span_probe(x - 1, y - 1, 2, false),
                9 => {
                    if self.span_probe(x - 1, y - 1, 3, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 1, y, 2, false)
                    }
                }
                0xc => {
                    if self.span_probe(x - 1, y, 3, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 1, y - 2, 2, false)
                    }
                }
                _ => self.block_probe(x - 1, y - 1, 2, 2),
            },
            2 => match d {
                1 => self.span_probe(x - 1, y - 1, 3, true),
                2 => self.span_probe(x + 1, y - 1, 3, false),
                3 => {
                    if self.span_probe(x - 2, y - 1, 4, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x + 1, y, 3, false)
                    }
                }
                4 => self.span_probe(x - 1, y + 1, 3, true),
                6 => {
                    if self.span_probe(x - 2, y + 1, 4, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x + 1, y - 2, 3, false)
                    }
                }
                8 => self.span_probe(x - 1, y - 1, 3, false),
                9 => {
                    if self.span_probe(x - 1, y - 1, 4, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 1, y, 3, false)
                    }
                }
                0xc => {
                    if self.span_probe(x - 1, y + 1, 4, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 1, y - 2, 3, false)
                    }
                }
                _ => self.block_probe(x - 1, y - 1, 3, 3),
            },
            3 => match d {
                1 => self.span_probe(x - 2, y - 2, 4, true),
                2 => self.span_probe(x + 1, y - 2, 4, false),
                3 => {
                    if self.span_probe(x - 3, y - 2, 5, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x + 1, y - 1, 4, false)
                    }
                }
                4 => self.span_probe(x - 2, y + 1, 4, true),
                6 => {
                    if self.span_probe(x - 3, y + 1, 5, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x + 1, y - 3, 4, false)
                    }
                }
                8 => self.span_probe(x - 2, y - 2, 4, false),
                9 => {
                    if self.span_probe(x - 2, y - 2, 5, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 2, y - 1, 4, false)
                    }
                }
                0xc => {
                    if self.span_probe(x - 2, y + 1, 5, true) == ProbeOutcome::Blocked {
                        ProbeOutcome::Blocked
                    } else {
                        self.span_probe(x - 2, y - 3, 4, false)
                    }
                }
                _ => self.block_probe(x - 2, y - 2, 4, 4),
            },
            _ => ProbeOutcome::Blocked,
        }
    }
}

impl ProbeBackend for RecordingProbe {
    fn probe(&mut self, mode: u16, direction_bits: u32, cell: (i64, i64)) -> ProbeOutcome {
        let outcome = if let Some(o) = self.probe_overrides.get(&cell) {
            *o
        } else {
            match mode {
                0 => ProbeOutcome::ArmUnproven,
                m @ (1 | 2 | 3) => self.arm(m, cell.0, cell.1, direction_bits),
                _ => ProbeOutcome::Blocked,
            }
        };
        self.calls.push((mode, direction_bits, cell, outcome));
        outcome
    }
}
