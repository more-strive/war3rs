//! 静态地图一致性检查；公开资源的版本指纹，不是身份认证或密码学摘要。
pub fn map_fingerprint(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
        })
        .max(1)
}

/// 0 保留给内置场景。真实地图连接必须提供完全相同的本地归档。
pub fn validate_map(server: u64, local: Option<u64>) -> Result<(), &'static str> {
    match (server, local) {
        (0, None) => Ok(()),
        (server, Some(local)) if server != 0 && server == local => Ok(()),
        (0, Some(_)) => Err("服务器使用内置场景，请移除 --map"),
        (_, None) => Err("服务器使用真实地图，请通过 --map 指定同一地图归档"),
        _ => Err("本地地图与服务器地图不一致"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_agreement_rejects_missing_wrong_and_builtin_mixups() {
        let a = map_fingerprint(b"map-a");
        let b = map_fingerprint(b"map-b");
        assert_eq!(validate_map(a, Some(a)), Ok(()));
        assert!(validate_map(a, Some(b)).is_err());
        assert!(validate_map(a, None).is_err());
        assert!(validate_map(0, Some(a)).is_err());
        assert_eq!(validate_map(0, None), Ok(()));
    }
}
