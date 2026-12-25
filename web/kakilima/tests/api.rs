use laravel::testing::prelude::*;

#[laravel::test]
async fn health_reports_the_application_and_database_are_up(app: Application) {
    app.get("/api/v1/health")
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json(json!({ "status": "ok", "db": "ok" }));
}

#[laravel::test]
async fn health_needs_no_token(app: Application) {
    app.get("/api/v1/health").await.assert_ok();
}

#[laravel::test]
async fn api_routes_live_under_v1_only(app: Application) {
    app.get("/api/health")
        .header("accept", "application/json")
        .await
        .assert_status(404);
}

#[laravel::test]
async fn unknown_api_routes_use_the_error_envelope(app: Application) {
    app.get("/api/v1/tidak-ada")
        .header("accept", "application/json")
        .await
        .assert_status(404)
        .assert_json(json!({
            "code": "TIDAK_DITEMUKAN",
            "message": "Data tidak ditemukan.",
        }));
}

#[laravel::test]
async fn wrong_methods_on_api_routes_use_the_error_envelope(app: Application) {
    app.post("/api/v1/health")
        .header("accept", "application/json")
        .await
        .assert_status(405)
        .assert_json(json!({ "code": "METODE_TIDAK_DIDUKUNG" }));
}

fn database_down() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            ("DATABASE_URL", "postgres://nobody@127.0.0.1:1/none"),
        ])
        .create()
}

#[laravel::test(app = database_down)]
async fn health_reports_503_when_the_database_is_unreachable(app: Application) {
    app.get("/api/v1/health")
        .header("accept", "application/json")
        .await
        .assert_status(503)
        .assert_json(json!({ "status": "error", "db": "error" }));
}
