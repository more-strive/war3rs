"""gs（对局服务器）intapi 客户端（P2-L2）。

P1 已落的内网面（w3net ``intapi``）在 gs 侧；本模块是 lobby → gs 的
调用半边：

- ``POST /sessions``——建局分配（``AllocRequest`` → ``cmd_addr``）。
  gs 侧按 session_id 台账幂等（同 id 重放回存档地址，组装侧零重入），
  lobby 重试风暴安全（platform-architecture §5 ①）。
- 令牌签发**本地做**（P1-b 契约：``RoomClaims{match_id, user_id,
  slot, exp}``，HS256 对称秘密 ``room_key``——gs ``/join`` 本地验签
  零回调）。room_key 与 gs 同值经配置分发（内网面，非用户可见秘密）。

transport 注入：``httpx.Client(transport=...)``——pytest 用 MockTransport
假 gs，不起真 Rust 进程（真对局 e2e 归后续 L3 合练刀）。
"""

from __future__ import annotations

import time
from typing import Any

import httpx
import jwt

# 令牌 TTL（秒）——与 gs 侧签发档同值（P1-b：5 分钟进房窗）
TOKEN_TTL_SEC = 300


class GsError(Exception):
    """gs 调用失败（status + message 对齐 Rust Reject 形）。"""

    def __init__(self, status: int, message: str) -> None:
        super().__init__(f"gs {status}: {message}")
        self.status = status
        self.message = message


class GsClient:
    """intapi 调用 + 令牌签发（线程安全：httpx.Client 自带连接池）。"""

    def __init__(
        self,
        base_url: str,
        room_key: bytes,
        transport: httpx.BaseTransport | None = None,
        join_timeout_sec: int | None = None,
    ) -> None:
        """transport 注入供测试（MockTransport 假 gs）；生产走真连接。

        join_timeout_sec：进房齐人窗（秒，分配请求随行）——None 走
        allocate 缺省 120；测试/演示压短（e2e 缺席回环 1s 档）。
        """
        self._base = base_url.rstrip("/")
        self._room_key = room_key
        self._join_timeout = join_timeout_sec
        self._http = (
            httpx.Client(timeout=10.0, transport=transport)
            if transport is not None
            else httpx.Client(timeout=10.0)
        )

    def close(self) -> None:
        self._http.close()

    def allocate(
        self,
        *,
        session_id: str,
        map_: str,
        seed: int,
        ruleset: str,
        players: list[dict[str, Any]],
        join_timeout_sec: int | None = None,
    ) -> str:
        """建局分配 → 直连命令端口地址。gs 幂等：同 session_id 重放安全。"""
        timeout = join_timeout_sec if join_timeout_sec is not None else (self._join_timeout or 120)
        resp = self._http.post(
            f"{self._base}/sessions",
            json={
                "session_id": session_id,
                "map": map_,
                "seed": seed,
                "ruleset": ruleset,
                "players": players,
                "join_timeout_sec": timeout,
            },
        )
        if resp.status_code != 200:
            raise GsError(resp.status_code, _message_of(resp))
        return str(resp.json()["cmd_addr"])

    def mint_token(self, match_id: str, user_id: int, slot: int) -> str:
        """进房令牌（RoomClaims 契约：字段名/算法与 gs 验签侧逐字对齐）。"""
        now = int(time.time())
        claims = {
            "match_id": match_id,
            "user_id": user_id,
            "slot": slot,
            "exp": now + TOKEN_TTL_SEC,
        }
        return jwt.encode(claims, self._room_key, algorithm="HS256")


def _message_of(resp: httpx.Response) -> str:
    """失败详情：Rust Reject{message}；非 JSON（网关超时等）退状态行。"""
    try:
        return str(resp.json().get("message", resp.text))
    except ValueError:
        return f"{resp.status_code} {resp.reason_phrase}"
