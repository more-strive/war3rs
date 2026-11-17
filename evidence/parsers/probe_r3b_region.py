#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""R3 线B 区域 enter/leave 上游检测站取证窗——解析探针（版本 v1，2026-11-17）。

用法（纪律：python -I，双跑同哈希）：
    python -I evidence/parsers/probe_r3b_region.py extract <raw.json>...
        逐 call 提取 normalized_result：search/read/asm/decompile/callers 定点打印。
    python -I evidence/parsers/probe_r3b_region.py summary
        生成主摘要 evidence/summaries/r3b-region_master.txt（从已登记 raw 集合，
        哈希钉值断言；摘要自足：地址/签名/关键伪码摘录/结论依据）。

设计：raw 文本 = content[].text 拼接（可能多段/前导 JSON 包裹），用 raw_decode
从任意偏移捞起首个完整 JSON 对象，再下钻 normalized_result.result。
"""
import hashlib
import json
import sys
from pathlib import Path

DEC = json.JSONDecoder()


def load_text_blob(res):
    out = []
    for c in (res.get("content") or []):
        if isinstance(c, dict) and c.get("type") == "text":
            out.append(c.get("text", ""))
    return "".join(out)


def parse_first_json(blob):
    """从 blob 任意偏移提取首个完整 JSON 值；失败返回 None。"""
    for i in range(len(blob)):
        if blob[i] not in "{[":
            continue
        try:
            val, _ = DEC.raw_decode(blob, i)
            return val
        except json.JSONDecodeError:
            continue
    return None


def normalized(call_tool, res):
    """返回 (result_obj, meta) —— normalized_result.result 或整个解析体。"""
    blob = load_text_blob(res)
    j = parse_first_json(blob)
    if not isinstance(j, dict):
        return None, blob[:200]
    nr = j.get("normalized_result")
    if isinstance(nr, str):
        nr = parse_first_json(nr)
    if isinstance(nr, dict):
        r = nr.get("result", nr)
        return r, j
    # 无 normalized_result（错误体等）
    return j.get("error", j), j


def sha16(p):
    h = hashlib.sha256(Path(p).read_bytes()).hexdigest()
    return h[:16], h


def iter_calls(paths):
    for p in paths:
        d = json.loads(Path(p).read_text(encoding="utf-8"))
        s16, sfull = sha16(p)
        for it in d.get("results", []):
            call = it.get("call", {})
            yield p, s16, sfull, call.get("tool"), call.get("args", {}), it.get("result", {})


def cmd_extract(paths):
    for p, s16, sfull, tool, args, res in iter_calls(paths):
        r, meta = normalized(tool, res)
        tag = f"[{Path(p).name} {s16}] {tool} {json.dumps(args, ensure_ascii=False)[:90]}"
        print("=" * 12, tag)
        if r is None:
            print("  <unparsed>", str(meta)[:300])
            continue
        if tool == "batch_decompile":
            items = r.get("items", []) if isinstance(r, dict) else []
            for x in items:
                print(f"  -- {x.get('address')} {x.get('procedure', {}).get('name')} status={x.get('status')}")
                pc = x.get("pseudocode") or ""
                print(indent(pc[:2600]))
        elif tool == "search_bytes":
            print("  ", json.dumps(r, ensure_ascii=False)[:1400])
        elif tool in ("search_strings", "search_procedures"):
            rows = r.get("rows", r.get("matches", r)) if isinstance(r, dict) else r
            print("  ", json.dumps(rows, ensure_ascii=False)[:1600])
        elif tool == "read_bytes":
            print("  ", json.dumps(r, ensure_ascii=False)[:600])
        elif tool == "procedure_assembly":
            asm = r.get("assembly", r) if isinstance(r, dict) else r
            print(indent(asm if isinstance(asm, str) else json.dumps(asm, ensure_ascii=False), "    "))
        else:
            print("  ", json.dumps(r, ensure_ascii=False)[:1400])


TARGET_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = [
    ("A", "out-20261117113925-r3b-region-a-hunt-vyvh.json"),
    ("B", "out-20261117114842-r3b-region-b-dispatch-u6xc.json"),
    ("C", "out-20261117115433-r3b-region-c-vtable-pmn3.json"),
    ("D", "out-20261117115925-r3b-region-d-host-yvsl.json"),
    ("E", "out-20261117120454-r3b-region-e-driver-q7pi.json"),
    ("F", "out-20261117120948-r3b-region-f-final-7d3y.json"),
    ("G", "out-20261117121248-r3b-region-g-close-onm3.json"),
    ("H", "out-20261117121545-r3b-region-h-vtread-qk9s.json"),
    ("I", "out-20261117121803-r3b-region-i-names-wlo0.json"),
]


def cmd_summary():
    """生成主摘要 evidence/summaries/r3b-region_master.txt（stdout 输出，重定向落盘）。"""
    import hashlib
    import re
    lines = []
    lines.append("E-0267 区域 enter/leave 上游检测站主摘要（R3 线B ev-r3b-region 窗，纯取证零码）")
    lines.append("目标 Game.dll sha256=" + TARGET_SHA256)
    lines.append("")
    lines.append("== raw 账本（job 班次 × raw sha256 前 16 × subject.digest 断言） ==")
    digest_ok = 0
    digest_calls = 0
    for band, pat in RAWS:
        matches = sorted(Path("evidence/raw").glob(pat))
        if not matches:
            lines.append(f"  {band}: <缺失 {pat}>")
            continue
        p = matches[0]
        s16, sfull = sha16(p)
        d = json.loads(p.read_text(encoding="utf-8"))
        ok = 0
        tot = 0
        for it in d.get("results", []):
            blob = load_text_blob(it.get("result", {}))
            if TARGET_SHA256 in blob:
                ok += 1
            if '"digest"' in blob or "evidence_id" in blob:
                tot += 1
        digest_ok += ok
        digest_calls += tot
        lines.append(f"  {band}: {p.name}  sha16={s16}  digest断言 {ok}/{tot} calls")
    lines.append(f"  合计 digest 同值断言 {digest_ok} 处（subject.digest==目标哈希）")
    lines.append("")
    lines.append("== 事实段（自足摘录；详档 docs/evidence/e0267.md） ==")
    facts = [
        ("勘误一（搜索换位错）",
         "E-0263 §8「0x401900c8/c9 全库 imm 零命中」=伪零：job B 实搜模式 c8 90 19 40（=0x401990c8，换位错）；"
         "真键 0x401900c8 LE=c8 00 19 40；thunk FUN_6f042c80 字节 558bec ff750c 8b01 ff7508 68c8001940 ff5008"
         " 5dc20800（Job A read_bytes）。修正搜索（Job A）enter 9 站/leave 8 站。"),
        ("勘误二（注册宿主=region 非 reg 自树）",
         "FUN_6f25cbd0 尾 asm（Job A）：MOV ECX,[EDI+0x34]（=region）→PUSH EDI;PUSH 0x401900c8;CALL 0x6f042c80"
         "——thunk=宿主->vt 槽2(键,键,reg)，宿主=CTriggerRegion。E-0263「自节点注册」=Ghidra thiscall ECX 折叠伪影。"),
        ("CTriggerRegion 类",
         "vtable 0x6f952a00（COL 0x6fa6c77c→TD 0x6fb7af90）24 槽：slot0/2/4/5/8/21=CObserver 基座同值"
         "（0x6f0218c0/FUN_6f056af0/FUN_6f0562e0/FUN_6f056300/FUN_6f0385c0/0x6f038da0）；slot1=CAgent 析构基；"
         "slot6=FUN_6f042c20 标签路由；slot7=0x2b616772 rag+；slot13=析构（[+0x20] 空间句柄→FUN_6f0fa240）；"
         "slot14=FUN_6f042cc0 detach 双键；slot15=FUN_6f0429c0 ctor（双键带 0x401900c8/c9 band 0x400）；"
         "slot22=类名 getter。工厂 FUN_6f0426b0：CAgent::vftable→CTriggerRegion::vftable 双段置换直名+"
         "+0xc/+0x10=-1+0x20=0。基 ctor FUN_6f038c60 键族 0x40190064..68（warp=0x67）。"),
        ("事件类与静态单例",
         "EnterEvent vt=0x6f952a78/ExitEvent vt=0x6f952a84（address_name 直名，TRefCnt 基）；Exit 动态 ctor="
         "FUN_6f042310（+8=0x401900c9、+0x10=source）；静态单例 .data enter@0x6fb597f0/leave@0x6fb59808"
         "{vt,+8=键,+0x10=source,+0x14=extra}；邻族 CAgentWarpEvent vt=0x6f952534 键 0x40190067×2（+inf/2π 初值）"
         "+CAgentTimerEvent vt=0x6f952acc。"),
        ("跨格检测站 FUN_6f11c150（=NIpse::CPoPosCl 槽21；vtable 0x6f96095c 直名+姊妹表 0x6f96106c 同槽同体）",
         "门 [comp+0xa8]→格坐标量化（FUN_6f053a90/FUN_6f052f30）vs comp+0xd0/d4→变更→FUN_6f109680 记录栈"
         "（mgr+0x210/0x230 八层，8 满拒）+FUN_6f0f9550 新旧格条目（mgr+0x28 槽头×mgr+0x78 链 stride8；世代戳"
         " mgr+0xb4 双代标 [obj+0x38]；[obj+0x40]&0x10000000 可通知旗；0x2000000 墓碑；0x1000000 enter 位；"
         "FUN_6f0fa400 标记）→嵌套去重→leave 道 tag=0x6370266c 旧格剩项/enter 道 tag=0x63702665 新格剩项→"
         "[entry+0x30]宿主->vt+0x20 槽8(&record{0x5e70726f,0x60706375,tag,comp})→FUN_6f1096c0 pop+格坐标更新。"
         "时机=格坐标变更驱动（位置变更→格变→差分），非逐 tick 全扫。"),
        ("标签过滤转发器 FUN_6f03a3b0（=CAgentBaseAbs 槽8；vtable 0x6f95288c 直名——[entry+0x30] 宿主类）",
         "键=[record+8] 过 4CC 白名单{0x63702661/62/65/6c/6f/71/77/78,0x6070656f/70,0x6066636c,0x606c6b6c,"
         "0x60706965,0x6072746c,0x706a7e65}→[this+0x54]->vt+0x18 槽6(键,record)。"),
        ("region 槽6 路由→派发→订阅闭环",
         "FUN_6f042c20：0x63702665→FUN_6f0425e0/0x6370266c→FUN_6f042630；派发体：source=thunk[ECX+0xc]→"
         "[+0x30]→[+0x54]（进出单位）；填静态单例→this->vt+0x14 槽5(键,&单例) 桶走查→CRegionEventReg 节点"
         "slot3 router FUN_6f25f2d0→FUN_6f259f90 pending→drain FUN_6f259b80→CScriptEvent{0x80206-(flag!=0)}→"
         "trigger（E-0263 §3 下游沿用）。"),
        ("空间索引=CProximityMap",
         "分配串 s___AV__CSiRequest_VCProximityMap__6fb7e7b4（FUN_6f0fa290）；FUN_6f0fa140：idx=col+row×"
         "[mgr+0x3c]、位图 mgr+0x98、槽头 mgr+0x28、空闲链 mgr+0x78 stride8、obj+0x3c 引用计数、XOR 位翻转；"
         "entry+0x30 宿主/+0x38 -1 哨兵；[region+0x20]=注册句柄（slot13 析构 FUN_6f0fa240 释放链）。"
         "注册侧 rect 写链=未决③。"),
        ("native 注册面（在库复用+本窗增量）",
         "0x6f1f9390/0x6f1f97a0→FUN_6f25cbd0(trigger,region,filter,flag)；region=FUN_6f1d12d0 句柄解析"
         "（会话门 lga+）；注册=region->vt 槽2(0x401900c8/c9,reg)+reg 槽2(0x80205/0x80206,trigger)。"),
        ("空桩裁决与双驱动宿主（Job G/H/I 收口）",
         "FUN_6f0385c0=return 0（Job G）——E-0263「slot8 空桩」读法无误；故检测站调用目标 [entry+0x30]->槽8"
         " 的宿主≠region：宿主=CAgentBaseAbs（vtable 0x6f95288c 直名）槽8=FUN_6f03a3b0 过滤转发→"
         "[this+0x54]->槽6；检测站宿主=NIpse::CPoPosCl（vtable 0x6f96095c 直名）槽21+姊妹表 0x6f96106c"
         "（COL 0x6fa72160）同槽同体。"),
    ]
    for title, body in facts:
        lines.append(f"- **{title}**：{body}")
    lines.append("")
    lines.append("== 未决 ==")
    lines.append("③[region+0x20] 注册侧（SetRegionRect→空间挂接）④enter 无动态 ctor 不对称⑤0x80275 drain "
                 "发射方（E-0211 pending 域）⑥[entry+0x30] CAgentBaseAbs 族具体子类与 [+0x54]=region 持有形态"
                 "⑦标签族语义⑧姊妹运动表 0x6f96106c 宿主类名。")
    out = "\n".join(lines) + "\n"
    out_path = Path("evidence/summaries/r3b-region_master.txt")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(out.encode("utf-8"))
    h = hashlib.sha256(out.encode("utf-8")).hexdigest()
    sys.stderr.write(f"summary sha256={h} bytes={len(out.encode('utf-8'))}\n")
    return 0


def indent(s, pre="    "):
    return "\n".join(pre + ln.rstrip() for ln in s.splitlines())


def cmd_decode(paths):
    """read_bytes dump → u32 word 表（code/rdata 域标注）。"""
    for p, s16, sfull, tool, args, res in iter_calls(paths):
        if tool != "read_bytes":
            continue
        r, _ = normalized(tool, res)
        if not isinstance(r, dict):
            continue
        hx = r.get("bytes_hex", "")
        base = int(args.get("address"), 16)
        print(f"== {Path(p).name} dump {args.get('address')} len {args.get('length')}")
        n = len(hx) // 8
        for i in range(n):
            w = hx[i * 8:(i + 1) * 8]
            v = int(w[6:8] + w[4:6] + w[2:4] + w[0:2], 16)
            a = base + 4 * i
            tag = " code" if 0x6F001000 <= v < 0x6F94E000 else (" rdata" if 0x6F94E000 <= v < 0x6FB59000 else "")
            print(f"  {a:#010x}: {v:#010x}{tag}")


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    mode = sys.argv[1]
    if mode == "extract":
        return cmd_extract(sys.argv[2:]) or 0
    if mode == "decode":
        return cmd_decode(sys.argv[2:]) or 0
    if mode == "summary":
        return cmd_summary()
    print(f"unknown mode {mode}")
    return 2


if __name__ == "__main__":
    sys.exit(main() or 0)
