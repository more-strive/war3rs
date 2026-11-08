"""P2-L1 验收（pytest + TestClient，零网络零 docker）。

覆盖：注册/登录/token 往返、密码错统一 401、重名 409、房间全生命周期
（建→列→详情→双加入→满员拒三→离场回 open→房主解散→404）。
"""

from __future__ import annotations

import pytest
from fastapi.testclient import TestClient

from .app import create_app
from .store import Store


@pytest.fixture()
def client() -> TestClient:
    return TestClient(create_app(Store()))


def _register(client: TestClient, name: str, password: str = "password123") -> dict:
    r = client.post("/auth/register", json={"username": name, "password": password})
    assert r.status_code == 201, r.text
    return r.json()


def _login(client: TestClient, name: str, password: str = "password123") -> str:
    r = client.post("/auth/login", json={"username": name, "password": password})
    assert r.status_code == 200, r.text
    return r.json()["access_token"]


def _auth(token: str) -> dict:
    return {"Authorization": f"Bearer {token}"}


# ---- auth 域 ----


def test_register_login_and_me_roundtrip(client: TestClient):
    _register(client, "alice")
    token = _login(client, "alice")
    r = client.get("/auth/me", headers=_auth(token))
    assert r.status_code == 200
    body = r.json()
    assert body["username"] == "alice"
    assert isinstance(body["id"], int)


def test_duplicate_username_is_409(client: TestClient):
    _register(client, "bob")
    r = client.post(
        "/auth/register", json={"username": "bob", "password": "password123"}
    )
    assert r.status_code == 409


def test_wrong_password_and_unknown_user_are_same_401(client: TestClient):
    _register(client, "carol")
    wrong = client.post(
        "/auth/login", json={"username": "carol", "password": "not-the-password"}
    )
    missing = client.post(
        "/auth/login", json={"username": "ghost", "password": "whatever-123"}
    )
    assert wrong.status_code == missing.status_code == 401
    # 401 文案一致（防用户名枚举：不区分无此用户/密码错）
    assert wrong.json()["detail"] == missing.json()["detail"]


def test_me_requires_valid_token(client: TestClient):
    assert client.get("/auth/me").status_code == 401
    assert client.get(
        "/auth/me", headers=_auth("garbage.token.here")
    ).status_code == 401


def test_short_password_rejected(client: TestClient):
    r = client.post(
        "/auth/register", json={"username": "dave", "password": "short"}
    )
    assert r.status_code == 422  # pydantic min_length=8


# ---- rooms 域 ----


def test_room_lifecycle_build_join_full_leave_dissolve(client: TestClient):
    for name in ("host", "p2", "p3"):
        _register(client, name)
    host_t = _login(client, "host")
    p2_t = _login(client, "p2")
    p3_t = _login(client, "p3")

    # 建：房主自动在册
    r = client.post(
        "/rooms",
        json={"name": "5v5 开黑", "max_players": 3},
        headers=_auth(host_t),
    )
    assert r.status_code == 201, r.text
    room = r.json()
    assert room["status"] == "open"
    assert [p["username"] for p in room["players"]] == ["host"]
    rid = room["id"]

    # 列表与详情
    listing = client.get("/rooms").json()
    assert any(x["id"] == rid and x["players"] == 1 for x in listing)
    detail = client.get(f"/rooms/{rid}").json()
    assert detail["owner"] == "host"

    # p2 加入 → open；p3 加入 → full
    r = client.post(f"/rooms/{rid}/join", headers=_auth(p2_t))
    assert r.status_code == 200 and r.json()["status"] == "open"
    r = client.post(f"/rooms/{rid}/join", headers=_auth(p3_t))
    assert r.status_code == 200 and r.json()["status"] == "full"

    # 满员拒第四人（先注册）
    _register(client, "p4")
    p4_t = _login(client, "p4")
    r = client.post(f"/rooms/{rid}/join", headers=_auth(p4_t))
    assert r.status_code == 409 and r.json()["detail"] == "room full"

    # 幂等：p3 重复加入返回当前态
    r = client.post(f"/rooms/{rid}/join", headers=_auth(p3_t))
    assert r.status_code == 200 and len(r.json()["players"]) == 3

    # p3 离场 → 回 open
    r = client.post(f"/rooms/{rid}/leave", headers=_auth(p3_t))
    assert r.status_code == 200 and r.json()["status"] == "open"

    # p4 现在能进
    r = client.post(f"/rooms/{rid}/join", headers=_auth(p4_t))
    assert r.status_code == 200

    # 房主离场 = 解散：详情 404、他人加入 404
    r = client.post(f"/rooms/{rid}/leave", headers=_auth(host_t))
    assert r.status_code == 200 and r.json()["room"] == "dissolved"
    assert client.get(f"/rooms/{rid}").status_code == 404
    assert client.post(
        f"/rooms/{rid}/join", headers=_auth(p2_t)
    ).status_code == 404


def test_room_requires_auth_and_membership_rules(client: TestClient):
    _register(client, "solo")
    token = _login(client, "solo")
    assert client.post("/rooms", json={"name": "x"}).status_code == 401

    rid = client.post(
        "/rooms", json={"name": "probe"}, headers=_auth(token)
    ).json()["id"]

    # 不在房离场 → 409
    _register(client, "outsider")
    out_t = _login(client, "outsider")
    assert client.post(
        f"/rooms/{rid}/leave", headers=_auth(out_t)
    ).status_code == 409


def test_rpg_mode_and_map_field_pass_through(client: TestClient):
    _register(client, "rpgfan")
    token = _login(client, "rpgfan")
    r = client.post(
        "/rooms",
        json={"name": "RPG 房", "mode": "rpg", "map": "金字塔大逃亡 v2.4"},
        headers=_auth(token),
    )
    assert r.status_code == 201
    body = r.json()
    assert body["mode"] == "rpg" and body["map"] == "金字塔大逃亡 v2.4"

    # 非法 mode 拒
    r = client.post(
        "/rooms",
        json={"name": "x", "mode": "arcade"},
        headers=_auth(token),
    )
    assert r.status_code == 422


def test_healthz(client: TestClient):
    # L2 起 healthz 带 launch 面、L3 起带 report 面（无 gs/key = False）；
    # 判死窗起带 gs 心跳活性面（无 LOBBY_GS_ID = None/None）
    assert client.get("/healthz").json() == {
        "ok": True,
        "launch": False,
        "report": False,
        "gs_id": None,
        "gs_heartbeat_age": None,
    }
