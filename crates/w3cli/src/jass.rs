//! `w3cli jass` —— JASS 脚本检查（w3jass 前端）与装载执行（w3jassvm）。

use std::path::Path;
use w3mpq::Archive;

/// 引擎装载序的逆序（先命中先生效）：补丁包最优先——1.26 实际生效的
/// Scripts/* 是补丁版（1.24+ 的 hashtable/UserData 等 native 只在那里），
/// 只读 war3.mpq 会拿基础包旧 API 面
const MPQ_CHAIN: &[&str] = &["War3Patch.mpq", "war3xlocal.mpq", "war3x.mpq", "war3.mpq"];

/// 按链序读生效版本的游戏脚本（基础包句柄兜底：链上包缺失/无此名时）。
/// coverage 子命令共用同一条链——两处各自维护装载序必然漂移
pub(crate) fn read_effective(game: &Path, name: &str, war3: &Archive) -> Result<Vec<u8>, String> {
    for m in MPQ_CHAIN {
        let p = game.join(m);
        if !p.is_file() {
            continue;
        }
        let Ok(a) = Archive::open(&p) else {
            continue;
        };
        if let Ok(d) = a.read(name) {
            return Ok(d);
        }
    }
    war3.read(name).map_err(|e| format!("读前奏 {name}: {e}"))
}

/// JASS 脚本检查：.j/.ai 直接读；归档则按名取成员（默认 war3map.j）。
/// 有诊断逐条打印（pjass 风格 行号+消息），全净则打印语料统计。
/// `--game` 给出时再做类型检查并装载执行（全局初始化 + 可选 `--run` 入口）
pub(crate) fn run(
    path: &Path,
    name: &str,
    game: Option<&Path>,
    run: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let is_file = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("j") || e.eq_ignore_ascii_case("ai"));
    let src = if is_file {
        std::fs::read_to_string(path)?
    } else {
        let arc = Archive::open(path)?;
        // 保护图兼容：根名不在时试引擎的备用查找路径 scripts\ 前缀
        // （DotA 6.83d：条目挂 scripts\war3map.j，密钥用裸名——read 内建回退）
        let effective = if arc.find(name).is_none() {
            let alt = format!("scripts\\{name}");
            if arc.find(&alt).is_some() {
                alt
            } else {
                name.to_string()
            }
        } else {
            name.to_string()
        };
        let d = arc
            .read(&effective)
            .map_err(|e| format!("读取 {effective}: {e}"))?;
        String::from_utf8(d).map_err(|_| format!("{effective} 非 UTF-8"))?
    };
    let prog = match w3jass::parse(&src) {
        Ok(p) => p,
        Err(diags) => {
            for d in &diags {
                eprintln!("{name}:{d}");
            }
            return Err(format!("{} 条语法诊断", diags.len()).into());
        }
    };
    let s = prog.stats();
    println!(
        "解析通过：类型 {} 原生 {} 函数 {} 全局 {} 局部 {} 语句 {}",
        s.types, s.natives, s.functions, s.globals, s.locals, s.stmts
    );

    if let Some(game) = game {
        let war3 = Archive::open(game.join("war3.mpq"))?;
        let ai_like = (is_file
            && path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("ai")))
            || name.ends_with(".ai");
        // 引擎装载顺序：.j 配 common.j+Blizzard.j；AI 脚本配 common.j+common.ai。
        // 目标本身就是前奏一员时（如直接查 Blizzard.j）跳过该前奏，否则自我重复定义
        let prelude_names: &[&str] = if ai_like {
            &["Scripts\\common.j", "Scripts\\common.ai"]
        } else {
            &["Scripts\\common.j", "Scripts\\Blizzard.j"]
        };
        let target_is = |pn: &str| {
            is_file
                && path
                    .file_name()
                    .is_some_and(|f| f.eq_ignore_ascii_case(pn.rsplit('\\').next().unwrap_or(pn)))
        };
        let mut unit: Vec<w3jass::Program> = Vec::new();
        let mut used = 0;
        for pn in prelude_names {
            if target_is(pn) {
                continue;
            }
            let d = read_effective(game, pn, &war3)?;
            let src = String::from_utf8(d).map_err(|_| format!("{pn} 非 UTF-8"))?;
            unit.push(w3jass::parse(&src).map_err(|ds| format!("前奏 {pn} 语法诊断 {ds:?}"))?);
            used += 1;
        }
        unit.push(prog);
        let diags = w3jass::check(&unit);
        if diags.is_empty() {
            println!("类型检查通过（{used} 个前奏 + 目标）");
            // 装载执行：引擎行为 = 先全局初始化，再按需调入口函数
            let mut it = w3jassvm::Interp::new();
            it.load(&unit);
            it.init_globals()
                .map_err(|e| format!("全局初始化失败：{e}"))?;
            println!(
                "全局初始化完成：{} 个全局，原生调用 {} 次，燃料余 {}",
                it.stats().globals_init,
                it.stats().native_calls,
                it.fuel_remaining()
            );
            if let Some(entry) = run {
                it.call(entry)
                    .map_err(|e| format!("执行 {entry} 失败：{e}"))?;
                println!("执行 {entry} 完毕，燃料余 {}", it.fuel_remaining());
            }
            let top = it.top_natives(8);
            if !top.is_empty() {
                let fmt: Vec<String> = top.iter().map(|(n, c)| format!("{n}×{c}")).collect();
                println!("原生 top：{}", fmt.join("  "));
            }
        } else {
            let label = if is_file {
                path.display().to_string()
            } else {
                name.to_string()
            };
            for d in &diags {
                eprintln!("{label}:{d}");
            }
            return Err(format!("{} 条语义诊断", diags.len()).into());
        }
    }
    Ok(())
}
