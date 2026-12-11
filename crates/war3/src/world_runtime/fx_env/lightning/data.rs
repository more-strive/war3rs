//! 闪电管理器·LightningDataTable SLK 装载与 LightningRecord 记录（`0x8c` B 记录；
//! 2026-12-11 自 `lightning.rs` 外移）。

use super::*;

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
