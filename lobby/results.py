"""gs → lobby 收件面（P2-L3：架构 §5 ②③⑤ 的 lobby 半边）。

Rust 侧 ``w3net::intapi::reporter``（151/160 刀）的三件上报在此收账——
**契约逐字对齐**（跨语言合缝面，改动须双侧同步）：

- ``POST /internal/matches/{session_id}/result``——终局战报
  （MatchReport serde 字段名 snake_case 原样）。幂等键 = session_id：
  重放回 ``200 {"status":"already"}``（Rust 侧 2xx 全算成功——「重试
  风暴下台账只记一份」的合缝）。
- ``POST /internal/matches/{session_id}/absent``——进房窗缺席槽
  （``{"slots":[u8...]}``；join_timeout 到期一次上报）。
- ``POST /internal/heartbeat``——gs 心跳（30s 判死归 P3；v1 只记账）。

鉴权：内网 HMAC-SHA256——请求头 ``x-signature: hex(hmac(key, body))``
对 **raw body** 计算（FastAPI 的 JSON 重序列化不保字节序，验签必须
在解析前拿原始字节——路由用 async + ``await request.body()``）。
``LOBBY_INTERNAL_KEY`` 未配置 → 503 明拒（部署面显式，与 start 同风）。
"""

from __future__ import annotations

import hashlib
import hmac as hmac_mod

from fastapi import APIRouter, HTTPException, Request, status
from pydantic import BaseModel, Field

from .store import Store


class ReportPlayerIn(BaseModel):
    """胜负行（Rust ReportPlayer serde 原字段名）。"""

    slot: int = Field(ge=0, le=255)
    outcome: str  # "win" | "lose" | "leave"
    leave_tick: int | None = None


class ReportStatsIn(BaseModel):
    """战绩行（Rust ReportStats；v1 gs 侧恒空表，形状先钉住）。"""

    slot: int = Field(ge=0, le=255)
    hero: str
    kills: int
    deaths: int
    assists: int
    cs: int
    gpm: int
    hero_damage: int


class MatchReportIn(BaseModel):
    """终局战报（Rust MatchReport serde 原字段名——跨语言契约面）。"""

    final_tick: int
    tick_hash: str
    players: list[ReportPlayerIn]
    stats: list[ReportStatsIn] = Field(default_factory=list)
    replay_path: str
    duration_ms: int


class AbsentIn(BaseModel):
    """缺席上报体（Rust Absent serde：slots = 未入册槽位号）。"""

    slots: list[int] = Field(default_factory=list)


class HeartbeatIn(BaseModel):
    """gs 心跳（Rust Heartbeat serde）。"""

    gs_id: str
    active_sessions: int
    load: float
    mem_mb: int


def _sign(key: bytes, body: bytes) -> str:
    return hmac_mod.new(key, body, hashlib.sha256).hexdigest()


def make_internal_router(store: Store, internal_key: bytes | None) -> APIRouter:
    """gs 内网收件路由（internal_key None → 全端点 503 明拒）。"""

    router = APIRouter(prefix="/internal", tags=["internal"])

    def _check_sig(request: Request, body: bytes) -> None:
        if internal_key is None:
            raise HTTPException(
                status.HTTP_503_SERVICE_UNAVAILABLE,
                detail="lobby 未配置内网密钥（LOBBY_INTERNAL_KEY）",
            )
        got = request.headers.get("x-signature", "")
        want = _sign(internal_key, body)
        if not hmac_mod.compare_digest(got, want):
            raise HTTPException(status.HTTP_401_UNAUTHORIZED, detail="bad signature")

    @router.post("/matches/{session_id}/result")
    async def report_result(session_id: str, request: Request) -> dict:
        body = await request.body()
        _check_sig(request, body)
        report = MatchReportIn.model_validate_json(body).model_dump()
        first = store.record_result(session_id, report)
        return {"status": "recorded" if first else "already"}

    @router.post("/matches/{session_id}/absent")
    async def report_absent(session_id: str, request: Request) -> dict:
        body = await request.body()
        _check_sig(request, body)
        absent = AbsentIn.model_validate_json(body)
        store.record_absent(session_id, absent.slots)
        return {"status": "recorded"}

    @router.post("/heartbeat")
    async def beat(request: Request) -> dict:
        body = await request.body()
        _check_sig(request, body)
        hb = HeartbeatIn.model_validate_json(body)
        store.heartbeat(hb.gs_id, hb.model_dump())
        return {"status": "ok"}

    return router
