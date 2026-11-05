//! 验收记录器（真人链第 4 条基建，第一百六十九刀）：serve 侧全量事件
//! 台账（TSV）。acceptance 真人链要求「记录每项操作、拒绝和网络流」——
//! 采点全部挂在 [`super::sim::sim_loop`] 的既有汇流处，只旁听不判定：
//! 进出场/认座（Join/Leave，含被拒加入）、逐令提交（C）、受理拒绝（R，
//! submit_seq 逐条）、生效期拒绝（A，迟到族）、「来自未来的 ack」门（K）、
//! 周期帧账（F：sent/lagged/keyframe 累计）、终局（O）。
//!
//! 格式：每行一事件，制表符分隔；首列 kind，次列 tick（模拟时主键），
//! 第三列 wall_ms（服务端启动起墙钟——台账是报告面，墙钟不进模拟，
//! §5.5 口径；进出场本就是连接事件，墙钟是其本源时基）。
//!
//! 可靠性：IO 失败（开档/写盘）降级为空台账——验收取证失效打日志，
//! 绝不反向影响对局。冲刷：F 行（默认 200 tick = 10s 游戏时）与 O 行
//! 落盘时 flush；中途崩溃最多丢一个 F 周期。
use std::io::Write as _;

pub(super) struct Ledger {
    file: Option<std::io::BufWriter<std::fs::File>>,
    wall: std::time::Instant,
    /// 周期帧账累计（F 行写出后清零）
    frames: (u64, u64, u64),
    last_f: u32,
}

/// F 行周期（tick）：10s 游戏时
const FRAME_EVERY: u32 = 200;

impl Ledger {
    /// 打开 `<dir>/ledger.tsv`；`None` = 不记录（默认）。目录不存在自动建
    pub(super) fn open(dir: Option<&std::path::Path>) -> Self {
        let Some(dir) = dir else {
            return Self::off();
        };
        match std::fs::create_dir_all(dir)
            .and_then(|_| std::fs::File::create(dir.join("ledger.tsv")))
            .map(std::io::BufWriter::new)
        {
            Ok(file) => {
                let mut l = Self {
                    file: Some(file),
                    wall: std::time::Instant::now(),
                    frames: (0, 0, 0),
                    last_f: 0,
                };
                l.line("# w3net 验收台账：kind\\ttick\\twall_ms\\t载荷列（J/L/C/R/A/K/F/O，见 server/ledger.rs 文档）");
                l
            }
            Err(e) => {
                eprintln!("验收台账打开失败（对局不受影响）：{e}");
                Self::off()
            }
        }
    }

    fn off() -> Self {
        Self {
            file: None,
            wall: std::time::Instant::now(),
            frames: (0, 0, 0),
            last_f: 0,
        }
    }

    fn line(&mut self, s: &str) {
        if let Some(f) = self.file.as_mut() {
            if writeln!(f, "{s}").is_err() {
                // 写盘死（磁盘满/被删）——静默降级；开档时已可观测
                self.file = None;
            }
        }
    }

    fn head(&self, kind: &str, tick: u32) -> String {
        format!("{kind}\t{tick}\t{}", self.wall.elapsed().as_millis())
    }

    /// 入座成功（rejoin = 认回原座）
    pub(super) fn join(
        &mut self,
        tick: u32,
        player: u8,
        name: &str,
        spectator: bool,
        rejoin: bool,
    ) {
        self.line(&format!(
            "{}\tplayer={player}\tname={name}\tspec={spectator}\trejoin={rejoin}",
            self.head("J", tick)
        ));
    }

    /// 被拒加入（名册外/槽被占/满员/令牌不符——reason 为日志同款短语）
    pub(super) fn join_refused(&mut self, name: &str, reason: &str) {
        self.line(&format!(
            "{}\tname={name}\treason={reason}",
            self.head("Jf", 0)
        ));
    }

    pub(super) fn leave(&mut self, tick: u32, player: u8, name: &str) {
        self.line(&format!(
            "{}\tplayer={player}\tname={name}",
            self.head("L", tick)
        ));
    }

    /// 逐令提交（一条命令一行——「记录每项操作」的原子单位）
    pub(super) fn cmd(&mut self, tick: u32, player: u8, seq: u64, order: &w3proto::Order) {
        self.line(&format!(
            "{}\tplayer={player}\tseq={seq}\torder={order:?}",
            self.head("C", tick)
        ));
    }

    /// 受理拒绝（submit_seq 返回逐条）
    pub(super) fn reject(&mut self, tick: u32, player: u8, reject: &w3server::Reject) {
        self.line(&format!(
            "{}\tplayer={player}\tcode={:?}\treject={reject:?}",
            self.head("R", tick),
            reject.code()
        ));
    }

    /// 生效期拒绝（迟到族：目标已亡/越界——命令合法不等于能执行）
    pub(super) fn apply_err(&mut self, tick: u32, player: u8, code: w3proto::RejectCode) {
        self.line(&format!(
            "{}\tplayer={player}\tcode={code:?}",
            self.head("A", tick)
        ));
    }

    /// 「来自未来的 ack」门（坏客户端信号，不进受理）
    pub(super) fn future_ack(&mut self, tick: u32, player: u8, ack: u32) {
        self.line(&format!(
            "{}\tplayer={player}\tack={ack}",
            self.head("K", tick)
        ));
    }

    /// 帧投递三计数（deliver 逐消息累计）
    pub(super) fn frame_sent(&mut self) {
        self.frames.0 += 1;
    }

    pub(super) fn frame_lagged(&mut self) {
        self.frames.1 += 1;
    }

    pub(super) fn frame_keyframe(&mut self) {
        self.frames.2 += 1;
    }

    /// 周期帧账：到周期写出 F 行并冲刷（唯一的常规 flush 点）
    pub(super) fn maybe_frames(&mut self, tick: u32) {
        if tick.wrapping_sub(self.last_f) >= FRAME_EVERY {
            self.last_f = tick;
            self.line(&format!(
                "{}\tsent={}\tlagged={}\tkeyframes={}",
                self.head("F", tick),
                self.frames.0,
                self.frames.1,
                self.frames.2,
            ));
            if let Some(f) = self.file.as_mut() {
                let _ = f.flush();
            }
            self.frames = (0, 0, 0);
        }
    }

    /// 终局行（winner 首现）：写出并冲刷——整局的收口证据
    pub(super) fn over(&mut self, tick: u32, winner: u8, hash: u64) {
        self.line(&format!(
            "{}\twinner={winner}\thash={hash:016x}",
            self.head("O", tick)
        ));
        if let Some(f) = self.file.as_mut() {
            let _ = f.flush();
        }
    }
}
