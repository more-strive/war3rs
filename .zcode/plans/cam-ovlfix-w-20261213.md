# CAM-OVLFIX-W 任务记录（2026-12-13，overlay 真源改载＋alpha 色洗呈现窗，battle 台账 **R291**〔开工实读前沿 R290＝CAM-OVLSRC-W 38e8e7ab 本班顺延零撞号〕）

## 目标

落 R290 修复面：OverlayFace 装载源改 w3e 角面 rec 域（wpm 寻路图误绑勘正消费）＋纯色 alpha 色洗混合呈现。

## 证据 ID / 依赖

- R290（38e8e7ab）：覆盖源＝ctx+0x17c 角点 u32 数组（w3e 角面域）按 4×12B 拆位模板；wpm=寻路图误绑。
- **ev30-c**（read_bytes 0x6fa581e0/e4/e8）：拆位模板实值＝mask [1,2,4,8]、value [0x000000ff,0x0000ff00,0xff000000,0x00ff0000]、shift [0,8,24,16]、白旗＝任一提取字节&0x40。
- E-0252 勘正 1/③（色表 DAT_6fb6a558 8 色＋α表 DAT_6fa54518 {0x40,0x80,0xc0,0xff}）＋E-0234 档 1/2=Alpha。
- R269 黑覆根因（blend:None 不透明）。

## 落码（三件）

1. `terrain_overlay/mesh.rs`：OverlayFace::from_map_file 装载源改 **w3e 角面 rec0 模板拆位**——逐 tile CornerRecordLoad::from_w3e→rec0→`b0=rec0&0xff/b1=(rec0&0xff00)>>8/b2=(rec0&0xff000000)>>24/b3=(rec0&0x00ff0000)>>16`；白旗=任一 b&0x40→base=0；覆盖字节=base|b1|b2|b3（tile 域 128×128）；wpm 读取/维度等式/DEBUG 探针全退役。
2. `terrain_overlay/gpu.rs`：管线 blend None→**alpha**（color=SrcAlpha,OneMinusSrcAlpha/Add；alpha=One,OneMinusSrcAlpha/Add）＝α表消费（R269 黑覆根因修复）。
3. `windowed.rs`：门控改接入（overlay_gpu 按 plan 构建；纯色 payload 空表）＝R270 契约「真纹理档在场时随其接入」的纯色域等价形（TileSlot 档作废后＝真覆盖域源在场即接入）。
4. `mesh.rs` 纯色类=声明形 **class 0**（色表黑＋α 0x40=25% 暗洗＝war3 地面拼接观感；引擎类实参=未决②沿留）。

## 验证（定向；全量未跑〔多窗口令〕）

- 修复驱动 GPU 读回（白 0.0% 维持；R283/R287「HUD 白字≈4%」归因一并勘正＝近处白垫树）＋**overlay 色洗层呈现**：类 0 暗洗＝war3 地面拼接观感（之前 b%4 类=饱和绿蓝图格＝类实参未决②的活证）；SCENE-OVERLAY buckets=16（真覆盖域全谱：桶 1..15 组合域＋16 水面特桶 229,376 子格＋skip 128 崖/边）。
- lib **1128/1128**＋camera_tick 10/10＋battle_camera_fog 6/6＋render_team_color_e0279 **22/22**＋rustfmt 三件幂等＋check EXIT=0。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读（像素统计＋GPU 读回）。

## 班中实录

- R290 face 修正的连续消费：本窗直接落 w3e 域装载（无 TileSlot 走形）。
- wpm 探针/维度等式退役＝误绑面拔除；SCENE-OVERLAY 行桶数 4→16＝真覆盖域谱。
- 首验 b%4 类=饱和绿蓝图格（未决②活证）→声明类 0 暗洗＝观感对齐（类实参沿留）。

## 沿留移交（R292 起）

1. 引擎类实参（未决②）取证＝per-bucket alpha 类面定谳（饱和类活证在案）。
2. Blight 变体切换（E-0259/E-0278 域）＋tileset 映射表（R289 沿留）。
3. replaceable 1/2 队色 per-instance 施加（R286 设计沿留）。
4. R279 清单余项。
