# -*- coding: utf-8 -*-
# ev-p2-melee71_summarize.py — E-0251 raw 定点摘要提取（四批 batch_decompile → 自足摘要）
# 结构：results[0].result.content[0].text（JSON）→ normalized_result.items[]
#       每项 {address, procedure{status,name}, status, pseudocode}。
# 用法: python -I ev-p2-melee71_summarize.py <raw1> <raw2> <raw3> <raw4> <输出txt>
# 确定性：无时间戳；连续两次运行同 sha256。
import hashlib, json, sys, os


ADDR_NAME = {
    # A 放单位面
    "0x6f1def50": "CreateUnitAtLoc", "0x6f1dd900": "CreateBlightedGoldmine",
    "0x6f1f2f80": "RemoveUnit", "0x6f1e6280": "GetUnitLoc",
    "0x6f1e6670": "GetUnitTypeId", "0x6f1e3ba0": "GetOwningPlayer",
    "0x6f1fa510": "UnitAddAbility", "0x6f1fafa0": "UnitMakeAbilityPermanent",
    "0x6f1fa700": "UnitAddItemById", "0x6f1e96a0": "IssueTargetOrder",
    "0x6f1e5bf0": "GetTrainedUnitType", "0x6f1e5b70": "GetTrainedUnit",
    "0x6f1e3d20": "GetPlayerId",
    # B 资源+开局面
    "0x6f1f65e0": "SetResourceAmount", "0x6f1e47b0": "GetResourceAmount",
    "0x6f1f3f80": "SetBlightLoc", "0x6f1e4080": "GetPlayerState",
    "0x6f1e3d70": "GetPlayerRace", "0x6f1e4000": "GetPlayerStartLocation",
    "0x6f1f6300": "SetPlayerStartLocation", "0x6f1e5650": "GetStartLocationX",
    "0x6f1e5670": "GetStartLocationY", "0x6f1e5600": "GetStartLocationLoc",
    "0x6f1f0c10": "Location", "0x6f1e3240": "GetLocationX",
    "0x6f1e3260": "GetLocationY",
    # C 相机+随机+杂读面
    "0x6f1f4200": "SetCameraPosition", "0x6f1f4250": "SetCameraQuickPosition",
    "0x6f1e1500": "GetAIDifficulty", "0x6f1e43e0": "GetRandomInt",
    "0x6f1e4420": "GetRandomReal", "0x6f1e3150": "GetLocalPlayer",
    "0x6f1e7e50": "IsMapFlagSet", "0x6f1e31d0": "GetLocalizedString",
    "0x6f1e41c0": "GetPlayerTechMaxAllowed", "0x6f1f8070": "Sin",
    "0x6f1dbb40": "Cos", "0x6f1da850": "Atan2",
    # D 组枚举+计时器对话框+触发注册变体面
    "0x6f1e0c50": "ForGroup", "0x6f1e6960": "GroupEnumUnitsInRange",
    "0x6f1e69d0": "GroupEnumUnitsInRangeOfLoc", "0x6f1df640": "DestroyGroup",
    "0x6f1e8170": "IsPlayerObserver", "0x6f1deb90": "CreateTimerDialog",
    "0x6f1f8ec0": "TimerDialogSetTitle", "0x6f1f9570": "TriggerRegisterGameEvent",
    "0x6f1f9a20": "TriggerRegisterPlayerEvent",
    "0x6f1f9b40": "TriggerRegisterPlayerStateEvent",
    "0x6f1f2980": "RecycleGuardPosition", "0x6f1f2190": "Preloader",
    # E 二轮：解析器三体+核心四体
    "0x6f1d0010": "resolver:location(FUN_6f1d0010)",
    "0x6f1cfb10": "resolver:group(FUN_6f1cfb10)",
    "0x6f1d1410": "resolver:trigger(FUN_6f1d1410)",
    "0x6f199400": "core:RNG状态机(FUN_6f199400)",
    "0x6f668890": "core:GetOwningPlayer核(FUN_6f668890)",
    "0x6f668f00": "core:GetResourceAmount核(FUN_6f668f00)",
    "0x6f67bc50": "core:SetResourceAmount核(FUN_6f67bc50)",
    "0x6f2122a0": "core:ForGroup核(FUN_6f2122a0)",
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
            else:
                out.append("---- 未处理工具 %s" % tool)
    path = sys.argv[-1]
    open(path, "w", encoding="utf-8", newline="\n").write("\n".join(out))
    print("输出 %d 行 sha256=%s" % (len(out), hashlib.sha256(
        open(path, "rb").read()).hexdigest()))


if __name__ == "__main__":
    main()
