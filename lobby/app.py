"""lobby 应用工厂（P2-L1 + L2 launch + L3 收件面）。

用法（开发）::

    LOBBY_SECRET=change-me LOBBY_GS_BASE=http://127.0.0.1:9000 \\
        LOBBY_ROOM_KEY=dev-room-key LOBBY_INTERNAL_KEY=dev-internal-key \\
        uvicorn lobby.app:app --reload

存储是内存 Store（store.py 模块注记的起步档）——uvicorn 多 worker 会
各持一份，**开发/测试单 worker 口径**；MySQL/Redis 接线（platform-
architecture §3/§4）归后续刀。LOBBY_ROOM_KEY 与 gs 侧 intapi 的
room_key 同值、LOBBY_INTERNAL_KEY 与 gs 的 internal_key 同值（配置
分发，内网面）——前两者缺一 start 端点 503 明拒，后者缺席 /internal
收件面 503。

路由清单：
- ``POST /auth/register``、``POST /auth/login``、``GET /auth/me``
- ``POST /rooms``、``GET /rooms``、``GET /rooms/{id}``、
  ``POST /rooms/{id}/join``、``POST /rooms/{id}/leave``
- ``POST /rooms/{id}/start``（L2：满员开局分派 → gs /sessions +
  每成员进房令牌；房间详情带回房客自己的 cmd_addr/token）
- ``POST /internal/matches/{id}/result|absent``、``POST /internal/
  heartbeat``（L3：gs 战报/缺席/心跳收件——HMAC 验签）
- ``GET /healthz``（部署探针）
"""

from __future__ import annotations

import os
import time

from fastapi import Depends, FastAPI

from . import auth, results, rooms
from .gs import GsClient
from .store import Store


def _gs_from_env() -> GsClient | None:
    """环境装配（LOBBY_GS_BASE + LOBBY_ROOM_KEY 双全才启用 launch）。"""
    base = os.environ.get("LOBBY_GS_BASE")
    key = os.environ.get("LOBBY_ROOM_KEY", "").encode()
    if not base or not key:
        return None
    # 进房齐人窗（秒）——测试压短用；生产缺省 120（gs.py）
    timeout = int(os.environ.get("LOBBY_JOIN_TIMEOUT", "0")) or None
    return GsClient(base, key, join_timeout_sec=timeout)


def _internal_key_from_env() -> bytes | None:
    key = os.environ.get("LOBBY_INTERNAL_KEY", "").encode()
    return key or None


def create_app(
    store: Store | None = None,
    gs: GsClient | None = None,
    internal_key: bytes | None = None,
    gs_id: str | None = None,
) -> FastAPI:
    """应用工厂：测试注入 store/gs/internal_key，缺席从环境装配。

    gs_id（判死窗）：本 lobby 唯一 gs 的心跳身份（环境 LOBBY_GS_ID）——
    配置了才启 start 的判死闸（心跳台账新鲜度 ≤30s），缺席不启（旧部署
    兼容）。
    """
    app = FastAPI(title="war3rs lobby", version="0.3.0")
    if store is None:
        store = Store()
    if gs is None:
        gs = _gs_from_env()
    if gs_id is None:
        gs_id = os.environ.get("LOBBY_GS_ID") or None
    if internal_key is None:
        internal_key = _internal_key_from_env()
    me_dep = auth.make_current_user(store)

    @app.get("/healthz")
    def healthz() -> dict:
        hb = store.heartbeat_of(gs_id) if gs_id else None
        return {
            "ok": True,
            "launch": gs is not None,
            "report": internal_key is not None,
            # 判死窗：gs 心跳身份 + 最近一拍年龄（秒；None = 未配置或从未上报）
            "gs_id": gs_id,
            "gs_heartbeat_age": None if hb is None else round(time.time() - hb["at"], 1),
        }

    @app.post("/auth/register", status_code=201)
    def register(body: auth.RegisterIn) -> dict:
        user = auth.register_user(store, body)
        return {"id": user.id, "username": user.username}

    @app.post("/auth/login")
    def login(body: auth.LoginIn) -> dict:
        token = auth.login(store, body)
        return {"access_token": token, "token_type": "bearer"}

    @app.get("/auth/me")
    def me(user=Depends(me_dep)) -> dict:
        return {"id": user.id, "username": user.username}

    app.include_router(rooms.make_router(store, gs, gs_id=gs_id))
    app.include_router(results.make_internal_router(store, internal_key))
    return app


# uvicorn lobby.app:app 的入口形态
app = create_app()
