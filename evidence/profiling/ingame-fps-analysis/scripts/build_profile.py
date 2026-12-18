import io
import json
from pathlib import Path
import struct
import subprocess
import zipfile

folder = Path(__file__).resolve().parent
build = Path('target/release/build').resolve()
commit = '388b8488723c4bc4e5db32ca2a2c6b58b8446e0d'
source = Path('crates/war3/src/bin/game_client')
archive = subprocess.check_output(['git', 'archive', '--format=zip', commit, source.as_posix(), 'crates/war3/src/script_runtime'])
with zipfile.ZipFile(io.BytesIO(archive)) as entries:
    entries.extractall(folder / 'src')
entry = folder / 'src' / source
file = entry / 'windowed.rs'
code = file.read_text(encoding='utf-8')
marks = [
    ('acquire', '        let size = surface_frame.texture.size();'),
    ('driver', '        if self.driver.chain().chain_phase() == ChainPhase::Exited {'),
    ('snapshot_scene', '        let menu = self.match_menu.view(&self.hud);'),
    ('hud_projection_before', '            let (list, stats) = self.hud.first_frame_with_controls(menu, Some(upper));'),
    ('hud_first_frame', '            // 站面全链'),
    ('hud_projection_after', '        self.tally.last_quads = stats.quads;'),
    ('hud_glyphs_and_cache', '        // 对局相机域读面'),
    ('camera_hud_gpu', '        let view_format = view.texture().format();'),
    ('scene_and_gpu_prep', '                // dt 生产轨录接线'),
    ('particle_step_upload', '                // 单位动画链呈现步'),
    ('pose', '        // RenderFrame（两面齐备'),
    ('water_bind_prep', '        let rendered = if poses.is_empty() {'),
    ('encode_submit', '        match rendered {'),
    ('present', '        self.tally.presented += 1;'),
]
code += '''
thread_local! {
    static FRAME_PROFILE: std::cell::RefCell<Vec<(i32, u32, u32, [u128; 14], u32, u32)>> = const { std::cell::RefCell::new(Vec::new()) };
    static HUD_TEXTURES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    static OMIT_TERRAIN: bool = std::env::var_os("WAR3RS_PROFILE_OMIT_TERRAIN").is_some();
}
'''
code = code.replace('        // 交接首帧', '        let frame_start = Instant::now();\n        let mut stamp = frame_start;\n        let mut costs = [0u128; 14];\n        // 交接首帧', 1)
for i, (_, anchor) in enumerate(marks):
    if code.count(anchor) != 1:
        raise ValueError(anchor)
    timer = f'let now = Instant::now();\n        costs[{i}] = (now - stamp).as_micros();\n        '
    if i < len(marks) - 1:
        timer += 'stamp = now;\n        '
    code = code.replace(anchor, '        ' + timer + anchor.lstrip(' '), 1)
code = code.replace('        match rendered {\n            Ok(_outcome) => {}', '        let profile_stats;\n        match rendered {\n            Ok(outcome) => { profile_stats = (outcome.world_model_instances, outcome.world_particle_batches as u32); }', 1)
code = code.replace('        self.tally.last_quads = stats.quads;', '''        if self.tally.frames == 1 {
            HUD_TEXTURES.with(|stored| stored.borrow_mut().clone_from(&stats.textures));
            println!("HUD-PROFILE-TEXTURES paths={:?} misses={:?}", stats.textures, stats.missing_textures);
        }
        self.tally.last_quads = stats.quads;''', 1)
code = code.replace('            terrain: terrain_layer,', '            terrain: if OMIT_TERRAIN.with(|skip| *skip) { TerrainLayer::None } else { terrain_layer },', 1)
code = code.replace('        // 预算判定字段化', '''        if ts_ms >= 3000 {
            FRAME_PROFILE.with(|records| records.borrow_mut().push((ts_ms, size.width, size.height, costs, profile_stats.0, profile_stats.1)));
        }
        // 预算判定字段化''', 1)
code = code.replace('    let adapter = std::mem::take(&mut app.adapter_label);', '''    FRAME_PROFILE.with(|records| {
        for (ts, width, height, costs, draws, particle_batches) in records.borrow().iter() {
            let values = costs.map(|t| t.to_string()).join(",");
            println!("FRAME-PROFILE ts_ms={ts},size={width}x{height},{values},{draws},{particle_batches}");
        }
    });
    let adapter = std::mem::take(&mut app.adapter_label);''', 1)
code = code.replace('    finish_run(\n', '    let status = finish_run(\n', 1)
code = code.replace('        app.local_slot,\n    )', '''        app.local_slot,
    );
    HUD_TEXTURES.with(|paths| {
        for _ in 0..30 {
            let started = Instant::now();
            let mut bytes = 0;
            let mut hits = 0;
            for path in paths.borrow().iter() {
                if let Ok(data) = app.hud.read_texture_bytes(path) {
                    bytes += std::hint::black_box(data.len());
                    hits += 1;
                }
            }
            println!("HUD-PROFILE-READ micros={} hits={hits} bytes={bytes}", started.elapsed().as_micros());
        }
    });
    status''', 1)
file.write_text(code, encoding='utf-8')
(folder / 'profile-columns.json').write_text(json.dumps([label for label, _ in marks]))

meta = json.loads((build / 'war3/dfee3eecbdb09ad4/fingerprint/bin-game_client.json').read_text())
args = ['--edition=2021', '--crate-name', 'game_client_profile', '-C', 'opt-level=3', '-C', 'debuginfo=1', '-o', str(folder / 'game_client_profile.exe'), str(entry / 'main.rs')]
for feature in ('default', 'fontraster', 'render', 'win32'):
    args.extend(['--cfg', f'feature="{feature}"'])
for _, name, _, fingerprint in meta['deps']:
    sig = struct.pack('<Q', fingerprint).hex()
    matches = [f.parent.parent / 'out' for f in build.glob(f'*/*/fingerprint/lib-{name}') if f.read_text().strip() == sig]
    if len(matches) != 1:
        raise ValueError((name, sig, matches))
    [rlib] = matches[0].glob(f'lib{name}-*.rlib')
    args.extend(['--extern', f'{name}={rlib}'])
for out in build.glob('*/*/out'):
    args.extend(['-L', f'dependency={out}'])
for resource in build.glob('freetype-sys/*/out/freetype2.lib'):
    args.extend(['-L', f'native={resource.parent}'])
args.extend(['-L', 'dependency=target/release/deps'])
args.extend(['-L', 'native=D:/c-migrated/cargo/registry/src/rsproxy.cn-e3de039b2554c837/windows_x86_64_msvc-0.52.6/lib'])
response = folder / 'rustc-args.txt'
response.write_text('\n'.join(args), encoding='utf-8')
rustc = 'D:/c-migrated/rustup/toolchains/stable-x86_64-pc-windows-msvc/bin/rustc.exe'
subprocess.run([rustc, f'@{response}'], check=True)
