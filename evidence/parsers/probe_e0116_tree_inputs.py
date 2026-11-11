"""E-0116 v1: reuse registered raw results and MPQ parser; no REA calls.

Records input hashes and decompiler excerpts for repeated SetPoint nodes, plus
resource field counts. Does not infer rectangle evaluation or target scopes.
"""
from pathlib import Path
import hashlib
import json
import re
from probe_e0009_fdf_grammar import Archive

ROOT = Path(__file__).resolve().parents[2]
RAW = {
    "out-20261110141941-e82a-attr22-3p4y.json": ["6f074ad0", "6f074e30", "6f074010"],
    "out-20261111014729-e85a-attr-callee1-ugih.json": ["6f071e80", "6f075d00", "6f075f00"],
    "out-20261110124808-e51b-helpers-t3va.json": ["6f075a20"],
}
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def main():
    game = ROOT / "testdata/WarcraftIIIFrozenThrone/Game.dll"
    assert hashlib.sha256(game.read_bytes()).hexdigest() == GAME_SHA
    lines = ["E-0116 tree/layout inputs; parser v1; registered evidence only", "Game.dll sha256=" + GAME_SHA]
    bodies = {}
    for name, addresses in RAW.items():
        p = ROOT / "evidence/raw" / name
        data = p.read_bytes()
        lines.append(f"raw {name} sha256={hashlib.sha256(data).hexdigest()}")
        for result in json.loads(data)["results"]:
            rr = result.get("result", {})
            assert not rr.get("isError"), name
            for c in rr.get("content", []):
                if c.get("type") != "text":
                    continue
                inner = json.loads(c["text"])
                if "subject" in inner:
                    assert inner["subject"]["digest"]["sha256"] == GAME_SHA
                n = inner.get("normalized_result")
                candidates = [n] if isinstance(n, str) else [
                    it["pseudocode"] for it in (n or {}).get("items", [])
                    if it.get("status") == "ok" and it.get("pseudocode")
                ] if isinstance(n, dict) else []
                for pc in candidates:
                    for a in addresses:
                        if re.search(r"\bFUN_" + a + r"\([^;]*?\)\s*\{", pc, re.S):
                            bodies[a] = pc.replace("\r", "").strip()
        for a in addresses:
            assert a in bodies, (name, a)
            lines += ["", "== FUN_" + a + " ==", bodies[a]]
    assert "FUN_6f071e80" in bodies["6f074ad0"]
    assert "FUN_6f071ec0" in bodies["6f074e30"]
    assert "FUN_6f073540" in bodies["6f071e80"]
    assert "param_1 != 0" in bodies["6f075a20"] and "0x1c" in bodies["6f075a20"]
    mpq = ROOT / "testdata/WarcraftIIIFrozenThrone/war3.mpq"
    lines += ["", "resource archive war3.mpq sha256=" + hashlib.file_digest(mpq.open("rb"), "sha256").hexdigest(),
              "Source scope: single caller-selected archive; no inferred overlay policy."]
    archive = Archive(str(mpq))
    for path in [r"UI\FrameDef\Glue\MainMenu.fdf", r"UI\FrameDef\Glue\OptionsMenu.fdf"]:
        data = archive.read_file(path)
        assert data
        text = data.decode("utf8")
        fields = {k: len(re.findall(r"(?m)^\s*" + k + r"\b", text))
                  for k in ["Frame", "SetPoint", "SetAllPoints", "Width", "Height"]}
        lines.append(f"{path} sha256={hashlib.sha256(data).hexdigest()} fields={json.dumps(fields, sort_keys=True)}")
        assert fields["SetPoint"] > 1
    lines += ["", "Boundary: ordered definition tree + explicit layout inputs only; no runtime rectangle solver.",
              "SetPoint builders create records; copy helper copies count * 0x1c records. Do not collapse by property name.",
              "Unknown: same-anchor final precedence, target scope/empty target, coordinate evaluation, defaults.",
              "PASS: input identities, seven raw bodies, SetPoint constructor/copy anchors, two resource censuses."]
    out = ROOT / "evidence/summaries/e0116-tree-inputs.txt"
    out.write_text("\n".join(lines) + "\n", encoding="utf8", newline="\n")
    print("PASS", hashlib.sha256(out.read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
