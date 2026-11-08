//! 4.5 P1-d2b e2e：`w3cli intapi` 内网面建房 → 名册定槽进房 → 快照下行
//! （架构 §11 P1 验收「手动 curl 建房打通一局」的自动化等价：HTTP 面用
//! 裸 TCP 模拟 curl，命令面用真 w3net 客户端）。
#![cfg(feature = "intapi")]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

/// 裸 HTTP 一次往返（免 reqwest 依赖——curl 等价件）
fn http(addr: SocketAddr, method: &str, path: &str, body: Option<&str>) -> (u16, String) {
    let mut s = TcpStream::connect(addr).expect("连内网面");
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let body = body.unwrap_or("");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes()).unwrap();
    let mut buf = String::new();
    s.read_to_string(&mut buf).expect("读响应");
    let status = buf
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    let body = buf.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    (status, body)
}

fn alloc_json(id: &str) -> String {
    // 手写 JSON（测试固件；形状与 AllocRequest 字段一致——结构体保留在
    // 上面 import 供编译期对照，serde_json 不是 w3cli 依赖）
    format!(
        r#"{{"session_id":"{id}","map":"(builtin)3v3","seed":7,"ruleset":"ladder-1v1","players":[{{"slot":5,"user_id":1,"name":"甲","race":"H"}},{{"slot":0,"user_id":2,"name":"乙","race":"O"}}],"join_timeout_sec":30}}"#
    )
}

#[test]
fn curl_alloc_join_and_snapshots() {
    // 内网面起在随机口（ready 通道拿实际地址）
    let (tx, rx) = std::sync::mpsc::channel::<SocketAddr>();
    let server = std::thread::spawn(move || {
        let _ = w3cli::intapi_serve::run(w3cli::intapi_serve::IntapiCli {
            addr: "127.0.0.1:0".parse().unwrap(),
            game: None,
            map: None,
            heroes: true,
            tick_ms: 20,
            burst: 1,
            lobby: None,
            gs_id: None,
            room_key: Vec::new(),
            internal_key: Vec::new(),
            replay_dir: None,
            on_bound: Some(tx),
        });
    });
    let addr = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("内网面就绪");

    // ① 健康
    let (st, body) = http(addr, "GET", "/health", None);
    assert_eq!(st, 200, "health 200：{body}");

    // ② curl 建房（POST /sessions）
    let (st, body) = http(addr, "POST", "/sessions", Some(&alloc_json("m_cli")));
    assert_eq!(st, 200, "分配 200：{body}");
    assert!(body.contains("\"cmd_addr\""), "回执带命令端口：{body}");
    let cmd_addr: String = body
        .split("\"cmd_addr\":\"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .expect("解析 cmd_addr")
        .to_string();
    // 回执可直连（274 归一化：unspecified bind → loopback；本断言随刀
    // 重锚——旧钉 0.0.0.0 前缀自归一化起即红）
    assert!(
        cmd_addr.starts_with("127.0.0.1:"),
        "动态端口回执可直连：{cmd_addr}"
    );

    // ③ 两端按名册进房（逆序名单槽：甲→5 / 乙→0）
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let a = w3net::Client::connect(&cmd_addr, "甲")
            .await
            .expect("甲进房");
        let b = w3net::Client::connect(&cmd_addr, "乙")
            .await
            .expect("乙进房");
        assert_eq!(a.player, 5, "名册定槽：甲 → 5");
        assert_eq!(b.player, 0, "名册定槽：乙 → 0");
        // 名册外拒
        assert!(
            w3net::Client::connect(&cmd_addr, "丙").await.is_err(),
            "名册外玩家拒"
        );
        // 快照下行（打通 = 视图流在跑）
        let mut a = a;
        let mut b = b;
        assert!(w3net::wait_snapshot(&mut a).await.is_some(), "甲收快照");
        assert!(w3net::wait_snapshot(&mut b).await.is_some(), "乙收快照");
    });
    drop(rt);

    // ④ 在管会话计数
    let (st, body) = http(addr, "GET", "/health", None);
    assert_eq!(st, 200);
    assert!(body.contains("\"active_sessions\":1"), "台账 1 局：{body}");

    // 内网面线程随进程测试结束而终止（阻塞服务——测试进程退出即回收）
    drop(server);
}
