#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

use infrarust_api::services::config_service::ServerConfig;
use infrarust_api::types::{ServerAddress as ApiServerAddress, ServerId};
use infrarust_config::ServerAddress;
use infrarust_core::loadbalancer::BackendState;
use infrarust_plugin_admin_api::health_checker;
use infrarust_test_harness::{FakeBackend, ServerSpec, TestProxy};
use toml::{Table, Value};

const THREE_PROBES: Duration = Duration::from_secs(8);

fn probe_every_sweep(table: &mut Table) {
    table.insert("send_proxy_protocol".into(), Value::Boolean(true));
    table.insert(
        "active_health".into(),
        Value::Table(Table::from_iter([
            ("kind".to_string(), Value::String("status_ping".into())),
            ("probe_healthy".to_string(), Value::Boolean(true)),
            ("interval".to_string(), Value::String("0s".into())),
        ])),
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_probes_send_the_proxy_protocol_header_the_backend_requires() {
    let backend = FakeBackend::builder()
        .require_proxy_protocol()
        .spawn()
        .await
        .unwrap();
    let proxy = TestProxy::builder()
        .server(
            ServerSpec::offline("lobby")
                .backend(backend.addr())
                .patch(probe_every_sweep),
        )
        .start()
        .await
        .unwrap();
    let address: ServerAddress = backend.addr().to_string().parse().unwrap();

    tokio::time::timeout(THREE_PROBES, async {
        while backend.status_requests() < 3 {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .unwrap_or_else(|_| {
        panic!(
            "every probe must complete a status exchange, got {} out of {} connections",
            backend.status_requests(),
            backend.accepted_connections()
        )
    });
    assert_eq!(
        proxy.services().backend_health.snapshot(&address).state,
        BackendState::Healthy,
        "a backend that requires the PROXY header stays healthy under active probing"
    );

    proxy.shutdown().await.unwrap();
}

#[tokio::test]
async fn the_admin_api_health_check_sends_the_proxy_protocol_header_the_backend_requires() {
    let backend = FakeBackend::builder()
        .require_proxy_protocol()
        .spawn()
        .await
        .unwrap();
    let config = ServerConfig::new(ServerId::new("lobby"))
        .addresses(vec![ApiServerAddress {
            host: backend.addr().ip().to_string(),
            port: backend.addr().port(),
        }])
        .send_proxy_protocol(true);

    let result = health_checker::check(&config).await;

    assert!(result.online, "{:?}", result.error);
}
