//! 环境记账域测试：无读回 native——契约是**记账态直断**（multiboard 同规）。

use crate::Interp;

const NATIVES: &str = "
native SetWaterBaseColor takes integer red, integer green, integer blue, integer alpha returns nothing
";

fn load(src: &str) -> Interp<'static> {
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");
    it
}

#[test]
fn water_base_color_bookkeeping() {
    let it = load(
        "
function probe takes nothing returns nothing
    call SetWaterBaseColor(30, 60, 120, 255)
endfunction
function main takes nothing returns nothing
    call probe()
endfunction",
    );
    assert_eq!(it.env.water_base_color, [30, 60, 120, 255], "记账态直断");
}

#[test]
fn water_base_color_overwrite_wins() {
    let mut it = load(
        "
function probe takes nothing returns nothing
    call SetWaterBaseColor(1, 2, 3, 4)
    call SetWaterBaseColor(5, 6, 7, 8)
endfunction
function main takes nothing returns nothing
    call probe()
endfunction",
    );
    it.call("probe").expect("probe");
    assert_eq!(it.env.water_base_color, [5, 6, 7, 8], "后写胜");
}

#[test]
fn water_base_color_defaults_to_unset() {
    let it = load("function main takes nothing returns nothing\nendfunction");
    // 未设置 = 全 0 记档（默认水色属渲染层常识，VM 不伪造）
    assert_eq!(it.env.water_base_color, [0, 0, 0, 0]);
}
