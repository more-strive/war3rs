"""房间域 v1+L2：建/列/详情/加入/离场 + start（launch 分派）。

P2 验收「两客户端约战成功」：满员后房主 start → gs 建局（``POST
/sessions``）→ 每成员进房令牌（本地 room_key 签发，gs ``/join`` 本地
验签——P1-b 契约）→ 房间 live，房客在房间详情里拿自己的直连地址 +
令牌。gs 调用不持 store 锁（锁外编排：begin → allocate/mint →
commit/abort——瞬态 launching 挡双击）。

房主离场即解散是 v1 最简口径（转让记余量）。live 房间成员离场只出
成员册（对局内断线/重连归 gs 侧重连窗，P5）。
"""

from __future__ import annotations

import secrets
import time

from fastapi import APIRouter, Depends, HTTPException, status
from pydantic import BaseModel, Field

from .auth import make_current_user, make_optional_user
from .gs import GsClient
from .store import (
    LaunchInProgress,
    MatchInfo,
    MembershipChanged,
    NotInRoom,
    NotOwner,
    NoSuchRoom,
    RoomClosed,
    RoomFull,
    RoomNotFull,
    RoomRecord,
    Store,
    UserRecord,
)

DEFAULT_MAX_PLAYERS = 10  # DotA 十人档；RPG 房自定


class RoomIn(BaseModel):
    name: str = Field(min_length=1, max_length=48)
    mode: str = Field(default="custom", pattern="^(custom|rpg)$")
    map: str = Field(default="DotA v6.83d", max_length=64)
    max_players: int = Field(default=DEFAULT_MAX_PLAYERS, ge=1, le=24)


# gs 判死阈（秒）——架构 §③「30s 未见判死」（心跳周期 10s 的三倍容忍；
# 12 刀 gs 侧 HEARTBEAT_SECS=10 同源配对）
GS_DEAD_SECS = 30.0


def gs_liveness_error(store: Store, gs_id: str | None) -> str | None:
    """gs 判死闸（判死窗）：心跳台账新鲜 → None 放行；过期 → 原因串。

    台账无记录（gs 从未上报）或 gs_id 未配置（心跳面未启）→ None——
    旧部署兼容：心跳未启的 gs 照旧分配，allocate 连接拒自负 502。
    """
    if gs_id is None:
        return None
    hb = store.heartbeat_of(gs_id)
    if hb is None:
        return None
    age = time.time() - float(hb.get("at", 0.0))
    if age > GS_DEAD_SECS:
        return f"gs 心跳超时（{age:.0f}s > {GS_DEAD_SECS:.0f}s，gs_id={gs_id}）"
    return None


def make_router(
    store: Store, gs: GsClient | None = None, gs_id: str | None = None
) -> APIRouter:
    """房间路由工厂（store/gs 与 current_user 依赖闭包注入）。

    gs=None（未配置 LOBBY_GS_BASE/ROOM_KEY）→ start 端点 503 明拒；
    建房/加入等账本面不受影响。gs_id=本 lobby 唯一 gs 的心跳身份
    （LOBBY_GS_ID；判死窗）——配置了才启判死闸。
    """
    router = APIRouter(prefix="/rooms", tags=["rooms"])
    me_dep = make_current_user(store)
    optional_dep = make_optional_user(store)

    def names_of(ids: list[int]) -> dict[int, str]:
        return {
            uid: (store.user(uid).username if store.user(uid) else str(uid))
            for uid in ids
        }

    def room_out(rec: RoomRecord) -> dict:
        names = names_of(rec.players)
        return {
            "id": rec.id,
            "name": rec.name,
            "mode": rec.mode,
            "map": rec.map,
            "max_players": rec.max_players,
            "status": rec.status,
            "owner": names.get(rec.owner_id, str(rec.owner_id)),
            "players": [
                {"id": uid, "username": names.get(uid, str(uid))}
                for uid in rec.players
            ],
        }

    @router.post("", status_code=status.HTTP_201_CREATED)
    def create_room(body: RoomIn, me: UserRecord = Depends(me_dep)) -> dict:
        rec = store.create_room(
            name=body.name,
            mode=body.mode,
            map_=body.map,
            max_players=body.max_players,
            owner_id=me.id,
        )
        return room_out(rec)

    @router.get("")
    def list_rooms() -> list[dict]:
        return [
            {
                "id": r.id,
                "name": r.name,
                "mode": r.mode,
                "map": r.map,
                "players": len(r.players),
                "max_players": r.max_players,
                "status": r.status,
            }
            for r in store.list_rooms(open_only=True)
        ]

    @router.get("/{room_id}")
    def room_detail(
        room_id: int,
        me: UserRecord | None = Depends(optional_dep),
    ) -> dict:
        rec = store.room(room_id)
        if rec is None:
            raise HTTPException(status.HTTP_404_NOT_FOUND, detail="no such room")
        out = room_out(rec)
        # 房客视角（L2）：live 且本人在册 → 附自己的直连地址 + 进房令牌
        # （他人令牌不可见——令牌即座位，泄露 = 顶替面）。基础详情保持
        # 公开（大厅浏览面）——无 token 只是不带 match。
        # L3：终局战报/缺席随 match 段回显（房客查房即见战果——真进程
        # e2e 的跨进程断言面）
        if me is not None:
            m = store.player_match_state(room_id, me.id)
            if m is not None:
                match_out = {
                    "session_id": m.session_id,
                    "cmd_addr": m.cmd_addr,
                    "token": m.tokens.get(me.id, ""),
                }
                if m.result is not None:
                    match_out["result"] = m.result
                if m.absent is not None:
                    match_out["absent"] = m.absent
                out["match"] = match_out
        return out

    @router.post("/{room_id}/start")
    def start_match(room_id: int, me: UserRecord = Depends(me_dep)) -> dict:
        """开局分派（房主、满员）：gs 建局 + 每成员令牌 → live。

        幂等：已 live 重放回当前态（gs 侧同 session_id 台账双保险）。
        gs 失败 → 房间回 full 可重试（502 带原因）；launching 瞬态中
        的并发 start → 409。
        """
        if gs is None:
            raise HTTPException(
                status.HTTP_503_SERVICE_UNAVAILABLE,
                detail="lobby 未配置 gs（LOBBY_GS_BASE/LOBBY_ROOM_KEY）",
            )
        dead = gs_liveness_error(store, gs_id)
        if dead:
            # 判死闸（判死窗）：503 明拒优于 allocate 连接拒的 502——
            # 只读检查在 begin 之前，失败不产生房间态回滚
            raise HTTPException(status.HTTP_503_SERVICE_UNAVAILABLE, detail=dead)
        try:
            begun = store.begin_launch(room_id, me.id)
        except NoSuchRoom:
            raise HTTPException(
                status.HTTP_404_NOT_FOUND, detail="no such room"
            ) from None
        except NotOwner:
            raise HTTPException(
                status.HTTP_403_FORBIDDEN, detail="only owner can start"
            ) from None
        except LaunchInProgress:
            raise HTTPException(
                status.HTTP_409_CONFLICT, detail="launch already in progress"
            ) from None
        except RoomNotFull:
            raise HTTPException(
                status.HTTP_409_CONFLICT, detail="room not full"
            ) from None
        if begun is None:  # 已 live：幂等重放
            rec = store.room(room_id)
            if rec is None:  # begin 幂等短路即房间在册——理论不达，防御
                raise HTTPException(
                    status.HTTP_404_NOT_FOUND, detail="no such room"
                )
            return room_out(rec)

        session_id, members, map_, ruleset = begun
        snapshot = [uid for uid, _ in members]
        seed = secrets.randbits(64)
        try:
            cmd_addr = gs.allocate(
                session_id=session_id,
                map_=map_,
                seed=seed,
                ruleset=ruleset,
                players=[
                    {
                        "slot": slot,
                        "user_id": uid,
                        "name": name,
                        # race 空串（DotA 图内选族——选人面归对局内，
                        # 平台侧不定族；记 L2 假设档）
                        "race": "",
                    }
                    for slot, (uid, name) in enumerate(members)
                ],
            )
        except Exception as e:  # gs 不可达/拒——房间回滚可重试
            store.abort_launch(room_id)
            detail = getattr(e, "message", str(e))
            raise HTTPException(
                status.HTTP_502_BAD_GATEWAY, detail=f"gs allocate failed: {detail}"
            ) from None
        tokens = {
            uid: gs.mint_token(session_id, uid, slot)
            for slot, (uid, _) in enumerate(members)
        }
        slots = {uid: slot for slot, (uid, _) in enumerate(members)}
        info = MatchInfo(
            session_id=session_id,
            cmd_addr=cmd_addr,
            seed=seed,  # 账本留真值；外显面不带（room_out/player_match 均不含）
            tokens=tokens,
            slots=slots,
        )
        try:
            rec = store.commit_launch(room_id, info, snapshot)
        except MembershipChanged:
            store.abort_launch(room_id)
            raise HTTPException(
                status.HTTP_409_CONFLICT,
                detail="membership changed during launch, retry",
            ) from None
        except NoSuchRoom:
            # launching 窗口房主离场解散：房间已不在（gs 侧 join_timeout
            # 缺席上报兜底回收孤儿局），如实 404
            raise HTTPException(
                status.HTTP_404_NOT_FOUND, detail="room dissolved during launch"
            ) from None
        return room_out(rec)

    @router.post("/{room_id}/join")
    def join_room(room_id: int, me: UserRecord = Depends(me_dep)) -> dict:
        try:
            rec = store.join_room(room_id, me.id)
        except NoSuchRoom:
            raise HTTPException(
                status.HTTP_404_NOT_FOUND, detail="no such room"
            ) from None
        except RoomFull:
            raise HTTPException(
                status.HTTP_409_CONFLICT, detail="room full"
            ) from None
        except RoomClosed:
            raise HTTPException(
                status.HTTP_409_CONFLICT, detail="room closed"
            ) from None
        return room_out(rec)

    @router.post("/{room_id}/leave")
    def leave_room(room_id: int, me: UserRecord = Depends(me_dep)) -> dict:
        try:
            rec = store.leave_room(room_id, me.id)
        except NoSuchRoom:
            raise HTTPException(
                status.HTTP_404_NOT_FOUND, detail="no such room"
            ) from None
        except NotInRoom:
            raise HTTPException(
                status.HTTP_409_CONFLICT, detail="not in room"
            ) from None
        if rec is None:
            return {"left": True, "room": "dissolved"}
        return room_out(rec)

    return router
