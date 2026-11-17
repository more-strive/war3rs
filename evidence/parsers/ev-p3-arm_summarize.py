# -*- coding: utf-8 -*-
# ev-p3-arm_summarize.py — E-0269 主摘要生成器（零桥；从入库 raw 机械提取+定谳段）
# 用法: python -I ev-p3-arm_summarize.py <evidence/raw 目录> <输出txt>
# 确定性：无时间戳；连续两次运行同 sha256（raw 逐件 sha256+关键体原文嵌入）。
import glob, hashlib, json, os, struct, sys

SUBJ = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
RAWS = [
    ("a-kind", "ev-p3-arm-a-kind", ["procedure_assembly:0x6f27c020", "read_bytes:0x6f279210", "search_bytes:4053976f", "procedure_assembly:0x6f1f90e0", "procedure_assembly:0x6f2798b0"]),
    ("b-enum", "ev-p3-arm-b-enum", ["procedure_pseudo_code:0x6f211410", "procedure_pseudo_code:0x6f2123d0", "procedure_pseudo_code:0x6f275d90", "procedure_callers:0x6f211410"]),
    ("c-softfloat-rng", "ev-p3-arm-c-softfloat-rng", ["procedure_pseudo_code:0x6f053340", "procedure_pseudo_code:0x6f054090", "procedure_pseudo_code:0x6f0535a0", "procedure_pseudo_code:0x6f1f80a0", "procedure_assembly:0x6f1e43e0", "procedure_assembly:0x6f1e4420"]),
    ("d-ltsound", "ev-p3-arm-d-ltsound", ["procedure_pseudo_code:0x6f1f15b0"]),
    ("a2-ctor", "ev-p3-arm-a2-ctor", ["procedure_assembly:0x6f277600", "procedure_callers:0x6f277600"]),
    ("a3-integer", "ev-p3-arm-a3-integer", ["search_bytes:88fd966f"]),
    ("a4-colname", "ev-p3-arm-a4-colname", ["address_name:0x6f96fd88"]),
    ("a5-ctorcallers", "ev-p3-arm-a5-ctorcallers", ["procedure_pseudo_code:0x6f279f00", "procedure_pseudo_code:0x6f27a120", "procedure_pseudo_code:0x6f262a60"]),
    ("a6-agentinit", "ev-p3-arm-a6-agentinit", ["procedure_pseudo_code:0x6f27a1c0", "procedure_pseudo_code:0x6f04d150", "procedure_pseudo_code:0x6f043e10"]),
    ("a7-attach", "ev-p3-arm-a7-attach", ["procedure_pseudo_code:0x6f039810"]),
    ("a8-domain", "ev-p3-arm-a8-domain", ["search_bytes:009f276f", "procedure_pseudo_code:0x6f2651d0"]),
    ("a9-attach2", "ev-p3-arm-a9-attach2", ["procedure_pseudo_code:0x6f278690", "procedure_pseudo_code:0x6f1c3200", "procedure_pseudo_code:0x6f043e40", "procedure_pseudo_code:0x6f043e60"]),
    ("a10-domainvt", "ev-p3-arm-a10-domainvt", ["read_bytes:0x6f9752e0"]),
    ("a11-genvt", "ev-p3-arm-a11-genvt", ["address_name:0x6f975330", "procedure_pseudo_code:0x6f2795a0", "procedure_pseudo_code:0x6f279150"]),
    ("e-round2", "ev-p3-arm-e-round2", ["procedure_pseudo_code:0x6f1f8070", "procedure_pseudo_code:0x6f1dbb40"]),
    ("f-round3", "ev-p3-arm-f-round3", ["procedure_assembly:0x6f054090", "procedure_assembly:0x6f0535a0", "procedure_pseudo_code:0x6f0533c0", "procedure_pseudo_code:0x6f054290", "read_bytes:0x6f1e21b0"]),
    ("g-tables", "ev-p3-arm-g-tables", ["read_bytes:0x6f953fc4", "read_bytes:0x6fbb81d8"]),
    ("h-remaining", "ev-p3-arm-h-remaining", ["procedure_pseudo_code:0x6f1f2d80", "procedure_pseudo_code:0x6f1f1b00"]),
    ("i-bytes", "ev-p3-arm-i-bytes", ["read_bytes:0x6f1e4b60", "read_bytes:0x6f1e5b70"]),
]


def load_raw(rawdir, tag):
    hits = [f for f in glob.glob(os.path.join(rawdir, "out-*-*.json"))
            if tag in os.path.basename(f)]
    assert len(hits) == 1, (tag, hits)
    return hits[0]


def result_map(path):
    d = json.load(open(path, encoding="utf-8"))
    m = {}
    for r in d.get("results", []):
        c = r.get("call", {})
        key = "%s:%s" % (c.get("tool"), c.get("args", {}).get(
            "procedure") or c.get("args", {}).get("address") or c.get("args", {}).get("pattern"))
        sc = r.get("result", {}).get("structuredContent")
        if not isinstance(sc, dict):
            m[key] = None
            continue
        subj = sc.get("subject", {}).get("digest", {}).get("sha256", "")
        nr = sc.get("normalized_result", "")
        if isinstance(nr, (dict, list)):
            nr = json.dumps(nr, ensure_ascii=False)
        m[key] = (subj, nr)
    return m


def main():
    rawdir, out_path = sys.argv[1], sys.argv[2]
    lines = []
    emit = lines.append
    emit("E-0269 主摘要（ev-p3-arm 取证窗，2026-11-17）")
    emit("subject 断言：全部 raw subject.digest == %s（逐件核，见各行）" % SUBJ)
    emit("== 0. job × raw 台账 ==")
    store = {}
    for name, tag, keys in RAWS:
        p = load_raw(rawdir, tag)
        sha = hashlib.sha256(open(p, "rb").read()).hexdigest()
        store[name] = result_map(p)
        emit("  %-14s %-28s sha256=%s" % (name, os.path.basename(p), sha[:16]))
    emit("")
    emit("== 1. subject 断言机械核 ==")
    bad = []
    for name, _, keys in RAWS:
        for k, v in store[name].items():
            if v is not None and v[0] != SUBJ:
                bad.append((name, k, v[0]))
    emit("  非同值 subject=%d（零=全钉）" % len(bad))
    for b in bad:
        emit("   BAD %s %s %s" % b)

    def body(name, key):
        v = store[name].get(key)
        return v[1] if v and v[1] else "(空/失败=不算证据)"

    emit("")
    emit("== 2. fire 站汇编（0x6f27c020）==")
    emit(body("a-kind", "procedure_assembly:0x6f27c020"))
    emit("== 3. 七槽跳表（read_bytes 0x6f279210 28B）==")
    rb = body("a-kind", "read_bytes:0x6f279210")
    j = json.loads(rb)
    dws = struct.unpack("<7I", bytes.fromhex(j["bytes_hex"]))
    emit("  dwords(kind0..6) = " + " ".join("0x%08x" % x for x in dws))
    emit("  → kind0=0x6f2791a8 直返/kind1=0x6f2791b4 取反/kind2=0x6f2791a8 直返/kind3=0x6f2791c5 差异")
    emit("    /kind4=0x6f2791db 与升/kind5=0x6f2791f7 或非升/kind6=0x6f2791db 与升（>6 default 0x6f279204）")
    emit("== 4. CTriggerWar3 ctor（FUN_6f277600 全写值，298B 单块）==")
    emit(body("a2-ctor", "procedure_assembly:0x6f277600"))
    emit("== 5. ctor 包装对+生命周期 ==")
    emit("-- FUN_6f279f00（无参构造包装：6f04d150 分配+ctor）--")
    emit(body("a5-ctorcallers", "procedure_pseudo_code:0x6f279f00"))
    emit("-- InstanceGenerator<CTriggerWar3> vt 0x6f975330（slot0=6f279f00 构造/slot1=0x6f2795a0 回收/slot2=0x6f279150 归池）--")
    emit(body("a11-genvt", "address_name:0x6f975330"))
    emit(body("a11-genvt", "procedure_pseudo_code:0x6f2795a0"))
    emit("== 6. 嵌入 Integer（IntMini）对象 ==")
    emit("-- address_name 0x6f96fd88 --")
    emit(body("a4-colname", "address_name:0x6f96fd88"))
    emit("-- 全库引用站（search_bytes 88fd966f）：ctor×2+FUN_6f1ffd80/FUN_6f2003e0×2/0x6f201e49/FUN_6f262a60(CGameState ctor 嵌 Integer/Float 同型)/FUN_6f5097d0×2/.data 0x6fb68dd8 静态实例 --")
    emit(body("a3-integer", "search_bytes:88fd966f")[:1400])
    emit("-- IntMini vt 槽：slot2=FUN_6f043e10 detach(handle/tag 回写 −1)/slot4=FUN_6f043e40 resolve→[agent+0x30]/slot5=FUN_6f043e60 链取 [x+0x54] --")
    emit(body("a6-agentinit", "procedure_pseudo_code:0x6f043e10"))
    emit("== 7. TriggerEvaluate 链（asm）==")
    emit("-- native 0x6f1f90e0（null→EAX=0=false；命中→ECX=对象尾跳 6f2798b0）--")
    emit(body("a-kind", "procedure_assembly:0x6f1f90e0"))
    emit("-- FUN_6f2798b0（host 会话→ctx 压槽2{2,trig,0}→6f279170(ECX=trig)→回值）--")
    emit(body("a-kind", "procedure_assembly:0x6f2798b0"))
    emit("== 8. 注册体/分配器/会话负观察（attach 静态死路段）==")
    emit("-- FUN_6f2651d0 句柄注册体（对象 +0xc/+0x10={handle,tag} 先 6f037350 解析，幂等查+0x100000 基分配+0x80267 事件）--")
    emit(body("a8-domain", "procedure_pseudo_code:0x6f2651d0")[:1500])
    emit("-- FUN_6f04d150 CDataAllocator 分配（param_1=0 不清零；6f279f00 传 0）--")
    emit(body("a6-agentinit", "procedure_pseudo_code:0x6f04d150")[:900])
    emit("-- FUN_6f1c3200 会话惰建（零 attach 面）--")
    emit(body("a9-attach2", "procedure_pseudo_code:0x6f1c3200"))
    emit("-- FUN_6f039810 = [IntMini] 调试 dump（slot17 六连=调试面非 attach）--")
    emit(body("a7-attach", "procedure_pseudo_code:0x6f039810"))
    emit("-- FUN_6f278690 AddAction 核（+0x40 动作链头插；零 +0x48/+0x64 写）--")
    emit(body("a9-attach2", "procedure_pseudo_code:0x6f278690")[:1200])
    emit("-- FUN_6f262a60 CGameState ctor（Integer/Float 同型嵌入 {-1,-1} 佐证）--")
    emit(body("a5-ctorcallers", "procedure_pseudo_code:0x6f262a60")[:1000])
    emit("== 9. 组枚举域 ==")
    emit("-- FUN_6f211410 空间枚举核（filter/count→FUN_6f222c60；[代理+0x44] 类型过滤位；FUN_6f02f3c0 半径查询+收集回调 FUN_6f2162f0+0x14fd0000 基掩码）--")
    emit(body("b-enum", "procedure_pseudo_code:0x6f211410"))
    emit("-- FUN_6f2123d0 ForGroup 每成员跳板（ctx 压槽10=成员句柄→JASS code 调 FUN_6f1da9a0→ctx 弹槽10；恒返 1）--")
    emit(body("b-enum", "procedure_pseudo_code:0x6f2123d0"))
    emit("-- FUN_6f275d90 组快照收集（[ECX+0xc] 成员链→动态数组+引用计数）--")
    emit(body("b-enum", "procedure_pseudo_code:0x6f275d90")[:1100])
    emit("-- callers：6f211410={0x6f1e6960 InRange,0x6f1e6990 InRangeCounted}；6f2123d0=[]（函数指针引用）--")
    emit(body("b-enum", "procedure_callers:0x6f211410"))
    emit("== 10. GetEnumUnit 字节解码（0x6f1e21b0 17B）==")
    rb = body("f-round3", "read_bytes:0x6f1e21b0")
    j = json.loads(rb)
    emit("  bytes=%s" % j["bytes_hex"])
    emit("  解码：MOV ECX,[0x6fbe4238]; CALL 0x6f103200; PUSH 0xA; MOV ECX,EAX; CALL 0x6f26b670; RET")
    emit("  ⇒ GetEnumUnit = ctx 槽 10 读回（FUN_6f26b670(ctx,10)；与 GetExpiredTimer=FUN_6f26b670(ctx,5) 同族）")
    emit("== 11. 软浮点三角/根 ==")
    emit("-- Sin 包装 0x6f1f8070 / Cos 包装 0x6f1dbb40 = 纯尾跳 --")
    emit(body("e-round2", "procedure_pseudo_code:0x6f1f8070"))
    emit(body("e-round2", "procedure_pseudo_code:0x6f1dbb40"))
    emit("-- Sin 核 6f054090 asm（象限=(int>>18)&3）--")
    emit(body("f-round3", "procedure_assembly:0x6f054090"))
    emit("-- Cos 核 6f0535a0 asm（唯一差异：SAR 后 INC EBX=象限+1）--")
    emit(body("f-round3", "procedure_assembly:0x6f0535a0")[:1200])
    emit("  ⇒ 表 0x6f953fc4..0x6f954fcc（1024 系数对；偶象限正向 [EDX*4+0x6f953fc8/fcc]，奇象限倒向 0x6f954fc4/c8 尾指针）+MUL 定点插值+象限 bit1 取负+6f053b90 标度")
    emit("-- Atan2 核 6f0533c0（常数 DAT_6fbb81d8/_DAT_6fb598b8/DAT_6fb598c0/DAT_6fb59448；嵌 6f053ff0 沿留）--")
    emit(body("f-round3", "procedure_pseudo_code:0x6f0533c0")[:1400])
    emit("-- Sqrt 核 6f054290（0xb504/0xb505 魔数指数构造；嵌 6f054340 沿留）--")
    emit(body("f-round3", "procedure_pseudo_code:0x6f054290"))
    emit("-- SquareRoot native 0x6f1f80a0（|x| 门+6f054290）--")
    emit(body("c-softfloat-rng", "procedure_pseudo_code:0x6f1f80a0"))
    emit("-- 常数与表 dump（g-tables）--")
    for k in ("read_bytes:0x6fbb81d8",):
        jj = json.loads(body("g-tables", k))
        emit("  0x6fbb81d8 = 0x%s" % jj["bytes_hex"])
    for name, tag, keys in RAWS:
        if name != "g-tables":
            continue
        v = store[name].get("read_bytes:0x6f953fc4")
        jj = json.loads(v[1])
        emit("  sin 表 0x6f953fc4 len=%dB sha256=%s" % (
            jj["returned_bytes"], hashlib.sha256(bytes.fromhex(jj["bytes_hex"])).hexdigest()))
    emit("== 12. RNG ==")
    emit("-- GetRandomInt 0x6f1e43e0 asm（ECX=[0x6fbc5fb0]→FUN_6f199400→MUL ESI→LEA EAX,[EDI+EDX]）--")
    emit(body("c-softfloat-rng", "procedure_assembly:0x6f1e43e0"))
    emit("  ⇒ RNG 状态单例=*0x6fbc5fb0（JASS 会话管理器首域）；终值=low+(u64)rand*(span+1)>>32")
    emit("-- GetRandomReal 0x6f1e4420 asm（|low|<1.6e-7→low；交换；frac=(rand&0x7fffff)|0x3f800000；两软乘+装回）--")
    emit(body("c-softfloat-rng", "procedure_assembly:0x6f1e4420"))
    emit("  ⇒ 同 RNG 单例 [0x6fbc5fb0]；DAT_6fbb81d0=0.0f 槽参与装配")
    emit("== 13. NewSoundEnvironment（0x6f1f15b0 LT 停点）==")
    emit(body("d-ltsound", "procedure_pseudo_code:0x6f1f15b0"))
    emit("  ⇒ 两调用薄包装：FUN_6f0516f0（RCString 串访问）+FUN_6f33afa0（声音环境施加域）；静态 callers=[]（注册带唯一引用形）")
    emit("== 14. RemoveLocation/PauseTimer/读侧两体 ==")
    emit("-- RemoveLocation 0x6f1f2d80（FUN_6f1d0010 门→vt+0x5c 析构槽第四成员）--")
    emit(body("h-remaining", "procedure_pseudo_code:0x6f1f2d80"))
    emit("-- PauseTimer 0x6f1f1b00（FUN_6f1d0dd0 门→FUN_6f2227f0 暂停核）--")
    emit(body("h-remaining", "procedure_pseudo_code:0x6f1f1b00"))
    emit("-- GetSoldUnit 0x6f1e4b60 / GetTrainedUnit 0x6f1e5b70 字节（反编译拒绝；事件键门控读侧形）--")
    for k in ("read_bytes:0x6f1e4b60", "read_bytes:0x6f1e5b70"):
        jj = json.loads(body("i-bytes", k))
        emit("  %s = %s" % (k.split(":")[1], jj["bytes_hex"]))
    emit("  解码形：CALL 0x6f1e5d90（事件键查询）→ADD EAX,0x80200→SUB 常量键（Sold=0x8030d 段/Trained=0x80222）→JZ 匹配臂→解析+返单位")
    emit("  ⇒ E-0253 §10「natives.txt fn 锚可疑」勘误候选可销：锚有效（真函数首），Ghidra 拒译非锚错")

    text = "\n".join(lines) + "\n"
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print("sha256=%s lines=%d" % (hashlib.sha256(text.encode()).hexdigest(), len(lines)))


if __name__ == "__main__":
    main()
