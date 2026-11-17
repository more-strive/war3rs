# 2026-11-17 E-0244 hitwalk 收口消费刀（dev-gndx-groups 续窗·刀11）

## 目标

E-0244 未决① 销案（123b5029 hitwalk 班）的消费承载：`glue::mousehit`
增补⑧命中定位模型段（分层委托定谳入档入码）。

## 证据契约

- 原版输入：子命中区记录（0x18 步子表运行期结构）+归一域四至+扫描标志。
- E-ID：E-0244 增补 n..p（FUN_6f0cb000 扫描体/6f185b60 子测试/6f139360
  判定核/6f0a19d0 基座/6f0a35b0 Button 槽10/6f18fd70 子域矩阵）；零新
  REA job。
- 输出/副作用：mousehit.rs ⑧段（常量族+normalize_child_coords+
  scan_child_hit_table+模块头/candidates_from_layout 注记改写）。
- 定向验收：lib mousehit 8/8+回归族。
- 未决差异：子表构建写方（运行期面）；FUN_6f139360 判定核逐句；hover
  事件覆写带（E-0244 未决②-⑥原样）。

## 资源/REA 依赖

零新 REA job；语料不触。

## 验证结果（实际输出）

cargo test -p war3 --lib mousehit 8/8（新增 hitwalk_normalize_and_scan：
归一三态+扫描门四臂+首命中即返+锚常量域）；回归 input_mouse_click 2/
mousehit_e0244 4 全绿；check --all-targets 零错误。
