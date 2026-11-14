use super::*;

fn doc_of(text: &str) -> Document {
    let d = super::super::parse(text).unwrap();
    d
}

#[test]
fn same_kind_required() {
    let docs = vec![doc_of(
        "Frame \"TEXT\" \"a\" INHERITS \"b\" { }\nFrame \"BACKDROP\" \"b\" { }\n",
    )];
    // Frame←Frame 合法（类型串不同不碍——E-0024 语料 606 处）
    assert!(Registry::build(&docs).is_ok());
    let docs = vec![doc_of(
        "Texture \"t\" INHERITS \"s\" { }\nString \"s\" { }\n",
    )];
    assert_eq!(
        Registry::build(&docs).unwrap_err(),
        RegistryError::CrossKind {
            name: "t".into(),
            template: "s".into()
        }
    );
}

#[test]
fn cycle_detected() {
    let docs = vec![doc_of(
        "Frame \"TEXT\" \"a\" INHERITS \"b\" { }\nFrame \"TEXT\" \"b\" INHERITS \"a\" { }\n",
    )];
    assert!(matches!(
        Registry::build(&docs),
        Err(RegistryError::Cycle(_))
    ));
}

#[test]
fn forward_reference_and_duplicate() {
    // 前向引用（同文件后定义）合法
    let docs = vec![doc_of(
        "Frame \"TEXT\" \"a\" INHERITS \"later\" { }\nFrame \"TEXT\" \"later\" { }\n",
    )];
    assert!(Registry::build(&docs).is_ok());
    // 重名拒绝
    let docs = vec![doc_of(
        "Frame \"TEXT\" \"x\" { }\nFrame \"TEXT\" \"x\" { }\n",
    )];
    assert_eq!(
        Registry::build(&docs).unwrap_err(),
        RegistryError::Duplicate("x".into())
    );
}
