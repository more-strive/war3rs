"""P2-L2 验收（launch 分派；pytest + TestClient + MockTransport 假 gs）。

覆盖：满员→房主 start→gs 建局→房客令牌对槽（P2「两客户端约战成功」
的数据闭环）、start 幂等重放（gs 侧 session_id 台账语义对齐）、未满员
拒/非房主拒、gs 失败回滚可重试、令牌互不可见、gs 未配置 503、live 后
加入仍拒（满员闸天然挡）。

假 gs：httpx.MockTransport 拦 /sessions（回可编程 cmd_addr/失败档），
逐请求记账供断言（seed/session_id/players 形状——AllocRequest 契约）。
"""

from __future__ import annotations

import json

import httpx
import jwt as pyjwt
import pytest
from fastapi.testclient import TestClient

from .app import create_app
from .gs import GsClient
from .store import Store

ROOM_KEY = b"test-room-key-0123456789abcdef01"  # 32B：RFC 7518 HS256 档


class FakeGs:
    """假 gs：/sessions 幂等台账（同 session_id 回存档）+ 请求记录。"""

    def __init__(self, *, fail_first: int = 0) -> None:
        self.allocations: list[dict] = []  # 每次请求体（含重放）
        self.fail_first = fail_first  # 前N次 503（失败回滚测试）
        self._ledger: dict[str, str] = {}  # session_id → cmd_addr（幂等）

    def handler(self, request: httpx.Request) -> httpx.Response:
        assert request.url.path == "/sessions", f"意外路径 {request.url.path}"
        req = json.loads(request.content)
        self.allocations.append(req)
        if self.fail_first > 0:
            self.fail_first -= 1
            return httpx.Response(503, json={"message": "gs overloaded"})
        sid = req["session_id"]
        addr = self._ledger.setdefault(sid, f"127.0.0.1:{7000 + len(self._ledger)}")
        return httpx.Response(200, json={"session_id": sid, "cmd_addr": addr})


@pytest.fixture()
def fake_gs() -> FakeGs:
    return FakeGs()


@pytest.fixture()
def launched(fake_gs: FakeGs) -> TestClient:
    """已配置 gs 的 app。"""
    gs = GsClient(
        "http://gs.test",
        ROOM_KEY,
        transport=httpx.MockTransport(fake_gs.handler),
    )
    return TestClient(create_app(Store(), gs))


def _register(client: TestClient, name: str) -> dict:
    r = client.post("/auth/register", json={"username": name, "password": "password123"})
    assert r.status_code == 201, r.text
    return r.json()


def _login(client: TestClient, name: str) -> str:
    r = client.post("/auth/login", json={"username": name, "password": "password123"})
    assert r.status_code == 200, r.text
    return r.json()["access_token"]


def _auth(token: str) -> dict:
    return {"Authorization": f"Bearer {token}"}


def _full_room(client: TestClient, n: int = 2) -> tuple[int, dict[int, str]]:
    """建房（max=n）并加入满员：返回 (room_id, {uid: token})。"""
    owner = _register(client, "owner")
    token = _login(client, "owner")
    r = client.post(
        "/rooms",
        json={"name": "dota", "map": "DotA v6.83d", "max_players": n},
        headers=_auth(token),
    )
    assert r.status_code == 201, r.text
    rid = r.json()["id"]
    tokens = {owner["id"]: token}
    for i in range(n - 1):
        u = _register(client, f"p{i}")
        t = _login(client, f"p{i}")
        r = client.post(f"/rooms/{rid}/join", headers=_auth(t))
        assert r.status_code == 200, r.text
        tokens[u["id"]] = t
    return rid, tokens


# ---- 全链：P2「两客户端约战成功」数据闭环 ----


def test_full_chain_start_and_tokens_per_slot(launched: TestClient, fake_gs: FakeGs):
    rid, tokens = _full_room(launched)
    owner_tok = next(iter(tokens.values()))
    # 满员态确认
    r = launched.get(f"/rooms/{rid}", headers=_auth(owner_tok))
    assert r.json()["status"] == "full"

    r = launched.post(f"/rooms/{rid}/start", headers=_auth(owner_tok))
    assert r.status_code == 200, r.text
    assert r.json()["status"] == "live"

    # gs 侧收到的 AllocRequest 契约形状
    alloc = fake_gs.allocations[0]
    assert alloc["session_id"] == f"room-{rid}"
    assert alloc["map"] == "DotA v6.83d"
    assert isinstance(alloc["seed"], int) and alloc["seed"] >= 0
    assert {p["slot"] for p in alloc["players"]} == {0, 1}
    assert all(p["race"] == "" for p in alloc["players"]), "race 空串假设档"
    assert all(p["name"] for p in alloc["players"])

    # 每个房客在详情里拿到自己的 cmd_addr + token，且令牌对槽
    slots = {p["user_id"]: p["slot"] for p in alloc["players"]}
    for uid, tok in tokens.items():
        r = launched.get(f"/rooms/{rid}", headers=_auth(tok))
        assert r.status_code == 200, r.text
        m = r.json()["match"]
        assert m["cmd_addr"], "直连地址必在"
        claims = pyjwt.decode(m["token"], ROOM_KEY, algorithms=["HS256"])
        assert claims["match_id"] == f"room-{rid}"
        assert claims["user_id"] == uid
        assert claims["slot"] == slots[uid], "令牌槽位与分配对槽"
        assert claims["exp"] > 0

    # 令牌互不可见：owner 的详情恰一条 match（本人），响应文本不含他人
    # 令牌串（令牌即座位，泄露 = 顶替面）
    r = launched.get(f"/rooms/{rid}", headers=_auth(owner_tok))
    body_text = r.text
    for uid, tok in tokens.items():
        if uid == next(iter(tokens)):
            continue
        guest_view = launched.get(f"/rooms/{rid}", headers=_auth(tok))
        foreign_token = guest_view.json()["match"]["token"]
        assert foreign_token not in body_text, "他人令牌不得出现在我的详情里"


# ---- 幂等：已 live 重放 / gs 台账语义 ----


def test_start_is_idempotent_after_live(launched: TestClient, fake_gs: FakeGs):
    rid, tokens = _full_room(launched)
    owner_tok = next(iter(tokens.values()))
    r1 = launched.post(f"/rooms/{rid}/start", headers=_auth(owner_tok))
    assert r1.status_code == 200
    r2 = launched.post(f"/rooms/{rid}/start", headers=_auth(owner_tok))
    assert r2.status_code == 200, "已 live 重放回当前态"
    assert r2.json()["status"] == "live"
    # 只有一次真实分配（第二次 begin 即幂等短路，不触 gs）
    assert len(fake_gs.allocations) == 1


# ---- 闸门：未满员 / 非房主 / gs 未配置 ----


def test_start_rejects_when_not_full(launched: TestClient):
    owner = _register(launched, "solo")
    tok = _login(launched, "solo")
    r = launched.post(
        "/rooms",
        json={"name": "1v1", "max_players": 2},
        headers=_auth(tok),
    )
    rid = r.json()["id"]
    r = launched.post(f"/rooms/{rid}/start", headers=_auth(tok))
    assert r.status_code == 409
    assert "not full" in r.json()["detail"]


def test_start_rejects_non_owner(launched: TestClient):
    rid, tokens = _full_room(launched)
    guest_tok = list(tokens.values())[1]
    r = launched.post(f"/rooms/{rid}/start", headers=_auth(guest_tok))
    assert r.status_code == 403


def test_start_503_when_gs_unconfigured(monkeypatch: pytest.MonkeyPatch):
    # 开发 shell 若设了 LOBBY_GS_BASE 也不得干扰（环境装配只该在显式
    # 生产入口生效——测试钉 503 语义）
    monkeypatch.delenv("LOBBY_GS_BASE", raising=False)
    monkeypatch.delenv("LOBBY_ROOM_KEY", raising=False)
    client = TestClient(create_app(Store()))  # 无 gs（环境也已清）
    rid, tokens = _full_room(client)
    r = client.post(f"/rooms/{rid}/start", headers=_auth(next(iter(tokens.values()))))
    assert r.status_code == 503


# ---- 失败回滚：gs 拒 → 房间回 full 可重试 ----


def test_gs_failure_rolls_back_and_retry_succeeds():
    fake = FakeGs(fail_first=1)
    gs = GsClient("http://gs.test", ROOM_KEY, transport=httpx.MockTransport(fake.handler))
    client = TestClient(create_app(Store(), gs))
    rid, tokens = _full_room(client)
    owner_tok = next(iter(tokens.values()))

    r = client.post(f"/rooms/{rid}/start", headers=_auth(owner_tok))
    assert r.status_code == 502, r.text
    assert "gs" in r.json()["detail"]

    # 回滚后房间满员态可重试
    r = client.get(f"/rooms/{rid}", headers=_auth(owner_tok))
    assert r.json()["status"] == "full"
    r = client.post(f"/rooms/{rid}/start", headers=_auth(owner_tok))
    assert r.status_code == 200, r.text
    assert r.json()["status"] == "live"


# ---- live 后语义：加入仍拒（满员闸）、非成员不见 match ----


def test_live_room_still_rejects_join_and_hides_match(launched: TestClient):
    rid, tokens = _full_room(launched)
    owner_tok = next(iter(tokens.values()))
    assert launched.post(f"/rooms/{rid}/start", headers=_auth(owner_tok)).status_code == 200

    outsider = _register(launched, "late")
    late_tok = _login(launched, "late")
    r = launched.post(f"/rooms/{rid}/join", headers=_auth(late_tok))
    assert r.status_code == 409, "live（仍满员）加入拒"

    r = launched.get(f"/rooms/{rid}", headers=_auth(late_tok))
    assert "match" not in r.json(), "非成员不见连接信息"


# ---- 判死闸（判死窗）：心跳台账新鲜度守 start 分配 ----


def _client_with_gs_id(store: Store, fake_gs: FakeGs, gs_id: str) -> TestClient:
    gs = GsClient(
        "http://gs.test", ROOM_KEY, transport=httpx.MockTransport(fake_gs.handler)
    )
    return TestClient(create_app(Store() if store is None else store, gs, gs_id=gs_id))


def test_heartbeat_gate_skips_when_never_reported(fake_gs: FakeGs):
    """gs_id 已配但 gs 从未上报心跳 → 闸跳过（旧部署兼容：心跳未启照旧分配）。"""
    client = _client_with_gs_id(Store(), fake_gs, "gs-a")
    rid, tokens = _full_room(client)
    owner_tok = next(iter(tokens.values()))
    r = client.post(f"/rooms/{rid}/start", headers=_auth(owner_tok))
    assert r.status_code == 200, r.text
    assert r.json()["status"] == "live"


def test_heartbeat_gate_passes_when_fresh(fake_gs: FakeGs):
    """新鲜心跳（<30s）→ 放行分配。"""
    store = Store()
    client = _client_with_gs_id(store, fake_gs, "gs-b")
    store.heartbeat("gs-b", {"active_sessions": 0, "load": 0.0, "mem_mb": 0})
    rid, tokens = _full_room(client)
    owner_tok = next(iter(tokens.values()))
    r = client.post(f"/rooms/{rid}/start", headers=_auth(owner_tok))
    assert r.status_code == 200, r.text


def test_heartbeat_gate_503_when_stale(fake_gs: FakeGs):
    """心跳过期（>30s）→ 503 明拒（判死）；不触 gs（allocations 空台账证）。"""
    store = Store()
    client = _client_with_gs_id(store, fake_gs, "gs-c")
    store.heartbeat("gs-c", {"active_sessions": 0, "load": 0.0, "mem_mb": 0})
    # 白盒回拨时间戳（台账 at 由 store 写 time.time()；判死语义 = 只看 age）
    store._heartbeats["gs-c"]["at"] -= 31.0
    rid, tokens = _full_room(client)
    owner_tok = next(iter(tokens.values()))
    r = client.post(f"/rooms/{rid}/start", headers=_auth(owner_tok))
    assert r.status_code == 503, r.text
    assert "心跳超时" in r.json()["detail"]
    assert fake_gs.allocations == [], "判死拒不触 gs allocate"


def test_heartbeat_gate_unconfigured_id_never_blocks(fake_gs: FakeGs):
    """gs_id 未配置（心跳面未启）→ 旧部署零行为变化（过期台账也不看）。"""
    store = Store()
    gs = GsClient(
        "http://gs.test", ROOM_KEY, transport=httpx.MockTransport(fake_gs.handler)
    )
    client = TestClient(create_app(store, gs))  # 不传 gs_id
    store.heartbeat("some-gs", {"active_sessions": 0, "load": 0.0, "mem_mb": 0})
    store._heartbeats["some-gs"]["at"] -= 999.0
    rid, tokens = _full_room(client)
    owner_tok = next(iter(tokens.values()))
    assert client.post(f"/rooms/{rid}/start", headers=_auth(owner_tok)).status_code == 200
