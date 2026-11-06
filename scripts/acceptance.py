#!/usr/bin/env python3
"""分层验收。缺语料/原版参照返回 BLOCKED（退出码 2），不得计作通过。"""
import argparse
import hashlib
import json
import subprocess
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MAP = ROOT / "testdata/DotA v6.83d.w3x"
GAME = ROOT / "testdata/WarcraftIIIFrozenThrone"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("layer", choices=["quick", "corpus", "native", "parity", "human", "performance"])
    parser.add_argument("--out", type=Path, default=ROOT / ".w3cli-out/acceptance")
    parser.add_argument("--reference", type=Path)
    parser.add_argument("--actual", type=Path)
    parser.add_argument("--map", type=Path, default=MAP)
    parser.add_argument("--game", type=Path, default=GAME)
    parser.add_argument("--ticks", type=int, default=3000)
    parser.add_argument("--suite", choices=["map", "replay", "all"], default="all")
    parser.add_argument("--debug", action="store_true", help="语料长跑使用 debug（默认 release）")
    parser.add_argument("--scoped", action="store_true", help="quick 仅检查本轮涉及 crate，完整门禁仍标 BLOCKED")
    args = parser.parse_args()
    args.out = args.out.resolve()
    args.out.mkdir(parents=True, exist_ok=True)
    report = {
        "schema": 1, "layer": args.layer,
        "time_utc": datetime.now(timezone.utc).isoformat(),
        "head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "dirty": bool(subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT)),
        "checks": [],
        "claims": {"native_coverage": "not_measured", "world_determinism": "not_measured",
                   "original_engine_parity": "not_measured", "human_playability": "not_verified",
                   "human_solo_playability": "not_verified"},
    }

    def record(name, status, **details):
        report["checks"].append(dict(name=name, status=status, **details))

    def run(name, command):
        log = args.out / f"{args.layer}-{name}.log"
        print(f"RUN {name}: {' '.join(map(str, command))}", flush=True)
        with log.open("w", encoding="utf-8") as stream:
            result = subprocess.run(list(map(str, command)), cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
        record(name, "PASS" if result.returncode == 0 else "FAIL", command=list(map(str, command)), log=str(log), exit_code=result.returncode)
        return result.returncode == 0

    def require(name, paths):
        missing = [str(p) for p in paths if not p.is_file()]
        if missing:
            record(name, "BLOCKED", missing=missing)
        return not missing

    if args.layer == "quick":
        scope = ["--workspace"]
        if args.scoped:
            scope = [v for crate in ["w3sim", "w3jassvm", "w3bridge", "w3server", "w3proto", "w3net", "w3game", "w3cli"] for v in ["-p", crate]]
            record("full-workspace-gate", "BLOCKED", reason="共享工作树并发；本报告仅含 scoped 检查，不替代完整提交门禁")
        for name, command in [
            ("fmt", ["cargo", "fmt", "--all", "--", "--check"]),
            ("clippy", ["cargo", "clippy", *scope, "--all-targets", "--", "-D", "warnings"]),
            ("unit", ["cargo", "test", *scope, "--lib"]),
            ("file-size", ["cargo", "test", "-p", "w3cli", "--test", "file_size_limit"]),
            ("leak", ["cargo", "test", "-p", "w3server", "--test", "leak"]),
            ("map-handshake", ["cargo", "test", "-p", "w3net", "--test", "map_identity"]),
            ("map-reconnect", ["cargo", "test", "-p", "w3game", "--test", "map_identity"]),
            ("slot-layout", ["cargo", "test", "-p", "w3cli", "--test", "player_layout"]),
            ("window", ["cargo", "check", "-p", "w3cli", "--features", "window"]),
        ]:
            if not run(name, command):
                break
    elif args.layer == "corpus":
        # 测试使用仓库约定位置，不能把自定义路径误当成测试实际输入。
        if args.map.resolve() != MAP.resolve() or args.game.resolve() != GAME.resolve():
            record("corpus-location", "BLOCKED", reason="现有语料测试固定读取 testdata；请使用仓库约定路径")
        else:
            if args.suite in ("map", "all") and require("map-inputs", [MAP, GAME / "war3.mpq", GAME / "War3Patch.mpq"]):
                report["map_sha256"] = hashlib.sha256(MAP.read_bytes()).hexdigest()
                ok = run("map-full-game-replay", ["cargo", "test", *([] if args.debug else ["--release"]), "-p", "w3cli", "--test", "serve_map", "--", "--ignored", "--test-threads=1", "--nocapture"])
                report["claims"]["world_determinism"] = "scripted_self_replay_passed" if ok else "failed"
            if args.suite in ("replay", "all"):
                replays = sorted((ROOT / "testdata/replays").glob("*.w3g"))
                if len(replays) < 2:
                    record("replay-inputs", "BLOCKED", reason="需要至少两局原版 w3g，缺席不能通过")
                else:
                    report["replays"] = [{"file": p.name, "sha256": hashlib.sha256(p.read_bytes()).hexdigest()} for p in replays]
                    ok = run("w3g-self-regression", ["cargo", "test", *([] if args.debug else ["--release"]), "-p", "w3cli", "--test", "w3g_driver", "--", "--ignored", "--nocapture"])
                    # 同次 map 失败不能被随后 w3g 成功覆盖。
                    previous = report["claims"]["world_determinism"]
                    report["claims"]["world_determinism"] = "self_regression_passed" if ok and previous != "failed" else "failed"
    elif args.layer == "native":
        if require("native-inputs", [args.map, args.game / "war3.mpq", args.game / "War3Patch.mpq"]):
            report["map_sha256"] = hashlib.sha256(args.map.read_bytes()).hexdigest()
            measurements = args.out / "native-measurements.json"
            measurements.unlink(missing_ok=True)
            if run("native-profile", ["cargo", "run", "--release", "-p", "w3cli", "--", "coverage", args.map, "--game", args.game, "--chat=-ap", "--ticks", args.ticks, "--out", measurements]):
                report["measurements"] = json.loads(measurements.read_text(encoding="utf-8"))
                report["claims"]["native_coverage"] = "measured_exercised_calls_only"
    elif args.layer == "parity":
        if not args.reference or not args.actual:
            record("original-reference", "BLOCKED", reason="需要原版 War3 与 war3rs 的机制轨迹；自回放不能代替原版参照")
        elif require("trace-inputs", [args.reference, args.actual]):
            reference = json.loads(args.reference.read_text(encoding="utf-8"))
            actual = json.loads(args.actual.read_text(encoding="utf-8"))
            required = {"damage", "spell", "item", "visibility"}
            complete = all(t.get("build") and t.get("map_sha256") and t.get("game_version") and
                           required <= t.get("cases", {}).keys() and all(t["cases"][c] for c in required)
                           for t in [reference, actual])
            if not complete or reference.get("engine") != "war3" or actual.get("engine") != "war3rs":
                record("trace-contract", "BLOCKED", reason="轨迹需要 build/map_sha256/game_version 和四类非空机制案例，engine 分别为 war3/war3rs")
            elif any(reference[k] != actual[k] for k in ["map_sha256", "game_version"]):
                record("trace-baseline", "BLOCKED", reason="地图或引擎兼容版本不同，不能对拍")
            else:
                differences = [k for k in sorted(reference["cases"].keys() | actual["cases"].keys())
                               if reference["cases"].get(k) != actual["cases"].get(k)]
                record("mechanism-traces", "FAIL" if differences else "PASS", differing_cases=differences)
                report["claims"]["original_engine_parity"] = "provided_cases_passed" if not differences else "failed"
    elif args.layer == "human":
        # 两档并存（轨道⑩ S5，docs/SOLO.md）：十真人档 = 验收基线；
        # 单人档 = 1 人类客户端 + 9 bot 驱动的产品化口径——「不是新的验收
        # 基线」，单人档通过不顶替十真人档（claims 两键分立）。
        if require("human-inputs", [args.map, args.game / "war3.mpq", args.game / "War3Patch.mpq"]):
            profile = [] if args.debug else ["--release"]
            ten = run("ten-full-match", ["cargo", "test", *profile, "-p", "w3cli",
                                        "--test", "serve_map_tenhumans", "--",
                                        "serve_map_ten_humans_full_game_with_ledger",
                                        "--ignored", "--nocapture"])
            solo = run("solo-full-match", ["cargo", "test", *profile, "-p", "w3cli",
                                          "--test", "serve_map_solo", "--",
                                          "--ignored", "--nocapture"])
            report["claims"]["human_playability"] = "ten_humans_full_match_passed" if ten else "failed"
            report["claims"]["human_solo_playability"] = "solo_full_match_passed" if solo else "failed"
    else:
        if require("performance-inputs", [args.map, args.game / "war3.mpq", args.game / "War3Patch.mpq"]):
            measurements = args.out / "tick-measurements.json"
            measurements.unlink(missing_ok=True)
            if run("real-map-ticks", ["cargo", "run", "--release", "-p", "w3cli", "--", "tick-bench", "--map", args.map, "--game", args.game, "--ticks", args.ticks, "--out", measurements]):
                report["measurements"] = json.loads(measurements.read_text(encoding="utf-8"))
    statuses = {c["status"] for c in report["checks"]}
    report["status"] = "FAIL" if "FAIL" in statuses else "BLOCKED" if "BLOCKED" in statuses else "PASS"
    destination = args.out / f"{args.layer}.json"
    if args.layer == "quick" and args.scoped:
        destination = args.out / "quick-scoped.json"
    destination.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{report['status']}: {destination}")
    return {"PASS": 0, "FAIL": 1, "BLOCKED": 2}[report["status"]]


if __name__ == "__main__":
    raise SystemExit(main())
