# 世界模型材质帧动画续接

基准 War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2、Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 已核对。消费 E-0303 契约 7/8/10（KMTF、KMTA）、E-0307 事实⑦与 E-0274③（合成 alpha）、E-0302（活动序列帧域）。零新 REA job。

世界场景 ModelFace 保留当前队色和替换纹理解析；登记翻页候选。渲染器按当前活动序列和帧时间求出 KMTF、KMTA 与 KGAO 合成值。贴图槽或采样包围变化时同步更新实例绑组，并在实例缓冲增长后保留当前生效绑定。验证用非零起点序列，检查未扩容和扩容后的 GPU 像素，以及透明度与 KGAO 的合成。世界骨骼入口保持当前序列驱动，TXAN 的姿态和共享 UV 流尚待统一。

## 实现与验证

- WorldScene::ensure_model 使用同一个模型读取闭包支持地图优先、替换纹理和队色。世界专用网格构建复用 LayerAnimTable 对 KMTF/KMTA 采样，在原静态贴图表之后附加候选。世界材质帧时间按现有活动序列起终点换算。离屏把末帧 275ms 传入渲染器。
- 模型渲染器复用 frame_alpha、原 GLSL 对应的片元 alpha 测试和现有 GEOA 可见门。翻页更新两种绘制绑组的视图与 wrap。构建、缓冲扩容和翻页统一复用 instance_material_bind。绑定范围与颜色缓冲同源。
- WARP 回归使用序列区间 [2000,3000]。测试在相对 0/500/750/1100ms 验证纹理变化、KMTA×KGAO alpha、实例段容量增长后绑定，以及序列循环回到第一帧。定向实际通过 29 项（menu_layer_flipbook_e0303 10、menu_layer_alpha_e0303 4、render_frame3d 13、world_scene_threemaps_e0282 2）。game_client cargo check 通过。全量未跑（多窗口令）。
- 真实 DotA 近卫离屏与天灾窗口直进。装入 158 个模型变体、纹理失败 0，离屏提交 5299 个实例与 447/173 条材质命令，窗口呈现 12 帧。日志 .local/world-material-animation。真图测开局帧链，翻页与半透明像素使用定向 WARP 样例验收。

## 尚待接入

- 悬崖投影的几何和硬件状态沿用 E-0300 增补九至十一。增补三十后续的 render-skirt17/18-ev 已确认 FUN_6f73fb90→FUN_6f73fe30 和尾四站：平滑、混合、羽化、脏块分派。待将该动态掩码源与 terrain_fog_mask 生成、纹理上传和投影 draw 合帧。war3map.shd 与实际视域 B 缓冲各用其证据载荷。
- 昼夜模型回调输入与 E-0313 帧宿主已有边界，待产生实际世界灯项并接地形和模型。
- E-0291 Q2_APPEND_KEY_SOURCES 已确认水体、模型和其他对象提交记录的不同主键来源。世界实例仍等待其渲染对象 +0x120 键和同键距离的供给。
- E-0313 E3 的脚本特效仍需模型实例、宿主挂点与动画时长采样后接销毁状态。核对发现点位特效的 native 当前只写地面高 0，接线时应取已登记的地面高度源。TXAN 的姿态 UV 更新、逐实例材质序列和 KGAC 动态颜色仍待接。
