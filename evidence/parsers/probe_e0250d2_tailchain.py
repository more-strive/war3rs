# E-0250 增补二（tailchain）解析探针：从 raw 抽取 asm/伪码/静态表到 _dump 与摘要。
# 用法: python -I probe_e0250d2_tailchain.py <raw.json>
# 版注: 2026-11-17 取证窗 ev-unitmov-exec-e0250-20261117；纯取证零码。
import json
import os
import sys

EXPECT_DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

def main():
    raw_path = sys.argv[1]
    with open(raw_path, encoding="utf-8") as fh:
        d = json.load(fh)
    here = os.path.dirname(os.path.abspath(__file__))
    dump = os.path.join(here, "_dump", "e0250-d1")
    os.makedirs(dump, exist_ok=True)
    subject_ok = subject_bad = 0
    out_lines = []
    for r in d.get("results", []):
        call = r.get("call", {})
        res = r.get("result") or {}
        text = (res.get("content") or [{}])[0].get("text", "")
        if res.get("isError"):
            out_lines.append(f"ISERROR {call}")
            continue
        try:
            nr = json.loads(text)
        except Exception:
            out_lines.append(f"BADTEXT {call}")
            continue
        if nr.get("subject", {}).get("digest", {}).get("sha256") == EXPECT_DIGEST:
            subject_ok += 1
        else:
            subject_bad += 1
        nrm = nr.get("normalized_result", {})
        if isinstance(nrm, str):
            nrm_s, nrm = nrm, {}
        else:
            nrm_s = ""
        tool = call.get("tool")
        args = call.get("args", {})
        if tool in ("procedure_assembly", "procedure_pseudo_code"):
            body = nrm_s or nrm.get("assembly") or nrm.get("pseudocode") or ""
            if body:
                name = args["procedure"].replace("0x", "")
                ext = "txt" if tool == "procedure_assembly" else "c"
                with open(os.path.join(dump, f"{'asm_' if ext=='txt' else ''}{name}.{ext}"), "w", encoding="utf-8") as fh:
                    fh.write(body if body.endswith("\n") else body + "\n")
                out_lines.append(f"DUMP {tool} {args['procedure']} {len(body)}B")
            else:
                out_lines.append(f"EMPTY {tool} {args['procedure']}")
        elif tool == "procedure_callers":
            callers = nrm if isinstance(nrm, list) else (nrm.get("callers") or nrm.get("procedure_callers") or [])
            out_lines.append(f"CALLERS {args['procedure']} {callers}")
        elif tool == "xrefs":
            xr = nrm if isinstance(nrm, (list, str)) else (nrm.get("references") or nrm.get("xrefs") or nrm)
            out_lines.append(f"XREFS {args['address']} {json.dumps(xr)[:4000]}")
        elif tool == "search_strings":
            rows = nrm if isinstance(nrm, (list, str)) else (nrm.get("results") or nrm.get("strings") or nrm)
            out_lines.append(f"STRINGS {json.dumps(rows)[:2000]}")
        elif tool == "read_bytes":
            out_lines.append(
                f"BYTES {args['address']} len={nrm.get('returned_bytes')} "
                f"hex={nrm.get('bytes_hex','')[:512]}"
            )
            if args.get("address") == "0x6f952fc0":
                with open(os.path.join(dump, "rcp_table_0x6f952fc0.hex"), "w", encoding="utf-8") as fh:
                    fh.write(nrm.get("bytes_hex", "") + "\n")
    out = "\n".join(out_lines)
    print(out)
    print(f"subject_ok={subject_ok} subject_bad={subject_bad}")

if __name__ == "__main__":
    main()
