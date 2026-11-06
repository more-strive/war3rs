"""lobby 应用工厂（P2-L1）。

用法（开发）::

    LOBBY_SECRET=change-me uvicorn lobby.app:app --reload

存储是内存 Store（store.py 模块注记的起步档）——uvicorn 多 worker 会
各持一份，**开发/测试单 worker 口径**；MySQL/Redis 接线（platform-
architecture §3/§4）归后续刀。

路由清单：
- ``POST /auth/register``、``POST /auth/login``、``GET /auth/me``
- ``POST /rooms``、``GET /rooms``、``GET /rooms/{id}``、
  ``POST /rooms/{id}/join``、``POST /rooms/{id}/leave``
- ``GET /healthz``（部署探针）
"""

from __future__ import annotations

from fastapi import Depends, FastAPI

from . import auth, rooms
from .store import Store


def create_app(store: Store | None = None) -> FastAPI:
    app = FastAPI(title="war3rs lobby", version="0.1.0")
    if store is None:
        store = Store()
    me_dep = auth.make_current_user(store)

    @app.get("/healthz")
    def healthz() -> dict:
        return {"ok": True}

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

    app.include_router(rooms.make_router(store))
    return app


# uvicorn lobby.app:app 的入口形态
app = create_app()
