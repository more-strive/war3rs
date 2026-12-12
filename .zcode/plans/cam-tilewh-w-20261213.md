# CAM-TILEWH-W 任务记录（2026-12-13，俯视白块源定位诊断窗，battle 台账 **R283**〔开工预取 R282＝班中 WSIM-EV21 b5c82d79 先落库保号＝让号实取 R283；现读前沿 R282 本班顺延〕）

## 目标

R281 俯视帧 19.2% 纯白 tile 面的源定位（取证诊断刀，零行为改动）：白来自纹理内容/混合档/还是其他渲染层。

## 证据 ID / 依赖（查库先行，零新 REA job）

- E-0300 增补四 O 班（fmt=混合档表钉值：fmt0→Opaque=(ONE,ZERO)、fmt2→Alpha=(SRC_ALPHA,ONE_MINUS_SRC_ALPHA)）＋E-0234 m 表（BLEND_SRC/DST_E0234 六档；双表同源互证在档）＝凸组合论证权威（Alpha 档=凸组合不可能超 max(src,dst)→白不可出自深色纹理混合）。
- E-0235/E-0252 链（payload=BLP 解码 Rgba8）＋terrain_art.rs 结构化拒（errors 非空即拒构建=无静默白垫）＝「白非缺纹理」的先验。
- R281 读数（pano-after 白 19.2%）＝本刀输入。

## 诊断读数（临时探针七件全回滚；windowed.rs/terrain.rs/terrain_geoset_gpu.rs 与 HEAD 逐字节同）

1. **payload 指纹**（DEBUG-TILESTATS，9 槽全读）：Cdrt/Cdrd/Cvin/Cgrs/Clvg/Zvin/Zbks/Ndrd/Arck 均色全深色系（RGB 均值 (0..93,45..106,0..57)）、nearwhite ≤0.008%、**alpha 均值 130–232（真实层混合值）**＝白非纹理内容。
2. **fmt 分组隔离**（DEBUG-FMTSPLIT：emission_fingerprint 2919 发射＝fmt0 1024/fmt2 1895，逐连续游程 draw_range 隔离读回）：**fmt0 组白 0.00%（nonblack 62.26%）／fmt2 组白 0.00%（nonblack 58.35%）**——两组单独渲染均无白。
3. **凸组合论证**：fmt2=Alpha 档=凸组合（dst=src·a+dst·(1−a)≤max(src,dst)），深色纹理任意层堆叠不可能产生 255 白；加色档不可达（计划值 Alpha）。
4. **帧面分离**（GPU 读回 present 前字节）：地形专用帧（无 HUD/splat，osframe/winframe 同）**白 0.0%**；正常帧 splats=None **白 4.1%**（=HUD 控制台白字面）；正常帧全量 **白 19.2%**。
5. **定谳**：**白块主源=splat GPU 条带（≈15%）**，次源=HUD 控制台白字（≈4%）；地形纹理/混合档/发射面全清白。splat 白面=下一取证/写码刀对象（splat_draw/splat_host 纹理与颜色源域——E-0332 增补十六/SPLAT-W5b/E-0313 SPLAT-STRIP 证据族）。

## 验证（定向；全量未跑〔多窗口令〕）

- 回滚后干净树：cargo build EXIT=0＋`cargo test -p war3 --lib` 1128/1128（首跑红 1＝并行窗编译竞争环境面，复跑全绿照实登记）＋触及件与 HEAD 逐字节同（探针零净差）。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读（像素统计＋GPU 读回；PNG/bin 落 .local 不入仓）。

## 沿留移交（R284 起）

1. **splat GPU 条带白面**（≈15% 主源）：splat_draw/splat_host 纹理槽与颜色源取证＋修复候选（SplatColorInputs::LOCAL_MISCDATA 色源/纹理缺失白垫路径）＝下一刀首选。
2. HUD 白字面（≈4%）：String 面（CSimpleRender 字形）沿留旧项同域（控制台文字渲染保真）。
3. R279/R281 清单原样（overlay 真纹理档/九点权重带/Tick 提交臂写回位/采样器域外/PrintWindow 伪影面）。
