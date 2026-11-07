"""lobby 应用工厂（P2-L1 + L2 launch）。

用法（开发）::

    LOBBY_SECRET=change-me LOBBY_GS_BASE=http://127.0.0.1:9000 \\
        LOBBY_ROOM_KEY=dev-room-key uvicorn lobby.app:app --reload

存储是内存 Store（store.py 模块注记的起步档）——uvicorn 多 worker 会
各持一份，**开发/测试单 worker 口径**；MySQL/Redis 接线（platform-
architecture §3/§4）归后续刀。LOBBY_ROOM_KEY 与 gs 侧 intapi 的
room_key 同值（配置分发，内网面）——未配置时 start 端点 503 明拒。

路由清单：
- ``POST /auth/register``、``POST /auth/login``、``GET /auth/me``
- ``POST /rooms``、``GET /rooms``、``GET /rooms/{id}``、
  ``POST /rooms/{id}/join``、``POST /rooms/{id}/leave``
- ``POST /rooms/{id}/start``（L2：满员开局分派 → gs /sessions +
  每成员进房令牌；房间详情带回房客自己的 cmd_addr/token）
- ``GET /healthz``（部署探针）
"""

from __future__ import annotations

import os

from fastapi import Depends, FastAPI

from . import auth, rooms
from .gs import GsClient
from .store import Store


def _gs_from_env() -> GsClient | None:
    """环境装配（LOBBY_GS_BASE + LOBBY_ROOM_KEY 双全才启用 launch）。"""
    base = os.environ.get("LOBBY_GS_BASE")
    key = os.environ.get("LOBBY_ROOM_KEY", "").encode()
    if not base or not key:
        return None
    return GsClient(base, key)


def create_app(store: Store | None = None, gs: GsClient | None = None) -> FastAPI:
    """应用工厂：测试注入 store/gs，缺席从环境装配（也缺 = start 503）。"""
    app = FastAPI(title="war3rs lobby", version="0.2.0")
    if store is None:
        store = Store()
    if gs is None:
        gs = _gs_from_env()
    me_dep = auth.make_current_user(store)

    @app.get("/healthz")
    def healthz() -> dict:
        return {"ok": True, "launch": gs is not None}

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

    app.include_router(rooms.make_router(store, gs))
    return app


# uvicorn lobby.app:app 的入口形态
app = create_app()
