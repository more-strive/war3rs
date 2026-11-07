"""账号域（P2-L1）：注册 / 登录 / Bearer 校验。

口径记档：
- 密码 KDF 用标准库 ``hashlib.scrypt``（n=2^14, r=8, p=1, dklen=32，
  OOWASP 2023 档）——**零第三方依赖**起步。platform-architecture §3
  终态是 argon2（argon2-cffi 本机未装）——接线刀换 KDF 时串格式
  自带算法名（``scrypt$n$r$p$salt$hash``），可平滑迁移。
- JWT：PyJWT HS256，密钥取 ``LOBBY_SECRET`` 环境变量，缺省 dev 常量
  （**生产必换**——dev 缺省只为本地/测试可跑）。载荷 ``{sub, username,
  exp}``，寿命 12h。刷新令牌/吊销（Redis ``jwt:deny:{jti}``）归后续刀。
"""

from __future__ import annotations

import hashlib
import hmac
import os
import secrets
import time

import jwt
from fastapi import Depends, HTTPException, status
from fastapi.security import HTTPAuthorizationCredentials, HTTPBearer
from pydantic import BaseModel, Field

from .store import Store, UserRecord

_SCRYPT_N = 2**14
_SCRYPT_R = 8
_SCRYPT_P = 1
_DKLEN = 32
_TOKEN_TTL_S = 12 * 3600

DEV_SECRET = "dev-lobby-secret-change-me"


def hash_password(password: str) -> str:
    """scrypt 自描述串：``scrypt$n$r$p$salt_hex$hash_hex``（六段）。"""
    salt = secrets.token_bytes(16)
    digest = hashlib.scrypt(
        password.encode(),
        salt=salt,
        n=_SCRYPT_N,
        r=_SCRYPT_R,
        p=_SCRYPT_P,
        dklen=_DKLEN,
    )
    return f"scrypt${_SCRYPT_N}${_SCRYPT_R}${_SCRYPT_P}${salt.hex()}${digest.hex()}"


def verify_password(password: str, stored: str) -> bool:
    try:
        algo, n_s, r_s, p_s, salt_hex, hash_hex = stored.split("$")
        if algo != "scrypt":
            return False  # 未知 KDF 串（未来 argon2 迁移期由接线刀处理）
        digest = hashlib.scrypt(
            password.encode(),
            salt=bytes.fromhex(salt_hex),
            n=int(n_s),
            r=int(r_s),
            p=int(p_s),
            dklen=len(bytes.fromhex(hash_hex)),
        )
        return hmac.compare_digest(digest.hex(), hash_hex)
    except ValueError:
        return False


def _secret() -> str:
    return os.environ.get("LOBBY_SECRET", DEV_SECRET)


def issue_token(user: UserRecord) -> str:
    now = int(time.time())
    payload = {
        "sub": str(user.id),
        "username": user.username,
        "iat": now,
        "exp": now + _TOKEN_TTL_S,
    }
    return jwt.encode(payload, _secret(), algorithm="HS256")


class RegisterIn(BaseModel):
    username: str = Field(min_length=2, max_length=24)
    password: str = Field(min_length=8, max_length=128)


class LoginIn(BaseModel):
    username: str
    password: str


def register_user(store: Store, body: RegisterIn) -> UserRecord:
    from .store import NameTaken

    try:
        return store.create_user(body.username, hash_password(body.password))
    except NameTaken:
        raise HTTPException(
            status.HTTP_409_CONFLICT, detail="username already taken"
        ) from None


def login(store: Store, body: LoginIn) -> str:
    user = store.user_by_name(body.username)
    # 统一 401，不区分「无此用户/密码错」（防用户名枚举）
    if user is None or not verify_password(body.password, user.password_hash):
        raise HTTPException(status.HTTP_401_UNAUTHORIZED, detail="bad credentials")
    return issue_token(user)


_bearer = HTTPBearer(auto_error=False)


def make_current_user(store: Store):
    """Bearer → UserRecord 的依赖工厂（store 闭包注入——app 工厂组装）。"""

    def dep(
        creds: HTTPAuthorizationCredentials | None = Depends(_bearer),
    ) -> UserRecord:
        if creds is None:
            raise HTTPException(
                status.HTTP_401_UNAUTHORIZED, detail="missing bearer token"
            )
        try:
            payload = jwt.decode(creds.credentials, _secret(), algorithms=["HS256"])
        except jwt.PyJWTError:
            raise HTTPException(
                status.HTTP_401_UNAUTHORIZED, detail="invalid token"
            ) from None
        user = store.user(int(payload["sub"]))
        if user is None:
            raise HTTPException(status.HTTP_401_UNAUTHORIZED, detail="unknown user")
        return user

    return dep


def make_optional_user(store: Store):
    """宽松版身份（L2）：缺席/无效 → None 不 401。

    公开浏览面（房间详情）的附加个性化数据（房客自己的连接信息）需要
    身份，但基础详情对未登录开放——同一个解析路径，错误语义转 None。
    """

    def dep(
        creds: HTTPAuthorizationCredentials | None = Depends(_bearer),
    ) -> UserRecord | None:
        if creds is None:
            return None
        try:
            payload = jwt.decode(creds.credentials, _secret(), algorithms=["HS256"])
        except jwt.PyJWTError:
            return None
        return store.user(int(payload["sub"]))

    return dep
