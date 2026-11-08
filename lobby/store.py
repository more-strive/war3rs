"""内存存储（P2-L1 起步档）。

platform-architecture §3 的终态是 MySQL（users/rooms 域）+ Redis（队列/
在线态）——本刀零外部服务依赖起步：同构的内存 Store 先把 API 面钉住，
持久化接线归后续刀（接口按「域方法」切，换实现不动路由层）。

线程口径：FastAPI sync 路由跑线程池，Store 全域持一把锁——大厅域
QPS 量级（注册/建房/加入）下无热点，锁粒度优化等 MySQL 接线时一并。
"""

from __future__ import annotations

import threading
import time
from dataclasses import dataclass, field


@dataclass(frozen=True)
class UserRecord:
    id: int
    username: str
    # scrypt 自描述串（auth.py 的产出格式），不存明文
    password_hash: str


@dataclass
class MatchInfo:
    """已开对局账本（L2）：gs 分配回执 + 每成员进房令牌。

    tokens/slots 按成员记账（uid → 令牌/槽位）——房客视角只回自己的
    行（令牌是个人进房凭证，互不可见）。result/absent 是 L3 的 gs 回报
    终态（/internal 收件面写入——战报原样快照 + 缺席槽账）。
    """

    session_id: str
    cmd_addr: str
    seed: int
    tokens: dict[int, str] = field(default_factory=dict)
    slots: dict[int, int] = field(default_factory=dict)
    # 终局战报（gs Reporter 的 MatchReport 原样 dict；未终局 None）
    result: dict | None = None
    # 缺席槽（gs join_timeout 到期上报；判负/回队列语义归 P3）
    absent: list[int] | None = None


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
    # open → full（人满）→ launching（start 占位，gs 调用中）→ live
    # （对局在场）；closed（房主离场解散）。launching 是瞬态：gs 失败
    # 回滚 full、成功提交 live——瞬态期间 start 拒（防双击双建局）
    status: str = "open"
    # live 起在册（L2）
    match: MatchInfo | None = None


class Store:
    """users/rooms 两域的内存实现（id 从 1 递增，确定性）。"""

    def __init__(self) -> None:
        self._lock = threading.Lock()
        self._users: dict[int, UserRecord] = {}
        self._users_by_name: dict[str, int] = {}
        self._rooms: dict[int, RoomRecord] = {}
        self._next_user = 1
        self._next_room = 1
        # internal 收件域（L3）：session_id → 战报/缺席；gs_id → 心跳
        self._results: dict[str, dict] = {}
        self._absents: dict[str, list[int]] = {}
        self._heartbeats: dict[str, dict] = {}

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
            # live 房间成员离场：对局仍场（gs 侧断线/重连是另一套），
            # 只从成员册移除（player_match 随之对其闭门）；非 live 才回
            # open（有人离场必不满员）
            if rec.status != "live":
                rec.status = "open"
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
            match=rec.match,
        )

    # ---- launch 域（L2）----

    def begin_launch(
        self, rid: int, owner_id: int
    ) -> tuple[str, list[tuple[int, str]], str, str] | None:
        """占位开局的锁内半边：房主/满员/无在途校验 + 标记 launching。

        返回 (session_id, [(uid, username)...], map, mode) 供锁外调 gs
        （HTTP 不得持域锁——线程池路由下会串行化所有大厅操作）。
        已 live 且成员一致 → None（幂等：调用方直接回当前态，不重入 gs
        ——gs 侧 session_id 台账同样幂等，双保险）。
        """
        with self._lock:
            rec = self._rooms.get(rid)
            if rec is None:
                raise NoSuchRoom(rid)
            if rec.owner_id != owner_id:
                raise NotOwner(rid, owner_id)
            if rec.match is not None:
                return None  # 已 live：幂等
            if rec.status == "launching":
                raise LaunchInProgress(rid)
            if len(rec.players) < rec.max_players:
                raise RoomNotFull(rid)
            rec.status = "launching"
            names = [
                (uid, self._users[uid].username if uid in self._users else str(uid))
                for uid in rec.players
            ]
            return (f"room-{rid}", names, rec.map, rec.mode)

    def commit_launch(
        self, rid: int, info: MatchInfo, players: list[int]
    ) -> RoomRecord:
        """锁内提交：launching → live + 账本入册。

        players 是 begin 时的成员快照——launching 窗口内有人离场（解散
        会删房：commit 撞 NoSuchRoom 如实上抛；成员离场则快照与现册不符
        → 回滚，对局不带上缺席者）。
        """
        with self._lock:
            rec = self._rooms.get(rid)
            if rec is None:
                raise NoSuchRoom(rid)
            if rec.players != players:
                raise MembershipChanged(rid)
            rec.status = "live"
            rec.match = info
            return self._copy(rec)

    def abort_launch(self, rid: int) -> None:
        """gs 失败回滚：launching → full（可重试 start）。"""
        with self._lock:
            rec = self._rooms.get(rid)
            if rec is not None and rec.status == "launching":
                rec.status = "full"

    def player_match(self, rid: int, uid: int) -> tuple[str, str] | None:
        """房客视角连接信息：(cmd_addr, token)——非成员/未 live = None。"""
        with self._lock:
            rec = self._rooms.get(rid)
            if rec is None or rec.match is None or uid not in rec.players:
                return None
            token = rec.match.tokens.get(uid)
            if token is None:
                return None
            return rec.match.cmd_addr, token

    def player_match_state(self, rid: int, uid: int) -> MatchInfo | None:
        """房客视角对局全态拷贝（L3：终态 result/absent 一并带回）——
        非成员/未 live = None。令牌照带（详情面本就只回本人的）。"""
        with self._lock:
            rec = self._rooms.get(rid)
            if rec is None or rec.match is None or uid not in rec.players:
                return None
            m = rec.match
            return MatchInfo(
                session_id=m.session_id,
                cmd_addr=m.cmd_addr,
                seed=m.seed,
                tokens=dict(m.tokens),
                slots=dict(m.slots),
                result=m.result,
                absent=list(m.absent) if m.absent is not None else None,
            )

    # ---- internal 收件域（L3：gs → lobby 战报/缺席/心跳）----

    def record_result(self, session_id: str, report: dict) -> bool:
        """终局战报入账（幂等键 = session_id）：True = 首记，False = 已见。

        台账独立于房间（lobby 重启后 gs 补报的孤儿局也照收）；房间关联
        （session_id = ``room-{rid}`` 命名约定）是 best-effort——房在册
        且 match 对得上才回写终态。
        """
        with self._lock:
            if session_id in self._results:
                return False
            self._results[session_id] = report
            rec = self._room_of(session_id)
            if rec is not None and rec.match is not None:
                rec.match.result = report
            return True

    def record_absent(self, session_id: str, slots: list[int]) -> None:
        """缺席槽入账（join_timeout 到期；一次上报即终态——gs 侧只发一次）。"""
        with self._lock:
            self._absents.setdefault(session_id, []).extend(
                s for s in slots if s not in self._absents[session_id]
            )
            rec = self._room_of(session_id)
            if rec is not None and rec.match is not None:
                rec.match.absent = list(self._absents[session_id])

    def heartbeat(self, gs_id: str, payload: dict) -> None:
        """gs 心跳台账（30s 判死归 P3；v1 只记最后一份 + 时间戳）。"""
        with self._lock:
            self._heartbeats[gs_id] = {"at": time.time(), **payload}

    def heartbeat_of(self, gs_id: str) -> dict | None:
        """gs 心跳读（判死闸用；None = 该 gs 从未上报过心跳——闸跳过）。"""
        with self._lock:
            hb = self._heartbeats.get(gs_id)
            return dict(hb) if hb is not None else None

    def match_result(self, session_id: str) -> dict | None:
        """战报查询（测试/后续战绩面的读面）。"""
        with self._lock:
            return self._results.get(session_id)

    def match_absent(self, session_id: str) -> list[int] | None:
        with self._lock:
            got = self._absents.get(session_id)
            return list(got) if got is not None else None

    def last_heartbeat(self, gs_id: str) -> dict | None:
        with self._lock:
            return self._heartbeats.get(gs_id)

    def _room_of(self, session_id: str) -> RoomRecord | None:
        """session_id → 房间（锁内调用；``room-{rid}`` 命名约定）。"""
        if not session_id.startswith("room-"):
            return None
        try:
            rid = int(session_id[5:])
        except ValueError:
            return None
        return self._rooms.get(rid)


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


class NotOwner(Exception):
    """start 非房主调用。"""


class RoomNotFull(Exception):
    """start 时房间未满员。"""


class LaunchInProgress(Exception):
    """launching 瞬态中重复 start（防双击双建局）。"""


class MembershipChanged(Exception):
    """launching 窗口内成员变动——commit 回滚（对局不带缺席者）。"""
