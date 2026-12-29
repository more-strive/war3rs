// E-0212 / E-0323: the embedded scripts differ between registered containers.
const ORIGINAL: &str = "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c";
const LOCAL: &str = "326d7ea8fb2bf20bd540259ebc3e80d398cf1be79fe1827691927c9008107495";
pub const DOTA_SHA256: [&str; 2] = [ORIGINAL, LOCAL];

pub fn script_bytes(hash: &str) -> usize {
    match hash {
        ORIGINAL => 3_169_637,
        LOCAL => 3_026_043,
        _ => panic!("unregistered DotA SHA-256: {hash}"),
    }
}

#[test]
fn registered_script_lengths() {
    assert_eq!(DOTA_SHA256.map(script_bytes), [3_169_637, 3_026_043]);
}

#[test]
#[should_panic(expected = "unregistered DotA SHA-256")]
fn reject_unknown_container() {
    script_bytes(&"0".repeat(64));
}
