"""L3 真进程对拍（272 记档「真进程对拍归 L3」兑现）。

两个真进程 + 真网络（127.0.0.1），零 mock：

- **lobby**：``python -m uvicorn lobby.app:app``（环境装配 GS/密钥/
  join_timeout——单 worker 内存 Store 口径）
- **gs**：``w3cli intapi``（builtin 3v3，零语料依赖；--tick-ms 1 快进）

P2 验收「两客户端约战成功」的全链收口：

1. **档 A（约战 + 认座）**：注册/登录 → 建房/加入/满员 → start →
   房客拿 {cmd_addr, token} → gs ``POST /join`` **200 对槽**——
   Python PyJWT 签发 ↔ Rust jsonwebtoken 验签的跨实现合缝实证
   （篡改 401 / 槽不符 409 负档）；``w3cli client`` 真客户端 TCP
   直连 cmd_addr 冒烟（首帧入册链 161 刀 Rust e2e 已锁，此处只证
   「cmd_addr 可直连」）。
2. **档 B（缺席回环）**：join_timeout=1s 无人连 TCP → gs join_timeout
   到期 → Reporter HMAC 签名 POST absent → lobby 验签记账 → 房客
   视角 ``match.absent`` 回显——gs→lobby 反向链的全真进程闭环。

前置：``cargo build -p w3cli --features intapi``（exe 缺席 = skip，
理由明示——门禁跑法见提交记档）。
"""

from __future__ import annotations

import os
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import httpx
import jwt as pyjwt
import pytest

REPO = Path(__file__).resolve().parent.parent
ROOM_KEY = b"e2e-room-key-0123456789abcdef0123"  # 24B HS256 档
INTERNAL_KEY = b"e2e-internal-key-0123456789abcd"

pytestmark = pytest.mark.slow


def _free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def _w3cli_bin() -> Path | None:
    """exe 在**且带 intapi 子命令**才算就绪（判死窗加固）。

    共享 target 目录的现实：别的窗口无旗 `cargo build -p w3cli` 会把
    intapi 特性档 exe 清空（subcommand 消失）——文件存在但起不来，
    表现为 /health 15s 超时的慢诊断；这里直接 `intapi --help` 探测，
    被清空时 skip 并给出重编命令。
    """
    env = os.environ.get("W3CLI_INTAPI_BIN")
    p = Path(env) if env else REPO / "target" / "debug" / "w3cli.exe"
    if not p.exists():
        return None
    try:
        probe = subprocess.run(
            [str(p), "intapi", "--help"],
            capture_output=True,
            timeout=10,
        )
    except OSError:
        return None
    return p if probe.returncode == 0 else None


def _wait_http(url: str, *, timeout: float = 15.0, expect=None) -> httpx.Response:
    """轮询到端点 2xx（expect 可再断言 json 断言子集）。"""
    deadline = time.time() + timeout
    last: Exception | None = None
    with httpx.Client(timeout=2.0) as c:
        while time.time() < deadline:
            try:
                r = c.get(url)
                if r.status_code == 200 and (expect is None or expect(r.json())):
                    return r
            except Exception as e:  # 进程未起/端口未开——继续轮 2>&1 教训
                last = e
            time.sleep(0.25)
    raise AssertionError(f"{url} 未就绪（{timeout}s）：{last}")


class Stack:
    """lobby + gs 双进程栈（function 级：每测试独立密钥端口时序）。"""

    def __init__(self, *, join_timeout: int) -> None:
        binp = _w3cli_bin()
        if binp is None:
            pytest.skip("w3cli intapi exe 未构建或被无旗构建清空：cargo build -p w3cli --features intapi")
        self.lobby_port = _free_port()
        self.gs_port = _free_port()
        env = {
            **os.environ,
            "LOBBY_SECRET": "e2e-secret",
            "LOBBY_GS_BASE": f"http://127.0.0.1:{self.gs_port}",
            "LOBBY_ROOM_KEY": ROOM_KEY.decode(),
            "LOBBY_INTERNAL_KEY": INTERNAL_KEY.decode(),
            "LOBBY_JOIN_TIMEOUT": str(join_timeout),
            "PYTHONUNBUFFERED": "1",
        }
        self._env = env
        # stdout 落临时文件（PIPE 缓冲满会拖死子进程；文件还可事后诊断）
        self._logs: dict[str, tempfile._TemporaryFileWrapper] = {}
        self.lobby = subprocess.Popen(
            [
                sys.executable,
                "-m",
                "uvicorn",
                "lobby.app:app",
                "--host",
                "127.0.0.1",
                "--port",
                str(self.lobby_port),
                "--log-level",
                "warning",
            ],
            cwd=REPO,
            env=env,
            stdout=self._logfile("lobby"),
            stderr=subprocess.STDOUT,
        )
        self.gs = subprocess.Popen(
            [
                str(binp),
                "intapi",
                "--addr",
                f"127.0.0.1:{self.gs_port}",
                "--lobby",
                f"http://127.0.0.1:{self.lobby_port}",
                "--room-key",
                ROOM_KEY.hex(),
                "--internal-key",
                INTERNAL_KEY.hex(),
                "--tick-ms",
                "1",
                "--burst",
                "20",
            ],
            cwd=REPO,
            env=env,
            stdout=self._logfile("gs"),
            stderr=subprocess.STDOUT,
        )
        self.lobby_base = f"http://127.0.0.1:{self.lobby_port}"
        self.gs_base = f"http://127.0.0.1:{self.gs_port}"

    def _logfile(self, which: str):
        f = tempfile.TemporaryFile(mode="w+", encoding="utf-8", errors="replace")
        self._logs[which] = f
        return f

    def wait_ready(self) -> None:
        _wait_http(f"{self.lobby_base}/healthz", expect=lambda j: j["launch"] and j["report"])
        _wait_http(f"{self.gs_base}/health")

    def proc_output(self, which: str) -> str:
        """进程输出尾部（诊断用——assert 失败消息里带上）。"""
        f = self._logs.get(which)
        if f is None:
            return "<no log>"
        f.seek(0)
        return f.read()[-2000:]

    def assert_alive(self, which: str) -> None:
        proc = self.lobby if which == "lobby" else self.gs
        assert proc.poll() is None, f"{which} 进程已退出：\n{self.proc_output(which)}"

    def teardown(self) -> None:
        for proc in (self.gs, self.lobby):
            if proc.poll() is None:
                proc.kill()
        for proc in (self.gs, self.lobby):
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                pass
        for f in self._logs.values():
            try:
                f.close()
            except Exception:
                pass


@pytest.fixture()
def stack_full() -> Stack:
    """档 A：join_timeout 60s（不触发缺席——TCP 冒烟窗口内安全）。"""
    s = Stack(join_timeout=60)
    try:
        s.wait_ready()
        s.assert_alive("lobby")
        s.assert_alive("gs")
        yield s
        s.assert_alive("lobby")
        s.assert_alive("gs")
    finally:
        s.teardown()


@pytest.fixture()
def stack_absent() -> Stack:
    """档 B：join_timeout 1s——无人连 TCP 触发缺席上报。"""
    s = Stack(join_timeout=1)
    try:
        s.wait_ready()
        yield s
    finally:
        s.teardown()


def _register(base: str, name: str) -> tuple[int, str]:
    with httpx.Client(timeout=5.0) as c:
        r = c.post(f"{base}/auth/register", json={"username": name, "password": "password123"})
        assert r.status_code == 201, r.text
        r = c.post(f"{base}/auth/login", json={"username": name, "password": "password123"})
        assert r.status_code == 200, r.text
        token = r.json()["access_token"]
        me = c.get(f"{base}/auth/me", headers={"Authorization": f"Bearer {token}"})
        return int(me.json()["id"]), token


def test_two_clients_matchmake_join_and_tcp(stack_full: Stack):
    """档 A：约战 → 令牌 → gs /join 认座（跨语言 JWT 合缝）→ TCP 冒烟。"""
    host_id, host_tok = _register(stack_full.lobby_base, "host-e2e")
    guest_id, guest_tok = _register(stack_full.lobby_base, "guest-e2e")
    with httpx.Client(timeout=10.0) as c:
        # 建房（两座）→ 乙加入 → 满
        r = c.post(
            f"{stack_full.lobby_base}/rooms",
            json={"name": "e2e", "max_players": 2},
            headers={"Authorization": f"Bearer {host_tok}"},
        )
        assert r.status_code == 201, r.text
        rid = r.json()["id"]
        assert (
            c.post(
                f"{stack_full.lobby_base}/rooms/{rid}/join",
                headers={"Authorization": f"Bearer {guest_tok}"},
            ).status_code
            == 200
        )
        # 房主 start → live（gs 真建局：builtin 3v3 动态 cmd 端口）
        r = c.post(
            f"{stack_full.lobby_base}/rooms/{rid}/start",
            headers={"Authorization": f"Bearer {host_tok}"},
        )
        assert r.status_code == 200, r.text
        assert r.json()["status"] == "live"

        # 房客视角：各拿自己的 {cmd_addr, token}（令牌互不可见）
        host_room = c.get(
            f"{stack_full.lobby_base}/rooms/{rid}", headers={"Authorization": f"Bearer {host_tok}"}
        ).json()
        guest_room = c.get(
            f"{stack_full.lobby_base}/rooms/{rid}", headers={"Authorization": f"Bearer {guest_tok}"}
        ).json()
        assert host_room["match"]["token"] != guest_room["match"]["token"]
        cmd_addr = host_room["match"]["cmd_addr"]
        host_jwt = host_room["match"]["token"]
        guest_jwt = guest_room["match"]["token"]

        # gs POST /join：Python mint 的 JWT，Rust 本地验签——200 对槽
        r = c.post(f"{stack_full.gs_base}/join", json={"token": host_jwt})
        assert r.status_code == 200, r.text
        j = r.json()
        assert j["session_id"] == f"room-{rid}"
        assert j["user_id"] == host_id and j["slot"] == 0
        assert j["cmd_addr"] == cmd_addr
        r = c.post(f"{stack_full.gs_base}/join", json={"token": guest_jwt})
        assert r.status_code == 200 and r.json()["slot"] == 1
        assert r.json()["user_id"] == guest_id

        # 负档：篡改签名 401
        bad = host_jwt[:-4] + ("AAAA" if not host_jwt.endswith("AAAA") else "BBBB")
        assert c.post(f"{stack_full.gs_base}/join", json={"token": bad}).status_code == 401
        # 负档：槽不符（自签 claims 对不上名单）→ 409
        forged = pyjwt.encode(
            {
                "match_id": f"room-{rid}",
                "user_id": host_id,
                "slot": 1,  # host 的座位是 0——guest 的 1 不属于他
                "exp": int(time.time()) + 60,
            },
            ROOM_KEY,
            algorithm="HS256",
        )
        assert c.post(f"{stack_full.gs_base}/join", json={"token": forged}).status_code == 409

    # TCP 冒烟：真 Rust 客户端直连 cmd_addr（首帧入册链 161 刀已锁，
    # 此处证「回执地址可直连」）。tick 20× 快进下 builtin 3v3 一局在
    # 冒烟窗内即可打完——exit 0 = 正常收场（对局终局/限时到点），
    # 非零退出才是直连失败。终局若发生，战报回环白赚断言（见下）。
    binp = _w3cli_bin()
    client_proc = subprocess.Popen(
        [str(binp), "client", "--addr", cmd_addr, "--name", "host-e2e"],
        cwd=REPO,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    finished_tick: int | None = None
    try:
        for _ in range(24):  # 12s 冒烟窗
            time.sleep(0.5)
            rc = client_proc.poll()
            if rc is not None:
                assert rc == 0, f"真客户端非零退出（rc={rc}）——TCP 直连失败"
                break
    finally:
        if client_proc.poll() is None:
            client_proc.kill()
        client_proc.wait(timeout=5)

    # 整局战报回环（软断言）：client 正常收场 ⇒ 多半是终局——gs Reporter
    # 异步 POST result → lobby 记账 → 房客视角回显。10s 内出现即锁
    # （final_tick > 0、两行胜负齐）；没等到不判败（result 契约有单测锁，
    # 此处只是收白赚的证据）。
    with httpx.Client(timeout=5.0) as c:
        deadline = time.time() + 10.0
        while time.time() < deadline:
            room = c.get(
                f"{stack_full.lobby_base}/rooms/{rid}",
                headers={"Authorization": f"Bearer {host_tok}"},
            ).json()
            result = room.get("match", {}).get("result")
            if result is not None:
                finished_tick = result["final_tick"]
                break
            time.sleep(0.5)
    if finished_tick is not None:
        assert finished_tick > 0
        assert len(result["players"]) == 2  # type: ignore[index]


def test_absent_roundtrip_when_nobody_connects(stack_absent: Stack):
    """档 B：join_timeout 到期 → gs Reporter 签名上报 → lobby 记账回显。"""
    host_id, host_tok = _register(stack_absent.lobby_base, "lone-e2e")
    with httpx.Client(timeout=10.0) as c:
        r = c.post(
            f"{stack_absent.lobby_base}/rooms",
            json={"name": "solo", "max_players": 1},
            headers={"Authorization": f"Bearer {host_tok}"},
        )
        rid = r.json()["id"]
        assert (
            c.post(
                f"{stack_absent.lobby_base}/rooms/{rid}/start",
                headers={"Authorization": f"Bearer {host_tok}"},
            ).status_code
            == 200
        )
        # 无人连 TCP：1s 后 gs 报缺席 → lobby 记账 → 房客视角回显
        # [host_id]（单人房缺席槽 0）。全链真进程真网络，轮询上限 20s
        #（Reporter 重试退避 + uvicorn 单 worker 调度余量）。
        deadline = time.time() + 20.0
        absent = None
        while time.time() < deadline:
            room = c.get(
                f"{stack_absent.lobby_base}/rooms/{rid}",
                headers={"Authorization": f"Bearer {host_tok}"},
            ).json()
            absent = room.get("match", {}).get("absent")
            if absent is not None:
                break
            time.sleep(0.5)
        assert absent == [0], (
            f"缺席回环未闭环（absent={absent}）；gs 输出：\n"
            f"{stack_absent.proc_output('gs')}"
        )
