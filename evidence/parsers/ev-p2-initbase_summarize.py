# -*- coding: utf-8 -*-
# ev-p2-initbase_summarize.py — E-0243 raw 定点摘要提取（三批 batch_decompile → 自足摘要）
# 结构：results[0].result.content[0].text（JSON）→ normalized_result.items[]
#       每项 {address, procedure{status,name}, status, pseudocode}。
# 用法: python -I ev-p2-initbase_summarize.py <raw1> <raw2> <raw3> <输出txt>
# 确定性：无时间戳；连续两次运行同 sha256。
import hashlib, json, sys, os


ADDR_NAME = {
    "0x6f1f6030": "SetPlayerAlliance", "0x6f1e3c50": "GetPlayerAlliance",
    "0x6f1e3fe0": "GetPlayerSlotState", "0x6f1e3cc0": "GetPlayerController",
    "0x6f1f6320": "SetPlayerState", "0x6f1f6410": "SetPlayerTechMaxAllowed",
    "0x6f1e4200": "GetPlayerTechResearched",
    "0x6f1ef590": "Rect", "0x6f1f2dd0": "RemoveRect",
    "0x6f1e4590": "GetRectMaxX", "0x6f1e45b0": "GetRectMaxY",
    "0x6f1e45d0": "GetRectMinX", "0x6f1e45f0": "GetRectMinY",
    "0x6f1ddfa0": "CreateForce", "0x6f1e0c70": "ForceAddPlayer",
    "0x6f1e0d90": "ForceEnumPlayers", "0x6f1e0e50": "ForceRemovePlayer",
    "0x6f1df620": "DestroyForce", "0x6f1e8140": "IsPlayerInForce",
    "0x6f1e0720": "Filter", "0x6f1e2780": "GetGameSpeed",
    "0x6f1e7960": "IsFogEnabled", "0x6f1e7970": "IsFogMaskEnabled",
    "0x6f1fb6d0": "VersionGet", "0x6f1f3e60": "SetAllItemTypeSlots",
    "0x6f1f3e70": "SetAllUnitTypeSlots",
    "0x6f23de10": "callee:alliance-state查询", "0x6f226de0": "callee:alliance清位",
    "0x6f209b80": "callee:alliance置位", "0x6f24d8a0": "callee:会话聚合位(W-②)",
    "0x6f24d7b0": "callee:聚合尾", "0x6f1cf750": "callee:force句柄解析",
    "0x6f209e40": "callee:force加玩家", "0x6f227080": "callee:force移除玩家",
    "0x6f1cec10": "callee:boolexpr解析", "0x6f211270": "callee:force枚举核",
    "0x6f21cd80": "callee:玩家在force查询", "0x6f1d0790": "callee:rect句柄解析",
    "0x6f21a6f0": "callee:rect四浮点构造", "0x6f1cbea0": "callee:playerstate写",
    "0x6f24d360": "callee:tech-max写", "0x6f3599f0": "callee:tech刷新",
    "0x6f248ab0": "callee:tech已研查询", "0x6f266f90": "callee:filterfunc解析",
    "0x6f209e10": "core:force加位", "0x6f227050": "core:force清位",
    "0x6f211290": "core:force枚举重建", "0x6f23f770": "core:联盟域惰建",
    "0x6f039900": "core:+0x78写原语", "0x6f24d440": "core:共享反查",
    "0x6f22bc70": "core:tech-max写体", "0x6f1c3460": "core:逐玩家反查",
    "0x6f26b980": "core:枚举上下文压栈", "0x6f211930": "core:tech记录GetOrAdd",
}


def main():
    out = []
    for raw in sys.argv[1:-1]:
        obj = json.load(open(raw, "rb"))
        sha = hashlib.sha256(open(raw, "rb").read()).hexdigest()
        out.append("==== RAW %s sha256=%s calls=%d" % (
            os.path.basename(raw), sha, len(obj["results"])))
        for r in obj["results"]:
            inner = json.loads(r["result"]["content"][0]["text"])
            nr = inner["normalized_result"]
            tool = r["call"]["tool"]
            if tool == "batch_decompile":
                out.append("subject=%s sha256=%s evidence_id=%s" % (
                    inner["subject"]["name"], inner["subject"]["digest"]["sha256"],
                    inner["evidence_id"]))
                out.append("批次计数: total=%d succeeded=%d failed=%d" % (
                    nr["total"], nr["succeeded"], nr["failed"]))
                for it in nr["items"]:
                    name = ADDR_NAME.get(it["address"], it["address"])
                    out.append("---- %s %s status=%s proc=%s" % (
                        name, it["address"], it.get("status"),
                        (it.get("procedure") or {}).get("name")))
                    body = it.get("pseudocode") or ""
                    for ln in (body or "(空)").splitlines():
                        out.append("| " + ln.rstrip())
            elif tool == "read_bytes":
                out.append("---- read_bytes %s len=%d hex=%s evidence_id=%s" % (
                    nr["address"], nr["returned_bytes"], nr["bytes_hex"],
                    inner["evidence_id"][:16]))
            elif tool == "procedure_assembly":
                out.append("---- assembly %s evidence_id=%s" % (
                    (r["call"]["args"] or {}).get("procedure"),
                    inner["evidence_id"][:16]))
                for ln in (nr if isinstance(nr, str) else "(空)").splitlines():
                    out.append("| " + ln.rstrip())
            else:
                out.append("---- 未处理工具 %s" % tool)
    path = sys.argv[-1]
    open(path, "w", encoding="utf-8", newline="\n").write("\n".join(out))
    print("输出 %d 行 sha256=%s" % (len(out), hashlib.sha256(
        open(path, "rb").read()).hexdigest()))


if __name__ == "__main__":
    main()
