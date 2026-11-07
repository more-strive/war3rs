"""L3 收件面单测（HMAC 验签/幂等/字段对齐——Rust Reporter 契约锁）。

真进程对拍（uvicorn × w3cli intapi）在 test_e2e_live.py；本件用
TestClient 锁**契约形状**：签名字节序（raw body）、serde 字段名
（snake_case 原样）、幂等 200-already（Rust 侧 2xx 全算成功）、
房间关联 best-effort。
"""

from __future__ import annotations

import hashlib
import hmac as hmac_mod
import json

import pytest
from fastapi.testclient import TestClient

from .app import create_app
from .gs import GsClient
from .store import MatchInfo, Store

INTERNAL_KEY = b"test-internal-key-0123456789abcd"
ROOM_KEY = b"test-room-key-0123456789abcdef01"

# Rust MatchReport serde 的实际外发形状快照（host.rs on_over 构造）：
# stats 空表被 skip_serializing_if 省略（无 stats 键）、leave_tick None
# 序列化为 null——lobby 收件必须两者都吃得下
RUST_REPORT = {
    "final_tick": 13622,
    "tick_hash": "0x0000abcd1234ef56",
    "players": [
        {"slot": 0, "outcome": "win", "leave_tick": None},
        {"slot": 1, "outcome": "lose", "leave_tick": None},
    ],
    "replay_path": "",
    "duration_ms": 0,
}


def _signed(client: TestClient, path: str, body: dict, key: bytes = INTERNAL_KEY):
    raw = json.dumps(body).encode()
    sig = hmac_mod.new(key, raw, hashlib.sha256).hexdigest()
    return client.post(path, content=raw, headers={"x-signature": sig})


@pytest.fixture()
def cs() -> tuple[TestClient, Store]:
    """(client, store) 成对——断言要直接翻台账。"""
    store = Store()
    return TestClient(create_app(store=store, internal_key=INTERNAL_KEY)), store


def test_result_recorded_then_already_idempotent(cs):
    client, store = cs
    r1 = _signed(client, "/internal/matches/room-1/result", RUST_REPORT)
    assert r1.status_code == 200 and r1.json() == {"status": "recorded"}
    # gs 重试风暴下的重放（同 session_id = 已见即 already——台账只记
    # 一份，与 Rust 侧「2xx 全算成功」合缝）
    r2 = _signed(client, "/internal/matches/room-1/result", RUST_REPORT)
    assert r2.status_code == 200 and r2.json() == {"status": "already"}


def test_result_fields_kept_verbatim(cs):
    client, store = cs
    assert _signed(client, "/internal/matches/room-9/result", RUST_REPORT).status_code == 200
    got = store.match_result("room-9")
    assert got is not None
    assert got["final_tick"] == 13622
    assert got["tick_hash"] == "0x0000abcd1234ef56"
    assert [(p["slot"], p["outcome"]) for p in got["players"]] == [(0, "win"), (1, "lose")]
    assert got["players"][0]["leave_tick"] is None
    assert got["stats"] == []


def test_result_with_stats_section(cs):
    """stats 非空档（P3 世界终态抽取后 gs 会带上）——形状先钉住。"""
    client, store = cs
    body = {
        **RUST_REPORT,
        "stats": [
            {
                "slot": 0,
                "hero": "Hamg",
                "kills": 3,
                "deaths": 1,
                "assists": 2,
                "cs": 40,
                "gpm": 380,
                "hero_damage": 5200,
            }
        ],
    }
    assert _signed(client, "/internal/matches/room-2/result", body).status_code == 200
    assert store.match_result("room-2")["stats"][0]["gpm"] == 380


def test_bad_signature_rejected(cs):
    client, store = cs
    raw = json.dumps(RUST_REPORT).encode()
    # 无签名头
    assert client.post("/internal/matches/room-1/result", content=raw).status_code == 401
    # 错签（密钥不同）
    assert (
        _signed(client, "/internal/matches/room-1/result", RUST_REPORT, key=b"wrong").status_code == 401
    )
    # 对签但 body 被改（签名对不上 raw body——验签必须在解析前）
    sig = hmac_mod.new(INTERNAL_KEY, raw, hashlib.sha256).hexdigest()
    tampered = raw.replace(b"13622", b"99999")
    assert (
        client.post(
            "/internal/matches/room-1/result", content=tampered, headers={"x-signature": sig}
        ).status_code
        == 401
    )
    assert store.match_result("room-1") is None


def test_unconfigured_key_is_503():
    client = TestClient(create_app(store=Store(), internal_key=None))
    assert _signed(client, "/internal/matches/room-1/result", RUST_REPORT).status_code == 503
    assert client.get("/healthz").json()["report"] is False


def _live_two_seat_room(store: Store) -> int:
    """摆一场两座 live 局（launch 全链在 test_launch 已锁；这里只摆账）。"""
    owner = store.create_user("host", "x")
    guest = store.create_user("guest", "x")
    rec = store.create_room("r", "custom", "DotA v6.83d", 2, owner.id)
    store.join_room(rec.id, guest.id)
    store.commit_launch(
        rec.id,
        MatchInfo(
            session_id=f"room-{rec.id}",
            cmd_addr="127.0.0.1:7000",
            seed=1,
            tokens={owner.id: "t0", guest.id: "t1"},
            slots={owner.id: 0, guest.id: 1},
        ),
        [owner.id, guest.id],
    )
    return rec.id


def test_absent_recorded_and_room_linked(cs):
    """缺席入账 + room-{rid} 命名约定的房间回写（e2e 档 B 的单测版）。"""
    client, store = cs
    rid = _live_two_seat_room(store)
    r = _signed(client, f"/internal/matches/room-{rid}/absent", {"slots": [1]})
    assert r.status_code == 200 and r.json() == {"status": "recorded"}
    assert store.match_absent(f"room-{rid}") == [1]
    # 房客视角对局态带上缺席（真进程 e2e 的跨进程断言面）
    assert store.player_match_state(rid, store.user_by_name("host").id).absent == [1]
    # 重复上报幂等合流（无重复槽）
    _signed(client, f"/internal/matches/room-{rid}/absent", {"slots": [1, 0]})
    assert store.match_absent(f"room-{rid}") == [1, 0]


def test_result_room_linked_best_effort(cs):
    """战报回写房间终态；孤儿局（lobby 重启后 gs 补报）照收不炸。"""
    client, store = cs
    rid = _live_two_seat_room(store)
    assert _signed(client, f"/internal/matches/room-{rid}/result", RUST_REPORT).status_code == 200
    uid = store.user_by_name("host").id
    assert store.player_match_state(rid, uid).result["final_tick"] == 13622
    # 孤儿局（无房间对应）：照收进台账
    assert _signed(client, "/internal/matches/room-999/result", RUST_REPORT).status_code == 200
    assert store.match_result("room-999") is not None


def test_heartbeat_recorded(cs):
    client, store = cs
    hb = {"gs_id": "gs-1", "active_sessions": 2, "load": 0.25, "mem_mb": 180}
    r = _signed(client, "/internal/heartbeat", hb)
    assert r.status_code == 200 and r.json() == {"status": "ok"}
    got = store.last_heartbeat("gs-1")
    assert got is not None
    assert got["active_sessions"] == 2 and got["mem_mb"] == 180


def test_gs_client_default_join_timeout_unchanged():
    """GsClient 无参构造仍发 120（生产缺省不动；压短是显式参数）。"""
    gs = GsClient("http://gs.test", ROOM_KEY)
    assert (gs._join_timeout or 120) == 120
    gs_short = GsClient("http://gs.test", ROOM_KEY, join_timeout_sec=1)
    assert gs_short._join_timeout == 1
