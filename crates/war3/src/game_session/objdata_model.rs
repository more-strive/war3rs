//! 对象数据只读模型（E-0229：ObjectDataOutcome/ObjectDataSlot/MapObjectData 七槽+PendingItem/pending_items 登记表）。
// ===== 对象数据只读模型（E-0229 增补四/五/六 消费；2026-11-14 对象数据刀） =====
//
// 映射契约单一源=`crate::objdata`（w3u 族文件侧字段级转录 + 辅对门双假设
// 裁决 [`crate::objdata::parse_object_file_auto`] + 语料钉值门表
// [`crate::objdata::CORPUS_AUX_GATE`]）。本节只做会话层装配：按描述符表
// 七扩展名全探查（缺档=静默跳过=事实A12；在档=裁决入槽）。
//
// **只读边界**：apply/合入相（FUN_6f6e2c20/FUN_6f75b530 未逐体）不实现——
// 会话持有原始双表（原版/修改），不合并到标准库、不派生任何单位/技能行为
// （pending 在册）。
use super::*;

/// 对象数据槽位结局（在档三态 + 缺档）。
#[derive(Debug, Clone, PartialEq)]
pub enum ObjectDataOutcome {
    /// 缺档=静默跳过（事实A12：走查引擎对非必需对象族缺档静默跳过，非失败）。
    Absent,
    /// 双假设裁决命中（门按对象库类型=e0229 消费注记二；裁决面= objdata
    /// [`parse_object_file_auto`](crate::objdata::parse_object_file_auto)）。
    Loaded {
        /// 裁决命中的辅对门值。
        extended: bool,
        /// 双门同构命中（零修改条目形，门值不承载文件信息）。
        gate_indifferent: bool,
        file: Box<objdata::W3uFile>,
    },
    /// 在档但解析失败：结构化错误保留（引擎侧损坏文件失败面未证——不弃装、
    /// 不猜测，pending 在册）。
    ParseFailed(objdata::W3uParseError),
}

/// 对象数据槽位（一扩展名一槽；表序=objdata::DESCRIPTOR_RECORDS）。
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectDataSlot {
    /// 扩展名（含点；描述符表单一源）。
    pub ext: &'static str,
    /// 档案名（`"war3map"+ext`）。
    pub name: String,
    /// 在档字节长（`None`=缺档）。
    pub bytes_len: Option<usize>,
    pub outcome: ObjectDataOutcome,
}

impl ObjectDataSlot {
    /// 缺档槽（静默跳过语义，非错误）。
    pub fn absent(ext: &'static str) -> Self {
        ObjectDataSlot {
            ext,
            name: format!("war3map{ext}"),
            bytes_len: None,
            outcome: ObjectDataOutcome::Absent,
        }
    }

    /// 在档槽：字节 → 双假设裁决 → 结局（解析层纯函数，无档案依赖）。
    pub fn present(ext: &'static str, bytes: &[u8]) -> Self {
        let outcome = match objdata::parse_object_file_auto(bytes) {
            Ok(p) => ObjectDataOutcome::Loaded {
                extended: p.extended,
                gate_indifferent: p.gate_indifferent,
                file: Box::new(p.file),
            },
            Err(e) => ObjectDataOutcome::ParseFailed(e),
        };
        ObjectDataSlot {
            ext,
            name: format!("war3map{ext}"),
            bytes_len: Some(bytes.len()),
            outcome,
        }
    }
}

/// 地图对象数据存档（七槽全探查；只读模型）。
#[derive(Debug, Clone, PartialEq)]
pub struct MapObjectData {
    /// 七槽（表序=objdata::DESCRIPTOR_RECORDS：.w3u/.w3t/.w3a/.w3h/.w3q/.w3b/.w3d）。
    pub slots: Vec<ObjectDataSlot>,
}

impl MapObjectData {
    /// 从地图档案读七槽（探查名=`"war3map"+描述符表扩展名` 单一源；缺档=Absent，
    /// 在档=双假设裁决）。
    pub fn read_from(map: &mut MapArchive) -> Self {
        let slots = objdata::DESCRIPTOR_RECORDS
            .iter()
            .map(
                |rec| match map.read(format!("war3map{}", rec.ext).as_bytes()) {
                    Ok(bytes) => ObjectDataSlot::present(rec.ext, &bytes),
                    Err(_) => ObjectDataSlot::absent(rec.ext),
                },
            )
            .collect();
        MapObjectData { slots }
    }

    /// 按扩展名取槽（扩展名域=描述符表七项；域外 `None`）。
    pub fn slot(&self, ext: &str) -> Option<&ObjectDataSlot> {
        self.slots.iter().find(|s| s.ext == ext)
    }

    /// 按扩展名取已装载文件（`None`=缺档或解析失败）。
    pub fn loaded(&self, ext: &str) -> Option<&objdata::W3uFile> {
        match &self.slot(ext)?.outcome {
            ObjectDataOutcome::Loaded { file, .. } => Some(file),
            _ => None,
        }
    }

    /// 在档槽数（Loaded+ParseFailed；缺档不计）。
    pub fn present_count(&self) -> usize {
        self.slots.iter().filter(|s| s.bytes_len.is_some()).count()
    }
}

/// 未决/未支持面登记项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingItem {
    pub kind: PendingKind,
    pub what: &'static str,
}

/// 未决分类：Pending=证据在库但 headless 不可执行；Unsupported=引擎面未定谳，不得实现。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingKind {
    Pending,
    Unsupported,
}

/// 本刀全部未决/未支持面（显式清单，不散落注释）。
pub fn pending_items() -> &'static [PendingItem] {
    const ITEMS: &[PendingItem] = &[
        PendingItem {
            kind: PendingKind::Pending,
            what: "世界推进/Live 相位运行期对拍：Live 进入端口=live_state 观测门\
                   （advance_to_live：他机探针/可见对照/用户证言注入，本机自观测\
                   拒绝——E-0206 断点纪律+E-0104 环判据证伪）；真实 LiveObservation\
                   采集未做，采集后逐帧行为对拍沿留",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "war3map.j 完整 VM（编译器内环/执行器带/触发器=E-0211 未决②④⑤；\
                   名字构造点=未决⑦）：最小运行时已接（扫描+native 三态+\
                   GetHandleId 唯一体级），编译器执行不实现",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "common.j/blizzard.j 库脚本装载（FUN_6f1ef8b0，E-0211 交叉）：\
                   需安装根基档面，最小链不接",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "对局内命令域接入（netcmd 70 命令码面）：输入面=退出+暂停/恢复命令对\
                   （E-0213 面②），余显式 Unsupported",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "战役支 .w3n/.w3f（FUN_6f6ec610 w3f 走查壳未取证，E-0212 未决⑩）",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "录像支会话（FUN_6f2d8b50 装载入屏，E-0214 面另线）：分流显式拒绝",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "战斗规则/单位模拟：无证据不实现（任务边界）",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "TRIGSTR→wts 串表回落消费序（E-0212 未决⑤变形：wts 在档时消费序未取）",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "w3i 逐域字段语义（未决③余半+段字段 stride 语义）：raw 透出不猜",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "通道接收端派发环（E-0229 未决4：FUN_6f3119c0/FUN_6f311ae0 下游\
                   键→处理器注册表结构与泵站）：菜单 Play 请求接线止于装载分流\
                   前置，不建通道模型（发送值=函数指针入通道层为止）",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "安装根路径源支（FUN_6f76ed90 探测=E-0212 锚①/E-0229 ⑤ 同形，\
                   失败返 0）：headless 无安装根，Play 请求装载门位清位走\
                   Unsupported（引擎支证据在库、环境面不可执行）",
        },
        PendingItem {
            kind: PendingKind::Unsupported,
            what: "对象数据 apply/合入相（FUN_6f6e2c20 apply 相与 FUN_6f75b530\
                   合入体未逐体，e0229 未决10）：会话只读装载原始双表（原版/\
                   修改），不合并入标准库、不派生单位/技能行为",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "对象文件辅对门逐库实现（vt+0x14 七类虚实现未逐体，e0229\
                   增补六沿留）：门由语料钉值表（objdata::CORPUS_AUX_GATE：\
                   w3u/w3t/w3b 关、w3d/w3a 开）+双假设 auto 裁决承载；\
                   .w3h/.w3q 语料零样本",
        },
        PendingItem {
            kind: PendingKind::Pending,
            what: "对象文件在档但损坏的引擎失败面（未证）：headless 保留结构化\
                   错误（ObjectDataOutcome::ParseFailed 槽位）不弃装不猜测",
        },
    ];
    ITEMS
}
