//! Run with a war3 rlib from the repository and pass the map, installation
//! root, then the archive paths of both DNC models. See the evidence summary.
use std::path::Path;
use war3::loader::installroot::{hex_lower, Sha256};
use war3::mapload::MapArchive;
use war3::objdb::{EffectChain, EFFECTIVE_CHAIN};

fn digest(bytes: &[u8]) -> String {
    let mut digest = Sha256::new();
    digest.update(bytes);
    hex_lower(&digest.finalize())
}

fn read_asset(
    map: &mut MapArchive,
    install: &mut EffectChain,
    path: &str,
) -> Option<(&'static str, Vec<u8>)> {
    if map.contains(path.as_bytes()) {
        Some(("map", map.read(path.as_bytes()).unwrap()))
    } else {
        let hit = install.read_effective(path.as_bytes())?;
        Some((EFFECTIVE_CHAIN[hit.winner], hit.bytes))
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let map_path = args.next().expect("map path");
    let install_path = args.next().expect("install root");
    let mut args = args.peekable();
    let unit_sight = args.peek().is_some_and(|arg| arg == "--unit-sight");
    if unit_sight {
        args.next();
    }
    let mut map = MapArchive::open(Path::new(&map_path)).unwrap();
    let mut install = EffectChain::open(Path::new(&install_path)).unwrap();
    for name in [
        r"war3map.j",
        r"Scripts\war3map.j",
        "war3map.w3e",
        "war3map.shd",
    ] {
        if !map.contains(name.as_bytes()) {
            println!("{name}: absent");
            continue;
        }
        let bytes = map.read(name.as_bytes()).unwrap();
        println!("{name}: {} bytes SHA256 {}", bytes.len(), digest(&bytes));
        if name.ends_with(".j") {
            for (line_no, line) in String::from_utf8_lossy(&bytes)
                .split(['\r', '\n'])
                .enumerate()
            {
                if line.contains("SetDayNightModels") {
                    println!("{}: {line}", line_no + 1);
                }
            }
        }
        if name.ends_with(".w3e") {
            let terrain = war3::mapload::parse_w3e_terrain(&bytes).unwrap();
            println!("W3E corners: {}x{}", terrain.width, terrain.height);
        }
        if name.ends_with(".shd") {
            let mut counts = [0usize; 256];
            for &byte in &bytes {
                counts[byte as usize] += 1;
            }
            println!(
                "byte counts: {:?}",
                counts
                    .iter()
                    .enumerate()
                    .filter(|(_, &n)| n > 0)
                    .collect::<Vec<_>>()
            );
        }
    }
    let unit_ui = r"Units\UnitUI.slk";
    if let Some((source, bytes)) = read_asset(&mut map, &mut install, unit_ui) {
        println!(
            "{source}\\{unit_ui}: {} bytes SHA256 {}",
            bytes.len(),
            digest(&bytes)
        );
        let ui = war3::objdb::StdBand::load("UnitUI", 0, &bytes).unwrap();
        for id in [b"n008", b"e00R", b"u00M", b"uzig"] {
            let values: Vec<_> = ["buildingShadow", "unitShadow"]
                .into_iter()
                .map(|column| {
                    let value = ui
                        .cell(id, column.as_bytes())
                        .map(|cell| String::from_utf8_lossy(&cell.value));
                    (column, value)
                })
                .collect();
            println!("{}: {values:?}", String::from_utf8_lossy(id));
        }
    }
    let unit_balance = r"Units\UnitBalance.slk";
    if let Some((source, bytes)) = read_asset(&mut map, &mut install, unit_balance) {
        println!(
            "{source}\\{unit_balance}: {} bytes SHA256 {}",
            bytes.len(),
            digest(&bytes)
        );
        let balance = war3::objdb::StdBand::load("UnitBalance", 0, &bytes).unwrap();
        for id in [b"n008", b"e00R", b"u00M", b"hfoo"] {
            let read_cell = |column: &[u8]| {
                balance
                    .cell(id, column)
                    .map(|cell| String::from_utf8_lossy(&cell.value))
            };
            let flag = read_cell(b"isbldg");
            let id = String::from_utf8_lossy(id);
            println!("{id}: isbldg={flag:?}");
            if unit_sight {
                let day = read_cell(b"sight");
                let night = read_cell(b"nsight");
                println!("{id}: sight={day:?} nsight={night:?}");
            }
        }
    }
    let meta = r"Units\UnitMetaData.slk";
    for name in [meta, "war3map.w3u"] {
        println!("map\\{name}: present={}", map.contains(name.as_bytes()));
    }
    let hit = install.read_effective(meta.as_bytes()).unwrap();
    println!(
        "{}\\{meta}: {} bytes SHA256 {}",
        EFFECTIVE_CHAIN[hit.winner],
        hit.bytes.len(),
        digest(&hit.bytes)
    );
    let meta = war3::objdb::StdBand::load("UnitMetaData", hit.winner, &hit.bytes).unwrap();
    for id in [b"ubdg", b"usin", b"ushb", b"usid"] {
        let values = [b"field".as_slice(), b"slk", b"index", b"type"]
            .map(|column| String::from_utf8_lossy(&meta.cell(id, column).unwrap().value));
        println!("{}: {values:?}", String::from_utf8_lossy(id));
    }
    for path in args {
        let found = read_asset(&mut map, &mut install, &path);
        let Some((source, bytes)) = found else {
            println!("{path}: absent");
            continue;
        };
        println!(
            "{source}\\{path}: {} bytes SHA256 {}",
            bytes.len(),
            digest(&bytes)
        );
        if path.ends_with(".blp") {
            let surface = war3::assetflow::decode_blp_bytes(&bytes, 0).unwrap();
            let rgba = war3::render::texture::rgba8_payload(&surface.pixels, 0).unwrap();
            let alpha_count = rgba.chunks_exact(4).filter(|px| px[3] > 0x80).count();
            println!(
                "{}x{} mip 0: {alpha_count} texels with alpha > 0x80",
                surface.width, surface.height
            );
        } else {
            let model = war3::model::parse(&bytes).unwrap();
            println!("sequences: {:?}", model.sequences);
            println!("lights: {:#?}", model.lights);
        }
    }
}
