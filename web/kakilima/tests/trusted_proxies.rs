//! BUG-001: which address the per-IP limits see (PLAN-01 §5.4, D-26). Measured through the guest
//! browsing limit, lowered to 3 a minute per IP; every request has its own install id so only
//! the IP limit can answer 429.

mod support;

use laravel::testing::prelude::*;

fn install(i: usize) -> String {
    format!("00000000-0000-4000-8000-{i:012}")
}

/// E10 as a guest app calls it, with one spoofable header.
async fn app_config(app: &Application, i: usize, ip: [u8; 4], header: (&str, &str)) -> u16 {
    app.get("/api/v1/app-config")
        .header("accept", "application/json")
        .header("x-app-id", "CUSTOMER")
        .header("x-install-id", install(i))
        .header(header.0, header.1)
        .with_ip(ip)
        .await
        .status()
        .as_u16()
}

fn three_a_minute() -> Application {
    app::testing::configure()
        .with_env("RATE_LIMIT_JELAJAH_IP_PER_MENIT", "3")
        .create()
}

fn behind_nginx() -> Application {
    app::testing::configure()
        .with_env("RATE_LIMIT_JELAJAH_IP_PER_MENIT", "3")
        .with_env("TRUSTED_PROXIES", "127.0.0.1, 10.0.0.0/8")
        .create()
}

const LOCAL: [u8; 4] = [127, 0, 0, 1];

#[laravel::test(app = three_a_minute)]
async fn without_trusted_proxies_forwarded_headers_from_clients_are_ignored(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let spoofed = [
        ("x-forwarded-for", "203.0.113.1"),
        ("x-real-ip", "203.0.113.2"),
        ("forwarded", "for=203.0.113.3"),
    ];
    for (i, header) in spoofed.into_iter().enumerate() {
        assert_eq!(app_config(&app, i, LOCAL, header).await, 200);
    }
    assert_eq!(
        app_config(&app, 9, LOCAL, ("x-forwarded-for", "203.0.113.4")).await,
        429,
        "every request counted against the peer 127.0.0.1"
    );
    Ok(())
}

#[laravel::test(app = behind_nginx)]
async fn behind_a_trusted_proxy_each_client_has_its_own_limit(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    for i in 0..6 {
        let client = format!("203.0.113.{}", i + 1);
        assert_eq!(
            app_config(&app, i, LOCAL, ("x-forwarded-for", client.as_str())).await,
            200,
            "{client}"
        );
    }

    for i in 10..13 {
        assert_eq!(
            app_config(&app, i, [10, 1, 2, 3], ("x-forwarded-for", "198.51.100.7")).await,
            200
        );
    }
    assert_eq!(
        app_config(&app, 13, LOCAL, ("x-forwarded-for", "198.51.100.7")).await,
        429,
        "the same client through either proxy shares one count"
    );

    // A client prepending its own X-Forwarded-For: Nginx appends the real address last.
    assert_eq!(
        app_config(&app, 14, LOCAL, ("x-forwarded-for", "198.51.100.8, 198.51.100.7")).await,
        429
    );
    Ok(())
}

#[laravel::test(app = behind_nginx)]
async fn an_untrusted_peer_cannot_pick_its_address(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let peer = [192, 0, 2, 50];
    for i in 0..3 {
        let spoof = format!("203.0.113.{}", i + 1);
        assert_eq!(
            app_config(&app, i, peer, ("x-forwarded-for", spoof.as_str())).await,
            200
        );
    }
    assert_eq!(
        app_config(&app, 3, peer, ("x-forwarded-for", "203.0.113.99")).await,
        429
    );
    assert_eq!(
        app_config(&app, 4, LOCAL, ("x-forwarded-for", "192.0.2.50")).await,
        429,
        "through the proxy the same client is still 192.0.2.50"
    );
    Ok(())
}

#[laravel::test(app = behind_nginx)]
async fn the_admin_login_lock_and_audit_use_the_client_behind_nginx(app: Application) -> laravel::Result<()> {
    let admin = support::super_admin().await?;

    for _ in 0..5 {
        app.post("/admin/login")
            .header("x-forwarded-for", "203.0.113.7")
            .form([("email", admin.email.as_str()), ("password", "salah-sandi-123")])
            .await;
    }

    app.post("/admin/login")
        .header("x-forwarded-for", "198.51.100.9")
        .form([("email", admin.email.as_str()), ("password", support::PASSWORD)])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&admin);

    app.assert_database_has(
        "tbh_audit_logs",
        json!({ "actor_id": admin.id, "action": "admin.logged_in", "ip_address": "198.51.100.9" }),
    )
    .await;
    Ok(())
}

#[test]
#[should_panic(expected = "TRUSTED_PROXIES")]
fn an_invalid_proxy_list_stops_start_up() {
    let _ = app::testing::configure()
        .with_env("TRUSTED_PROXIES", "127.0.0.1,nginx-lokal")
        .create();
}
