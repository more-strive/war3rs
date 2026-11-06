"""auth 纯函数层（KDF/JWT）单测——与 test_api.py 的 HTTP 面互补。"""

from __future__ import annotations

import jwt as pyjwt
import pytest

from .auth import DEV_SECRET, hash_password, issue_token, verify_password
from .store import Store, UserRecord


def test_scrypt_roundtrip_and_salt_uniqueness():
    a = hash_password("password123")
    b = hash_password("password123")
    assert a != b, "随机盐：同密码两次哈希必须不同"
    assert verify_password("password123", a)
    assert verify_password("password123", b)
    assert not verify_password("password124", a)


def test_scrypt_format_is_self_describing():
    h = hash_password("x" * 8)
    algo, n, r, p, salt_hex, hash_hex = h.split("$")
    assert algo == "scrypt"
    assert (int(n), int(r), int(p)) == (2**14, 8, 1)
    assert len(bytes.fromhex(salt_hex)) == 16
    assert len(bytes.fromhex(hash_hex)) == 32


def test_malformed_hash_string_is_false_not_crash():
    assert not verify_password("password123", "not-a-hash")
    assert not verify_password("password123", "argon2$1$2$3$4$5")
    assert not verify_password("password123", "scrypt$x$y$z$00$00")


def test_token_roundtrip_payload():
    user = UserRecord(id=7, username="eve", password_hash="unused")
    token = issue_token(user)
    payload = pyjwt.decode(token, DEV_SECRET, algorithms=["HS256"])
    assert payload["sub"] == "7"
    assert payload["username"] == "eve"
    assert "exp" in payload
    # 错钥拒收
    with pytest.raises(pyjwt.PyJWTError):
        pyjwt.decode(token, "wrong-secret", algorithms=["HS256"])
