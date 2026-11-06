"""房间域 v1（P2-L1）：建/列/详情/加入/离场。

P2 验收「两客户端约战成功」的数据半边：房间状态机 ``open → full``
（人满）/ ``closed``（房主离场解散）；**launch（分派对局到 gs）是
L2 刀**——接 P1 已落的 intapi（``POST /sessions`` + AllocHook），
本刀只把房间账本钉住。房主离场即解散是 v1 最简口径（转让记余量）。
"""

from __future__ import annotations

from fastapi import APIRouter, Depends, HTTPException, status
from pydantic import BaseModel, Field

from .auth import make_current_user
from .store import (
    NotInRoom,
    NoSuchRoom,
    RoomClosed,
    RoomFull,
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


def make_router(store: Store) -> APIRouter:
    """房间路由工厂（store 与 current_user 依赖闭包注入）。"""
    router = APIRouter(prefix="/rooms", tags=["rooms"])
    me_dep = make_current_user(store)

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
    def room_detail(room_id: int) -> dict:
        rec = store.room(room_id)
        if rec is None:
            raise HTTPException(status.HTTP_404_NOT_FOUND, detail="no such room")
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
