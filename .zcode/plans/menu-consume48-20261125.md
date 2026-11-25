# 任务记录：菜单台账第 48 轮——GEOA 静态色→色基 RGB 施加消费刀

日期：2026-11-25。基点 main `42eaa66a`（=origin/main）。零 REA job；消费=e0303.md 运行期增补（第 47 轮探针班）+E-0235 刀8 解析。

## 证据契约（预登记）

- **运行期实证（E-0303 运行期注记）**：TL gidx4 / TR gidx0 的色基条目 bgra=(193,193,193,255)=其 GEOA 静态色 0.7569×255——**静态色被施加进色基条目 RGB**；A=0xff（该两件无 KGAO 轨=无 b710 写=ae10 缺省 A ✓）。
- **量化**：E-0303① FUN_6f77b7a0 同式 `clamp[0,1]→(v*255+512)>>14`（=本仓 `quantize_byte`）；MainMenu3d gs5 静态色 (0.5059,0.7961,0.9961)→预期条目 [129,203,254]（floor 级锚：0.5→127）。
- **施加门**：flags&0x2（色记录形）；flags=0 语料全白（第 46 轮语料锚）⇒ 与缺省白不可分。基.A 单路施加政策不变（第 44/46 轮登记）。
- **消费端**：GL_MODULATE 语义（E-0274③+E-0303⑥ TexEnv 恒 MODULATE）=终色=texel.rgb×基色/255；shader 逐部件基色 uniform 注入。
- **缺省**：无 GEOA/flags=0/缺省色白 → [255;3]=恒等（FUN_6f12ae10）。

## 刀面

1. `render/geoset_anim.rs`：`GeosetAlpha` 增 `base_rgb: Option<[u8;3]>`（build 时 flags&0x2→Some(quantize_byte 逐分量)）；`base_color_at(part)->[u8;3]`（None→[255;3]）。
2. `render/model3d.rs`：BGL +binding 3（uniform/FRAGMENT）；`part_colors: Vec<wgpu::Buffer>`（逐部件 16B [r,g,b,1.0]×f32/255）；三处 bind group（part_binds 循环/mk_instance_bg/write_instance_uniforms 重建）齐 binding 3；shader +binding 3 `base_col: vec4f`，fs=`vec4f(texel.rgb*base_col.rgb, texel.a)`+注释引证。
3. 测试：geoset_anim 合成锚（flags=2 color=[0.5,1.0,0.0]→[127,255,0]；flags=0→白）+语料锚扩展（MainMenu3d gs5→[129,203,254]、TL_V1 gs4/TR_V1 gs0→[193,193,193]、gs14 白→白）；既有套件零改。

## 验收预期（预登记）

- 新测试绿+既有全绿；全量门 EXIT=0（2938+新增测试数）。
- 行为变更=受 tint 部件着色（MainMenu3d 蓝/绿件、TL/TR 灰件、exp 蓝紫绿件）；穹顶 gs14 白=上带三格读数不变预期。

## 验证结果（回填）

- 定向：`--lib` 582/0 + geoset_anim_e0235 6/0（合成色基锚+语料锚扩展真档跑通）。
- **全量门**：`war3rs.ps1 test` **EXIT=0，289 套件 2938/0**（新增断言并入既有
  测试函数⇒数量不变；GPU 套件运行期编译 shader=管线构建验证；日志
  `.local/fullgate48.log`）。workspace 预热第 1 轮即收敛（上轮 57 轮教训生效）。
- 坑实录：①锚差一——文件存 f32 略低于十进制 129/255，floor 级量化真值=
  [128,203,253] 而非十进制四舍五入 [129,203,254]（引擎 FUN_6f77b7a0 同式
  f32 运算逐位等价⇒修正锚为计算值）；②part_binds 循环 part=&MeshPart
  误用作索引——enumerate 取下标。

## 落码范围

5 文件：geoset_anim.rs（base_rgb/base_color_at/COLOR_RGB_DEFAULT）+
model3d.rs（BGL binding 3/part_colors 缓冲/三处 bind group/shader 调制+注释
合并勘正）+geoset_anim_e0235.rs（合成+语料锚）+任务记录+台账。行为变更=
受 tint 部件着色（MainMenu3d 蓝/绿件、TL/TR 193 灰件、exp 蓝紫绿件；穹顶白
不受影响——上带读数预期不变）。
