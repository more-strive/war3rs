"""内存存储（P2-L1 起步档）。

platform-architecture §3 的终态是 MySQL（users/rooms 域）+ Redis（队列/
在线态）——本刀零外部服务依赖起步：同构的内存 Store 先把 API 面钉住，
持久化接线归后续刀（接口按「域方法」切，换实现不动路由层）。

线程口径：FastAPI sync 路由跑线程池，Store 全域持一把锁——大厅域
QPS 量级（注册/建房/加入）下无热点，锁粒度优化等 MySQL 接线时一并。
"""

from __future__ import annotations

import threading
from dataclasses import dataclass, field


@dataclass(frozen=True)
class UserRecord:
    id: int
    username: str
    # scrypt 自描述串（auth.py 的产出格式），不存明文
    password_hash: str


@dataclass
class RoomRecord:
    id: int
    name: str
    mode: str  # "custom" | "rpg"（地图库治理记余量，v1 自由字符串）
    map: str
    max_players: int
    owner_id: int
    # 成员按加入序（房主首位）；离场即移除
    players: list[int] = field(default_factory=list)
    # open → full（人满）/ closed（房主离场解散）；launch 状态机归 L2
    status: str = "open"


class Store:
    """users/rooms 两域的内存实现（id 从 1 递增，确定性）。"""

    def __init__(self) -> None:
        self._lock = threading.Lock()
        self._users: dict[int, UserRecord] = {}
        self._users_by_name: dict[str, int] = {}
        self._rooms: dict[int, RoomRecord] = {}
        self._next_user = 1
        self._next_room = 1

    # ---- users 域 ----

    def create_user(self, username: str, password_hash: str) -> UserRecord:
        with self._lock:
            if username in self._users_by_name:
                raise NameTaken(username)
            uid = self._next_user
            self._next_user += 1
            rec = UserRecord(id=uid, username=username, password_hash=password_hash)
            self._users[uid] = rec
            self._users_by_name[username] = uid
            return rec

    def user_by_name(self, username: str) -> UserRecord | None:
        with self._lock:
            uid = self._users_by_name.get(username)
            return self._users[uid] if uid is not None else None

    def user(self, uid: int) -> UserRecord | None:
        with self._lock:
            return self._users.get(uid)

    # ---- rooms 域 ----

    def create_room(
        self, name: str, mode: str, map_: str, max_players: int, owner_id: int
    ) -> RoomRecord:
        with self._lock:
            rid = self._next_room
            self._next_room += 1
            rec = RoomRecord(
                id=rid,
                name=name,
                mode=mode,
                map=map_,
                max_players=max_players,
                owner_id=owner_id,
                players=[owner_id],
            )
            self._rooms[rid] = rec
            return rec

    def room(self, rid: int) -> RoomRecord | None:
        with self._lock:
            rec = self._rooms.get(rid)
            # 返回浅拷贝防路由层越过锁改内部态（成员表是可变 list）
            if rec is None:
                return None
            copy = RoomRecord(
                id=rec.id,
                name=rec.name,
                mode=rec.mode,
                map=rec.map,
                max_players=rec.max_players,
                owner_id=rec.owner_id,
                players=list(rec.players),
                status=rec.status,
            )
            return copy

    def list_rooms(self, *, open_only: bool = True) -> list[RoomRecord]:
        with self._lock:
            out = []
            for rec in self._rooms.values():
                if open_only and rec.status == "closed":
                    continue
                out.append(
                    RoomRecord(
                        id=rec.id,
                        name=rec.name,
                        mode=rec.mode,
                        map=rec.map,
                        max_players=rec.max_players,
                        owner_id=rec.owner_id,
                        players=list(rec.players),
                        status=rec.status,
                    )
                )
            return out

    def join_room(self, rid: int, uid: int) -> RoomRecord:
        """加入（幂等：已在房返回当前态；满员/已关拒）。"""
        with self._lock:
            rec = self._rooms.get(rid)
            if rec is None:
                raise NoSuchRoom(rid)
            if rec.status == "closed":
                raise RoomClosed(rid)
            if uid not in rec.players:
                if len(rec.players) >= rec.max_players:
                    raise RoomFull(rid)
                rec.players.append(uid)
                rec.status = "full" if len(rec.players) >= rec.max_players else "open"
            return self._copy(rec)

    def leave_room(self, rid: int, uid: int) -> RoomRecord | None:
        """离场；房主离场 = 解散（返回 None 表示房已不在）。"""
        with self._lock:
            rec = self._rooms.get(rid)
            if rec is None:
                raise NoSuchRoom(rid)
            if uid not in rec.players:
                raise NotInRoom(rid, uid)
            if uid == rec.owner_id:
                del self._rooms[rid]
                return None
            rec.players.remove(uid)
            rec.status = "open"  # 有人离场必不满员
            return self._copy(rec)

    @staticmethod
    def _copy(rec: RoomRecord) -> RoomRecord:
        return RoomRecord(
            id=rec.id,
            name=rec.name,
            mode=rec.mode,
            map=rec.map,
            max_players=rec.max_players,
            owner_id=rec.owner_id,
            players=list(rec.players),
            status=rec.status,
        )


# ---- 领域异常（路由层映射 HTTP 状态码）----

class NameTaken(Exception):
    pass


class NoSuchRoom(Exception):
    pass


class RoomFull(Exception):
    pass


class RoomClosed(Exception):
    pass


class NotInRoom(Exception):
    pass
