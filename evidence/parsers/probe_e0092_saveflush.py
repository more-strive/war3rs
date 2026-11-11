# probe_e0092_saveflush.py v1 (2026-11-11, 第十九窗/取证线)
# E-0092 存档写线落盘面收口：从 5 份新 raw + 4 份在库 raw 机械提取并断言 AsyncFile/OsNet
# 落盘链全部定案事实；RTTI COL 零桥直读三张表类名（读 testdata 基准 Game.dll，只读）。
# 确定性：无时间戳、固定顺序、双跑同哈希。摘要写 evidence/summaries/e0092-saveflush.txt。
# 断言失败即退出码非零；空结果/isError 不构成证据（按 AGENTS 纪律显式失败）。
import json, hashlib, struct, sys, os

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAW = os.path.join(REPO, 'evidence', 'raw')
GAME_DLL = os.path.join(REPO, 'testdata', 'WarcraftIIIFrozenThrone', 'Game.dll')
TARGET_SHA = 'e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a'
OUT = os.path.join(REPO, 'evidence', 'summaries', 'e0092-saveflush.txt')

NEW_RAW = [
    'out-20261111023225-e92a-saveflush-l7cs.json',
    'out-20261111023804-e92b-savequeue-8kg7.json',
    'out-20261111024113-e92c-savequeue3-v8he.json',
    'out-20261111024732-e92d-savequeue4-511s.json',
    'out-20261111025026-e92e-savequeue5-4z9d.json',
]
REF_RAW = [
    ('out-20261110141015-e80a-session-aklk.json', ['0x6f2f2a80']),
    ('out-20261110141510-e81a-bitwrite-5qqp.json', ['0x6f878ec0', '0x6f2f1fc0', '0x6f886cb0', '0x6f887530']),
    ('out-20261110141906-e82a-flush-hc34.json', ['0x6f879dd0', '0x6f887830']),
    ('out-20261110140115-e76a-savegame-slots-vbak.json', ['0x6f2f1db0', '0x6f2f33c0']),
]

def load_raw(name):
    path = os.path.join(RAW, name)
    data = open(path, 'rb').read()
    d = json.loads(data.decode('utf-8'))
    bodies = {}
    xrefs = {}
    reads = {}
    resolves = {}
    for r in d['results']:
        rec = json.loads(''.join(c.get('text', '') for c in r['result'].get('content', []) if c.get('type') == 'text'))
        assert rec['subject']['digest']['sha256'] == TARGET_SHA, (name, 'subject hash mismatch')
        assert not rec.get('isError'), (name, 'isError')
        nr = rec.get('normalized_result', {})
        op = rec.get('operation')
        if op == 'batch_decompile':
            for it in nr.get('items', []):
                if it.get('status') != 'ok':
                    # 显式失败不构成证据：0x6f2f35b0 是 E-0076 回调对的 LAB 地址，
                    # Ghidra 无独立过程可反编——记入 FAILS，唯一放行项。
                    assert it['address'] == '0x6f2f35b0', (name, it.get('address'), it.get('status'))
                    FAILS.append((name, it['address'], it.get('status')))
                    continue
                bodies[it['address']] = it.get('pseudocode') or ''
        elif op == 'xrefs':
            xrefs[r['call']['args']['address']] = nr if isinstance(nr, list) else nr.get('references', nr)
        elif op == 'read_bytes':
            reads[r['call']['args']['address']] = nr.get('bytes_hex')
        elif op == 'resolve_containing_procedure':
            res = nr.get('result') or nr
            proc = (res.get('procedure') or {}) if isinstance(res, dict) else {}
            resolves[r['call']['args']['address']] = proc.get('address')
    return bodies, xrefs, reads, resolves, hashlib.sha256(data).hexdigest()

B, X, RD, RS, SHAS = {}, {}, {}, {}, {}
FAILS = []  # 显式未取得项
for name in NEW_RAW:
    b, x, rd, rs, sha = load_raw(name)
    B.update(b); X.update(x); RD.update(rd); RS.update(rs); SHAS[name] = sha
for name, addrs in REF_RAW:
    b, x, rd, rs, sha = load_raw(name)
    for a in addrs:
        assert a in b, (name, 'expected body missing', a)
    B.update(b); SHAS[name] = sha

A = []  # assertion log
def chk(cond, label):
    assert cond, ('ASSERT FAIL', label)
    A.append(label)

def norm(s):
    return ''.join(s.split())

# ---- 事实① 位写调度层终点 = ASYNCFILEOP 入队（E-0082 未决①闭合）
b = norm(B['0x6f878cc0'])
chk('FUN_6f78a4a0(&local_8,&local_c,0,0)' in norm(B['0x6f878cc0']), 'F1 6f878cc0 回收器取节点')
chk('local_c<0x30' in b.replace(' ', ''), 'F1 6f878cc0 节点最小 0x30')
chk('local_8[6]=param_1' in b and 'local_8[4]=param_2' in b and 'local_8[5]=param_3' in b, 'F1 6f878cc0 节点字段 4/5/6=p2/p3/p1')
chk('local_8[7]=param_4' in b and 'local_8[8]=param_5' in b and 'local_8[10]=param_6' in b and 'local_8[0xb]=param_7' in b and 'local_8[9]=0' in b, 'F1 6f878cc0 节点字段 7/8/9/10/b')
chk('in_ECX+0x54' in b and 'in_ECX+0x58)=1' in b, 'F1 6f878cc0 会话序号计数器 +0x54/+0x58 回绕旗标')
chk('piVar5[2]=uVar1' in b, 'F1 6f878cc0 节点+0x8=序号（桶键）')
chk('(uVar1&7)*3+0x17' in b, 'F1 6f878cc0 插入桶基 +0x5C+（seq&7)*0xC')
chk('FUN_6f1577e0()' in b and 'FUN_6f158440()' in b, 'F1 6f878cc0 临界区进/出对')
chk('FUN_6f878cc0(0,param_1,param_2,in_EDX,param_3,param_4,param_5)' in norm(B['0x6f879dd0']), 'F1 6f879dd0 七参直传（首参=操作类型0）')
chk('FUN_6f879700()' in norm(B['0x6f879dd0']) and 'FUN_6f164310(param_1,param_2,param_3,uVar2)' in norm(B['0x6f879dd0']), 'F1 6f879dd0 入队→引用计数→传输投递序')
chk('FUN_6f878e00(uVar2)' in norm(B['0x6f879dd0']) and 'FUN_6f8792e0()' in norm(B['0x6f879dd0']), 'F1 6f879dd0 失败清理对')
chk(norm(B['0x6f878ec0']).startswith('voidFUN_6f878ec0') and 'FUN_6f879dd0(param_1,param_2,param_3,param_4,param_5)' in norm(B['0x6f878ec0']), 'F1 6f878ec0=纯thunk→6f879dd0')

# ---- 事实② 引用计数/唤醒原语（E-0082 未决③闭合）
chk('FUN_6f152c10()' in norm(B['0x6f879700']), 'F2 6f879700=thunk→6f152c10')
b = norm(B['0x6f152c10'])
chk('LOCK()' in b and 'UNLOCK()' in b and '*in_ECX=*in_ECX+1' in b, 'F2 6f152c10=LOCK 原子自增')
b = norm(B['0x6f152ac0'])
chk('LOCK()' in b and '*in_ECX=*in_ECX+-1' in b, 'F2 6f152ac0=LOCK 原子自减')
chk('SetEvent' in B['0x6f1587b0'], 'F2 6f1587b0=SetEvent')
b = norm(B['0x6f8792e0'])
chk('FUN_6f152ac0()' in b and 'in_ECX+0x20' in b and 'FUN_6f1587b0()' in b, 'F2 6f8792e0=计数归零+0x20置位→SetEvent 唤醒')
b = norm(B['0x6f878e00'])
chk('s___AUASYNCFILEOP___6fb8a8bc' in b and 'FUN_6f78a5c0(piVar3,0x30' in b, 'F2 6f878e00=按序号回收 ASYNCFILEOP 节点（__AUASYNCFILEOP__ 标签）')
chk('in_ECX+100+(param_1&7)*0xc' in b, 'F2 6f878e00 序号桶查表基 +0x64(=十进制100)+(seq&7)*0xC')
chk('FUN_6f78a5c0' in norm(B['0x6f78a5c0']) and 'Ordinal_401(in_ECX[2]*0xc+4,"CDataRecycler.cpp",0x60,0)' in norm(B['0x6f78a5c0']), 'F2 6f78a5c0=CDataRecycler.cpp:0x60 回收（耗尽走 vtable+0x10 释放）')

# ---- 事实③ 文件上下文链 = AsyncFile 对象族（E-0082 未决②闭合）
chk('Ordinal_401(200,"AsyncFile.cpp",0x116,0' in norm(B['0x6f8791d0']), 'F3 6f8791d0 构造 200B AsyncFile.cpp:0x116 对象')
chk('AsyncFile::vftable' in B['0x6f878760'], 'F3 6f878760 构造体装 AsyncFile::vftable')
chk('TInstanceRecycler<ASYNCFILEOP>::vftable' in B['0x6f878760'], 'F3 6f878760 内嵌 TInstanceRecycler<ASYNCFILEOP>')
chk('FUN_6f771ab4(in_ECX+0x17,0xc,8,&LAB_6f2f18c0,FUN_6f2f1b20)' in norm(B['0x6f878760']), 'F3 6f878760 0xC×8 回调队列（NetGameStore 族回调）')
chk('in_ECX[0x30]=puVar1' in norm(B['0x6f878760']) or '*puVar1=puVar1' in norm(B['0x6f878760']), 'F3 6f878760 +0xC0 哨兵自指链表初始化')
xs = sorted(X['0x6fbf169c'])
chk(xs == sorted(['0x6f878f39','0x6f878f67','0x6f87927d','0x6f87935d','0x6f879427','0x6f8794ca','0x6f879516','0x6f87958d','0x6f8795ff','0x6f879b21','0x6f879d5a','0x6f879df1']), 'F3 DAT_6fbf169c 链头 xrefs=12 址全录')
owners = sorted(set(v for v in RS.values() if v) if RS else [])
for addr in ['0x6f878f39','0x6f87927d','0x6f87935d','0x6f879427','0x6f8794ca','0x6f879b21','0x6f879d5a','0x6f879df1']:
    chk(addr in RS, 'F3 链引用址容器已解析 ' + addr)
exp_owner = {'0x6f878f39':'0x6f878ef0','0x6f878f67':'0x6f878ef0','0x6f87927d':'0x6f8791d0','0x6f87935d':'0x6f879340',
             '0x6f879427':'0x6f878c90','0x6f8794ca':'0x6f8794a0','0x6f879516':'0x6f8794a0','0x6f87958d':'0x6f8794a0',
             '0x6f8795ff':'0x6f8794a0','0x6f879b21':'0x6f879b00','0x6f879d5a':'0x6f879d10','0x6f879df1':'0x6f879dd0'}
for k, v in exp_owner.items():
    chk(RS.get(k) == v, 'F3 容器归属 ' + k + '->' + v)
chk('(**(code**)*puVar1)(1)' in norm(B['0x6f878ef0']) or '(**(code**)(*puVar1))(1)' in norm(B['0x6f878ef0']), 'F3 6f878ef0 拆链后 vcall slot0(1)=析构')
chk('FUN_6f158940(0xffffffff)' in norm(B['0x6f878ef0']), 'F3 6f878ef0 拆链等待工作者排空')
chk('WaitForSingleObject' in B['0x6f158940'], 'F3 6f158940=WaitForSingleObject(超时参)')
b = norm(B['0x6f8794a0'])
chk('switch(param_3)' in b and 'case0:' in b and 'case2:' in b and 'case3:' in b and 'case4:' in b, 'F3 6f4a 六路控制分发 case0/2/3/4/5')
chk('FUN_6f1645d0()' in b and '(iVar2+0x10)=uVar1' in b, 'F3 6f4a case0 绑定通知→ctx+0x10')
chk('FUN_6f8790d0(' in b and 'FUN_6f8792e0()' in b, 'F3 6f4a case4/5 post+释放')
chk('in_ECX+0xc0' in norm(B['0x6f8790d0']), 'F3 6f8790d0 按序号取完成节点→+0xC0 完成链表')

# ---- 事实④ 落盘链：OsNet 传输 + 工作者线程 + WriteFile（E-0080/E-0081 未决③闭合）
xs = sorted(X['0x6f94e174'])
chk(xs == sorted(['0x6f055aac','0x6f055ad8','0x6f055b03','0x6f055b26','0x6f055b45','0x6f155a64','0x6f155d85','0x6f156f23','0x6f166330','0x6f1663f0','0x6f166ce7']), 'F4 WriteFile IAT xrefs=11 址全录')
for k, v in {'0x6f055aac':'0x6f055a50','0x6f155a64':'0x6f1559a0','0x6f155d85':'0x6f155ab0','0x6f156f23':'0x6f156f00',
             '0x6f166330':'0x6f166300','0x6f1663f0':'0x6f166370','0x6f166ce7':'0x6f166c80'}.items():
    chk(RS.get(k) == v, 'F4 WriteFile 调用容器 ' + k + '->' + v)
b = norm(B['0x6f166c80'])
chk('WaitForSingleObject' in b and 'SetFilePointer' in b and 'WriteFile' in b and 'ReadFile' in b, 'F4 6f6c80 工作者主循环=等待/寻址/写/读')
chk('iVar1+0x14)' in b and 'iVar1+0x10)' in b, 'F4 6f6c80 节点+0x10/+0x14=64 位文件偏移（SetFilePointer 低/高）')
chk('iVar1+0x30)' in b and 'iVar1+0x28)' in b, 'F4 6f6c80 工作节点 buf@+0x30 len@+0x28')
chk('(**(code**)(*piVar3+0x1c))(iVar1+8,param_1,BVar4)' in b, 'F4 6f6c80 写完成回调 vtable+0x1c')
chk('piVar3[0x1b]==-1' in b, 'F4 6f6c80 句柄 -1 退出')
chk('PostQueuedCompletionStatus' in B['0x6f166300'], 'F4 6f6300 IOCP 变体（OVERLAPPED node+8 + 完成端口）')
chk('WSAGetLastError' in B['0x6f166370'] and 'DAT_6fbe34d0' in B['0x6f166370'], 'F4 6f6370 socket 变体（DAT_6fbe34d0=send 指针）')
chk('Ordinal_401(0x2c,"W32\\\\OsTcp.cpp",0x1499,0)' in norm(B['0x6f164d90']) or 'Ordinal_401(0x2c,"W32\\OsTcp.cpp",0x1499,0)' in norm(B['0x6f164d90']), 'F4 6f4d90 OsTcp.cpp:0x1499 0x2C 传输节点')
chk('in_ECX[0x20]' in norm(B['0x6f164d90']) and '(*in_ECX+0x2c))(piVar3)' in norm(B['0x6f164d90']), 'F4 6f4d90 入 +0x80 队列+vtable+0x2c 分发')
chk('Ordinal_401(0x34,"W32\\\\OsTcp.cpp",0x146c,0)' in norm(B['0x6f162c40']) or 'Ordinal_401(0x34,"W32\\OsTcp.cpp",0x146c,0)' in norm(B['0x6f162c40']), 'F4 6f2c40 OsTcp.cpp:0x146c 0x34 节点')
chk('CreateFileA' in B['0x6f1607a0'] and 'OsNet::FILECONNECT::vftable' in B['0x6f1607a0'], 'F4 6f07a0 CreateFileA→OsNet::FILECONNECT')
b = norm(B['0x6f164310'])
chk('Ordinal_465(0x57)' in b and 'FUN_6f1681a0' in b, 'F4 6f164310=守卫→6f1681a0（ECX 空走 Ordinal_465(0x57)）')
b = norm(B['0x6f1681a0'])
chk('FUN_6f162c40' in b and 'in_ECX[0x1b]==-1' in b and '(*in_ECX+0x28))(uVar1)' in b, 'F4 6f681a0 CS+0x44/句柄-1门/0x34 节点/vtable+0x28')
chk('WriteFile' in B['0x6f156f00'] and 'Ordinal_465(0x57)' in B['0x6f156f00'], 'F4 6f6f00 同族守卫 WriteFile 薄包装')

# ---- 事实⑤ 块头/游标/校验源复核（在库 raw；块头类型=ChunkHeader）
b = norm(B['0x6f2f2a80'])
chk('*param_1=puVar4[6]' in b and 'param_1[1]=param_2' in b, 'F5 6f2a80 块头 u16 类型=源+0xC、u16 序号=实参')
chk('FUN_6f2f1fc0()' in b and '>>0x10)^(ushort)uVar6' in b, 'F5 6f2a80 双校验折叠 (crc>>16)^crc')
chk('FUN_6f878ec0(*(undefined4*)(in_ECX+0x210),*(undefined4*)(in_ECX+0x214),8,0,puVar5)' in b, 'F5 6f2a80 头写调用 (cur_lo,cur_hi,8,0,hdr)')
chk('FUN_6f878ec0(*(undefined4*)(in_ECX+0x210),*(undefined4*)(in_ECX+0x214),*(undefined4*)(puVar4+6),1,puVar4)' in b, 'F5 6f2a80 载荷写调用 (cur_lo,cur_hi,源+0xC 长度,1,src)')
chk('0xfffffff7<uVar2' in b and 'CARRY4(uVar2,uVar3)' in b, 'F5 6f2a80 游标进位=低双字加法溢出')
chk('in_ECX+0x20c' in b and 'in_ECX+0x208' in b, 'F5 6f2a80 块计数+0x20C/最后块长+0x208')
chk('FUN_6f887830' in B['0x6f2f1fc0'], 'F5 6f1fc0 校验源=双 crc32 查询（Ghidra 栈参显示不全，EDX 域未开）')
chk('NetGameStore::vftable' in B['0x6f2f1c20'] and 'TInstanceRecycler<NetGameStore::ChunkHeader>::vftable' in B['0x6f2f1c20'], 'F5 6f1c20 NetGameStore 析构装 ChunkHeader 回收器')
chk('FUN_6f886c00' in B['0x6f2f1c20'] and 'FUN_6f8874f0' in B['0x6f2f1c20'], 'F5 6f1c20 写 deflate 会话 +0x1C/读 inflate 会话 +0x1D')
chk('thunk_FUN_6f878ef0' in norm(B['0x6f2f2c10']) and 'in_ECX+0x100' in norm(B['0x6f2f2c10']), 'F5 6f2c10 失败路径拆 AsyncFile ctx+清 +0x100')
chk('FUN_6f879720' in norm(B['0x6f879720']) and 'in_ECX+0x18' in norm(B['0x6f879720']) and 'in_ECX+0x30' in norm(B['0x6f879720']), 'F5 6f9720 管理器+0x18 序号分配→+0xC0 链表插入')

# ---- 事实⑥ 会话初始化域（E-0081 未决④闭合）
xs = X['0x6f886ec0']
chk(xs == ['0x6f2f1df5'], 'F6 deflate 会话初始化薄壳全引擎唯一调用点=0x6f2f1df5（槽11 写会话开启体）')
xs = sorted(X['0x6f887640'])
chk(xs == sorted(['0x6f2f3405', '0x6f807aa0', '0x6f887985']), 'F6 inflate 初始化薄壳 3 调用点')
chk(RS.get('0x6f807aa0') == '0x6f807a90' and RS.get('0x6f887985') == '0x6f887950', 'F6 非存档 inflate 消费者容器解析')
chk('FUN_6f887640(0x38)' in norm(B['0x6f807a90']) and 'in_ECX+0x8dc' in norm(B['0x6f807a90']), 'F6 6f07a90 非存档 inflate 消费者（0x8dc 域对象）')
xs = X['0x6f2f2050']
chk(sorted(xs) == ['0x6f965c94', '0x6f986444'], 'F6 槽13 thunk 零直接调用方，仅两表数据引用')
chk(RD.get('0x6f94e174') == '006fb500', 'F6 WriteFile IAT 槽读证实基址 0x6F000000')
hex640 = RD.get('0x6fa69040')
chk(hex640 == '0000000000000000105c886f0400040008000400605d886f0400050010000800605d886f0400060020002000605d886f04000400100010003060886f08001000', 'F6 zlib 静态区 0x6fa69040 64B 转写锚')

# ---- 事实⑦ RTTI COL 零桥直读三张表类名（读 testdata Game.dll，只读）
img = open(GAME_DLL, 'rb').read()
assert img[:2] == b'MZ', 'PE MZ'
pe = struct.unpack_from('<I', img, 0x3c)[0]
assert img[pe:pe+4] == b'PE\0\0'
nsec = struct.unpack_from('<H', img, pe+6)[0]
opt = struct.unpack_from('<H', img, pe+20)[0]
base = struct.unpack_from('<I', img, pe+24+28)[0]
secs = []
for i in range(nsec):
    o = pe+24+opt+i*40
    name = img[o:o+8].rstrip(b'\0').decode('ascii', 'replace')
    va, vsz = struct.unpack_from('<II', img, o+12)[0:2]
    pr, psz = struct.unpack_from('<II', img, o+20)[0:2]
    secs.append((name, va, vsz, pr, psz))
def va2off(va):
    rva = va - base
    for name, sva, vsz, pr, psz in secs:
        if sva <= rva < sva + max(vsz, psz):
            return pr + (rva - sva)
    raise AssertionError('va unmapped 0x%x' % va)
def rd32(va):
    return struct.unpack_from('<I', img, va2off(va))[0]
def cstr(va):
    o = va2off(va)
    e = img.index(b'\0', o)
    return img[o:e].decode('utf-8', 'replace')
def demangle(n):
    t = n
    if t.startswith('.?AV'):
        t = 'class ' + t[4:]
    elif t.startswith('.?AU'):
        t = 'struct ' + t[4:]
    else:
        return n
    t = t.rstrip('@')
    return t.replace('@', '::')
RTTI = {}
for vt in (0x6f986410, 0x6f9863f8, 0x6f965c60):
    col = rd32(vt - 4)
    sig, off, cdoff, td_va, cd, self_va = struct.unpack_from('<6I', img, va2off(col))
    assert sig == 0, ('COL sig', hex(sig))
    name = cstr(td_va + 8)  # x86: COL.pTypeDescriptor = 绝对 VA
    RTTI[vt] = (hex(col), name, demangle(name))
chk(RTTI[0x6f965c60][1] == '.?AVCSaveGame@@', 'F7 0x6f965c60 主表 RTTI=' + RTTI[0x6f965c60][2])
chk(RTTI[0x6f986410][1] == '.?AVNetGameStore@@', 'F7 0x6f986410 主表 RTTI=' + RTTI[0x6f986410][2])
chk('TInstanceRecycler' in RTTI[0x6f9863f8][1] and 'ChunkHeader' in RTTI[0x6f9863f8][1], 'F7 前邻 5 槽小表 RTTI=' + RTTI[0x6f9863f8][2])

# ---- 摘要（自足、确定性）
L = []
L.append('# E-0092 存档写线落盘面收口：AsyncFile/OsNet 异步落盘链定案（摘要自足版）')
L.append('')
L.append('日期：2026-11-11（第十九窗/取证线/共享桥线）。目标：Game.dll sha256')
L.append('`%s`（全部 raw subject 逐份断言）。' % TARGET_SHA)
L.append('收口 E-0082 未决①②③（①③全闭、②对象面闭+键分配张力记未决）、未决④（静态域定案）、')
L.append('E-0080 未决③（落盘链）、E-0081 未决③④（落盘链/windowBits 域）。')
L.append('')
L.append('## 0. 投递')
L.append('')
for name in NEW_RAW:
    L.append('- `%s` sha256 `%s`' % (name, SHAS[name]))
L.append('')
L.append('在库复核 raw（零新取证）：`%s` 等 4 份（E-0076/E-0080/E-0081/E-0082）。' % REF_RAW[0][0])
L.append('job 配方：`evidence/jobs/job-e92a-saveflush.json` … `job-e92e-savequeue5.json`（5 份）。')
L.append('')
L.append('## 1. 定案总表（19 体 + 4 原语 + RTTI 直读）')
L.append('')
L.append('| 函数 | 定案 |')
L.append('|---|---|')
L.append('| FUN_6f878cc0 | **ASYNCFILEOP 入队原语**（E-0082 原注「位写基元」系误判）：回收器取 ≥0x30 节点，填 {+0x8=seq,+0x10/+0x14=64 位文件偏移,+0x18=操作类型(0=写会话/1=6f879b00 路),+0x1C=EDX 直通,+0x20=长度,+0x24=0,+0x28=旗标,+0x2C=buf}，会话 +0x54 u16 序号计数器（回绕置 +0x58 旗标→撞号走查），按 (seq&7) 插 8 桶表（插基 +0x5C/查基 +0x64 两表达式在案），临界区对 6f1577e0/6f158440 |')
L.append('| FUN_6f879dd0 | 写分发层（E-0082 在库体复核）：ECX 空返 0→锁A→沿 DAT_6fbf169c 链（node+0x8 next/+0xc=this 键）匹配会话→通知已绑(+0x10≠0)才走：6f878cc0(0,五参)→6f879700(引用计数++)→6f164310(传输投递)→失败 6f878e00(按序号回收)+6f8792e0(引用计数--) |')
L.append('| FUN_6f878ec0 | 纯 thunk→6f879dd0（五参直传） |')
L.append('| FUN_6f879700 | thunk→FUN_6f152c10 = LOCK 原子自增（会话引用计数++） |')
L.append('| FUN_6f8792e0 | FUN_6f152ac0（LOCK 自减）==0 且 ctx+0x20 置位 → FUN_6f1587b0=SetEvent 唤醒工作者 |')
L.append('| FUN_6f878e00 | 按序号查桶表（基 +0x64+（seq&7)*0xC）摘链 → FUN_6f78a5c0(node,0x30,`__AUASYNCFILEOP__`,-2) 回收——**节点类型=ASYNCFILEOP** |')
L.append('| FUN_6f8791d0 | **AsyncFile ctx 构造侧**：Ordinal_401(200,"AsyncFile.cpp",0x116) 200B 对象→6f878760 构造→6f879720 注册→6f1642c0→锁B 链查→vcall slot0(1) |')
L.append('| FUN_6f878760 | 构造体（**Ghidra 具名**）：`AsyncFile::vftable` + 内嵌 `TInstanceRecycler<ASYNCFILEOP>::vftable`（FUN_6f78a330(8,8)）+ 0xC×8 回调队列 FUN_6f771ab4(+0x5C,&LAB_6f2f18c0,FUN_6f2f1b20) + +0xC0 哨兵自指链表 |')
L.append('| FUN_6f879720 | ctx 注册：管理器 +0x18 u16 序号分配（回绕 +0x1C 旗标→锁A 全链撞号走查）→node+0xC=序号→锁B 自链表摘除→插管理器 +0xC0 链 |')
L.append('| FUN_6f878ef0 | ctx 拆除：锁A 链查命中→挂 +0x1C 栈锚→(+0x14≠0)→FUN_6f1642a0→**FUN_6f158940(0xffffffff)=WaitForSingleObject 等排空**→锁B 复查→vcall slot0(1)=析构 |')
L.append('| FUN_6f879d10 | ctx 关闭（+0x14 域）：锁B 链查→+0x20=栈锚→(+0x14≠0)→6f158940(-1) |')
L.append('| FUN_6f879340 | 列表 splice：锁A 链查→内锁→源 +0xC0 哨兵链整体并入 ctx +0xC0 链 |')
L.append('| FUN_6f878c90 | 队列放弃：锁A 链查→逐节点摘链→6f78a5c0 回收（__AUASYNCFILEOP__） |')
L.append('| FUN_6f8794a0 | **控制分发器** switch(param_3)：case0 绑通知（FUN_6f1645d0→ctx+0x10，+0x18 置位→SetEvent）；case2 清通知（FUN_6f1645f0）；case3 唤醒；case4/5 FUN_6f8790d0(post)+6f8792e0 |')
L.append('| FUN_6f8790d0 | 按序号查桶表→摘链→node+0x24=结果→再摘→**插 ctx +0xC0 完成链表** |')
L.append('| FUN_6f879b00 | 通知绑定路径 post：链查→+0x10≠0→6f878cc0(**1**,五参)→6f879700→FUN_6f1642e0(提交)→失败回收对→返 seq |')
L.append('| FUN_6f164310 | 守卫（ECX 空→Ordinal_465(0x57)）→FUN_6f1681a0：EnterCS(+0x44)→句柄[0x6C]==-1 门→FUN_6f162c40（**Ordinal_401(0x34,"W32\\\\OsTcp.cpp",0x146c)** 0x34 节点入 +0x74 队列）→vcall vtable+0x28 |')
L.append('| FUN_6f1642e0 | 守卫→FUN_6f164d90：**Ordinal_401(0x2c,"W32\\\\OsTcp.cpp",0x1499)** 0x2C 节点→句柄-1 则 Ordinal_403(delete)→入 +0x80 队列→vcall vtable+0x14 kick→vtable+0x2c 分发 |')
L.append('| FUN_6f166c80 | **AsyncFile 工作者线程主循环**：WaitForSingleObject(+0x8C 事件)→写队列(+0x78)：SetFilePointer(handle, *(i64*)(node+0x10)) + **WriteFile(handle, buf=*(node+0x30), len=*(node+0x28))** → vcall vtable+0x1c(完成回调)→读队列(+0x84) ReadFile 同构→vtable+0x20 回调→句柄==-1 退出 |')
L.append('| FUN_6f166300 | IOCP 变体：WriteFile(…, OVERLAPPED=node+8)，错误≠ERROR_IO_PENDING(0x3e5)→PostQueuedCompletionStatus |')
L.append('| FUN_6f166370 | socket 变体：DAT_6fbe34d0 非 0 走 send 指针（WSAGetLastError），否则 WriteFile |')
L.append('| FUN_6f1607a0 | 文件接入：CreateFileA(GENERIC_READ|WRITE, share, OPEN_EXISTING, FILE_FLAG_OVERLAPPED 按完成端口在档)→**`OsNet::FILECONNECT::vftable`** 0x24B 对象→FUN_6f160860 |')
L.append('| FUN_6f2f1c20 | **NetGameStore 析构体**：`NetGameStore::vftable`、写 deflate 会话 +0x1C→FUN_6f886c00、读 inflate 会话 +0x1D→FUN_6f8874f0、**`TInstanceRecycler<NetGameStore::ChunkHeader>::vftable`**→+0xE8——8B 块头类型=ChunkHeader RTTI 直证 |')
L.append('| FUN_6f2f2c10 | 块写失败路径：FUN_6f2f2f10→会话活跃(+0x100)→thunk 6f878ef0 拆 AsyncFile ctx→清 +0x100 |')
L.append('| FUN_6f2f2d80 | +0x104 旗标→FUN_6f156530 收尾 |')
L.append('| FUN_6f2f1fc0 | 校验源：两次 FUN_6f887830（zlib crc32）查询（Ghidra 栈参显示不全，EDX 域未开）→折叠公式见 F5 |')
L.append('| FUN_6f1611f0/6f160090 | InterlockedIncrement/Decrement(+0x14) 引用计数对；减到 0→vcall slot+0x10(1) 自毁 |')
L.append('| FUN_6f1577e0/6f158440 | Enter/LeaveCriticalSection 薄包装（E-0055 临界区对同族） |')
L.append('| FUN_6f156f00 | 同族守卫 WriteFile 薄包装（Ordinal_465(0x57) 空参门） |')
L.append('| FUN_6f807a90/6f887950 | 非存档 inflate 消费者两件（FUN_6f887640(0x38)，0x8dc 域对象/会话内复检） |')
L.append('')
L.append('## 2. 关键伪码摘录')
L.append('')
L.append('```')
L.append('FUN_6f878ec0(cur_lo=+0x210, cur_hi=+0x214, len, flag, buf)  [thunk]')
L.append('  → FUN_6f879dd0: 锁A → DAT_6fbf169c 链查 node+0xc==this → 通知(+0x10)已绑:')
L.append('      seq = FUN_6f878cc0(0, cur_lo, cur_hi, EDX, len, flag, buf)   // ASYNCFILEOP 入队')
L.append('      FUN_6f879700()                                               // 引用计数++')
L.append('      ok  = FUN_6f164310(cur_lo, cur_hi, len, seq)                 // OsTcp 传输投递')
L.append('      if (!ok) { FUN_6f878e00(seq); FUN_6f8792e0(); seq=0 }        // 回收+计数--')
L.append('    锁A 出 → 返 seq')
L.append('')
L.append('FUN_6f166c80 工作者: WaitForSingleObject(evt,INF) → 写队列: SetFilePointer(h, *(i64*)(n+0x10)) ;')
L.append('  WriteFile(h, *(n+0x30), *(n+0x28), &got, NULL) → vt+0x1c(n+8, got, ok) → vt+0x18() ；读队列 ReadFile 同构')
L.append('```')
L.append('')
L.append('## 3. 与 E-0080「位寻址流」口径的勘误')
L.append('')
L.append('E-0080 §2 读 Fun_6f2f2a80 时把会话 +0x210/+0x214 判为「64 位位游标」。本刀工作者侧')
L.append('实锚：+0x10/+0x14 字段直入 **SetFilePointer(h, low, &high, FILE_BEGIN)**——会话游标')
L.append('= **64 位文件偏移（字节）**，+8/+len 推进、低双字溢出进位（0xfffffff7<u 与 CARRY4 两形在案）。')
L.append('块头仍是 8B {u16 类型=源+0xC, u16 序号, u32 0, u16 校验1, u16 校验2}，校验折叠 (crc>>16)^crc；')
L.append('块计数 +0x20C、最后块长 +0x208 在案。')
L.append('')
L.append('## 4. RTTI COL 零桥直读（读 testdata Game.dll，只读，探针 §7；x86 COL.pTypeDescriptor=绝对 VA）')
L.append('')
for vt, (col, raw_name, pretty) in sorted(RTTI.items()):
    L.append('- vtable `%s`：COL `%s` → TypeDescriptor 名 `%s` → **%s**' % (hex(vt), col, raw_name, pretty))
L.append('')
L.append('**命名正名（E-0067/E-0076 记名勘正）**：存储层主虚表基址 **0x6f986410** 的 RTTI 类型名是')
L.append('**NetGameStore**（非 E-0067 所记「CDataStoreChunked」——FUN_6f2f1c20 的 `NetGameStore::vftable`、')
L.append('`TInstanceRecycler<NetGameStore::ChunkHeader>` 与 OsNet::FILECONNECT 符号三线互证；E-0067/E-0076')
L.append('事实面不受影响，仅类名按 RTTI 正名）。前邻 5 槽小表 0x6f9863f8 = **TInstanceRecycler<NetGameStore::')
L.append('ChunkHeader> 自身虚表**（槽值 0x6f2f1cd0/0x6f2f1da0/0x6f78a3c0/0x6f78a670/0x6f78a470——即会话')
L.append(' +0xE8 域挂的块头回收器，vtable+0x10=释放槽，与 FUN_6f78a5c0 的 vcall 对齐）。CSaveGame 主表')
L.append(' 0x6f965c60 RTTI=CSaveGame 直证；槽 0-3 与 NetGameStore 表逐址相同（E-0076 断言成立=继承零覆写），')
L.append('槽13=FUN_6f2f2050 两表共享写 thunk。')
L.append('')
L.append('## 5. 域结论')
L.append('')
L.append('- **windowBits 域（E-0081 未决④）**：deflate 会话初始化薄壳 FUN_6f886ec0 全引擎**唯一**调用点')
L.append('  0x6f2f1df5=CSaveGame 槽 11 写会话开启体（E-0076 在库）——写侧 windowBits=15 唯一实例；')
L.append('  inflate 薄壳 FUN_6f887640 三调用点=槽 12 读会话开启体 + 0x6f807a90/0x6f887950 两非存档消费者。')
L.append('- **块头类型/序号域（E-0082 未决④）**：序号=会话 +0x54 u16 单调计数（回绕 +0x58 旗标）；')
L.append('  类型=源缓冲 +0xC 槽（压缩泵写入侧，zlib 域 E-0081 已归公开源码域，静态未枚举）；')
L.append('  槽13 thunk 零直接代码调用方（仅 CSaveGame 0x6f965c94 / NetGameStore 0x6f986444 两表数据引用）。')
L.append('- **落盘链（E-0080 未决③/E-0081 未决③）**：会话 →6f878ec0→6f879dd0（链查+通知门）→ASYNCFILEOP')
L.append('  入队+计数++→OsTcp 传输投递（0x34/0x2C 节点双队列 +0x74/+0x80）；AsyncFile 工作者线程')
L.append('  （6f166c80 同步 SetFilePointer+WriteFile/ReadFile；6f166300 IOCP OVERLAPPED+完成端口；')
L.append('  6f166370 socket send 变体）→完成回调 vtable+0x1c/+0x20→+0xC0 完成链表；文件接入=CreateFileA')
L.append('  →OsNet::FILECONNECT；失败=6f2f2c10 拆 ctx+清会话位。')
L.append('- **上下文链（E-0082 未决②）**：DAT_6fbf169c=AsyncFile 对象链（node+0x8 next/+0xc 键/+0x10 通知/+0x14')
L.append('  等待事件/+0x18/+0x1c 唤醒旗标/+0xC0 完成链表哨兵），构造 6f8791d0→6f878760（200B，AsyncFile.cpp:0x116），')
L.append('  拆除 6f878ef0（WaitForSingleObject 排空→vcall slot0(1)）。**键分配张力**：6f879720 给 node+0xC')
L.append('  分配管理器 +0x18 u16 计数器值，而 6f879dd0 以会话 this 指针匹配 node+0xC——两读法并存，')
L.append('  汇编层复核未做（记未决①）。')
L.append('')
L.append('## 6. 未决')
L.append('')
L.append('① AsyncFile ctx 键域双读法张力（见 §5）；② FUN_6f887830 校验查询的被哈希域（Ghidra 栈参显示')
L.append('不全，EDX 来源函数未开）；③ 工作者节点（+0x28 len/+0x30 buf）与会话 ASYNCFILEOP（+0x28 旗标/')
L.append('+0x2C buf）字段错位一跳——转换发生在 6f164d90/OsTcp 队列→工作者队列之间，逐字段汇编复核未做；')
L.append('④ FUN_6f160390（6f878ca0 thunk 目标）、FUN_6f160860、FUN_6f1642a0 内 jumptable、FUN_6f2f2f10/')
L.append('6f156530、6f1611f0 上层会话绑定面未开；⑤ WriteFile 另 4 个调用容器（0x6f055a50/0x6f1559a0/')
L.append('0x6f155ab0/0x6f156f00 的存档相关性归 0x6f05xxx/0x6f155xxx 区域函数面，本刀未逐体归因，仅容器')
L.append('解析在案）；⑥ Ordinal_465(0x57) Storm 侧语义（E-0033 未决沿，需切桥目标，不在本刀）。')
L.append('')
L.append('## 7. 复现')
L.append('')
L.append('python evidence/parsers/probe_e0092_saveflush.py   # 断言 %d/%d，双跑同哈希' % (len(A), len(A)))
L.append('node D:/tools/rea-snapshots/rea-job.mjs evidence/jobs/job-e92a-saveflush.json  # （e92a…e92e 同）')
L.append('')
L.append('断言清单：')
for a in A:
    L.append('- [x] ' + a)

text = '\n'.join(L) + '\n'
if FAILS:
    lines = text.split('\n')
    idx = next(i for i, l in enumerate(lines) if l.startswith('## 6. 未决'))
    ins = [''] + ['显式未取得（不构成证据）：'] + ['- `%s` %s status=%s（E-0076 回调对第二址 LAB_6f2f35b0，非独立过程，反编拒绝；'
             '回调对语义以 FUN_6f2f3590=Ordinal_401 分配回调单侧在案）' % f for f in FAILS]
    lines[idx:idx] = ins
    text = '\n'.join(lines)
tmp = OUT + '.tmp'
open(tmp, 'w', encoding='utf-8', newline='\n').write(text)
os.replace(tmp, OUT)
print('asserts:', len(A), 'all passed')
print('summary sha256:', hashlib.sha256(text.encode('utf-8')).hexdigest())
