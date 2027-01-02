//! Login OTP & app tokens (PLAN-01 E01–E05, E17, E18; PLAN-03 E33; KPT-172, KPT-188).
//! Codes come from the `array` OTP driver's outbox (`OTP_DRIVER=array`, tests only).

mod support;

use app::models::{AccessToken, SellerProfile, User};
use app::services::otp_sender::outbox;
use laravel::model::update;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

macro_rules! from_app {
    ($request:expr) => {
        $request
            .header("accept", "application/json")
            .header("x-app-version", "1.0.0")
            .header("x-app-platform", "android")
            .header("x-timezone", "Asia/Jakarta")
    };
}

async fn request_code(app: &Application, phone: &str, client: &str) -> TestResponse {
    from_app!(app.post("/api/v1/auth/otp/request"))
        .json(json!({ "phone": phone, "app": client }))
        .await
}

async fn verify(app: &Application, phone: &str, code: &str, client: &str) -> TestResponse {
    from_app!(app.post("/api/v1/auth/otp/verify"))
        .json(json!({ "phone": phone, "code": code, "app": client, "device_name": "Redmi 9A" }))
        .await
}

/// Full E01 + E02; returns the E02 `data`.
async fn login(app: &Application, e164: &str, client: &str) -> Value {
    age_codes().await;
    request_code(app, e164, client).await.assert_ok();
    let code = outbox::latest(e164).expect("a code was sent");
    let response = verify(app, e164, &code, client).await;
    response.assert_ok();
    response.json()["data"].clone()
}

fn token_of(data: &Value) -> String {
    data["token"].as_str().unwrap().to_owned()
}

#[laravel::test]
async fn a_new_number_signs_in_and_gets_a_scoped_token(app: Application) {
    let sent = request_code(&app, "0812-7000-0001", "MERCHANT").await;
    sent.assert_ok().assert_json(json!({
        "data": { "phone": "+6281270000001", "channel": "LOG", "expires_in": 300, "resend_in": 60, "code_length": 6 }
    }));
    let code = outbox::latest("+6281270000001").unwrap();

    let response = verify(&app, "081270000001", &code, "MERCHANT").await;
    response.assert_ok();
    let data = &response.json()["data"];
    assert_eq!(data["token_type"], "Bearer");
    assert_eq!(data["scope"], "pedagang");
    assert_eq!(data["is_new_user"], true);
    assert_eq!(data["user"]["name"], Value::Null);
    assert_eq!(data["user"]["seller"], Value::Null);
    assert_eq!(data["user"]["roles"], json!(["PEMBELI"]));
    assert!(data["expires_at"].as_str().unwrap().ends_with("+07:00"));
    let token = token_of(data);
    assert!(token.contains('|'));

    let stored = AccessToken::query().first().await.unwrap().unwrap();
    assert_ne!(stored.token_hash, token, "only the hash is stored");
    assert_eq!(stored.name, "Redmi 9A");
    let hours = stored.expires_at.duration_since(stored.created_at).as_hours();
    assert!((180 * 24 - 1..=180 * 24).contains(&hours), "K-12: {hours}");

    from_app!(app.get("/api/v1/me"))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.phone", "+6281270000001")
        .assert_json_path("data.token_scope", "pedagang");

    // The code is single use (AT-03).
    verify(&app, "081270000001", &code, "MERCHANT")
        .await
        .assert_status(410)
        .assert_json(json!({ "code": "OTP_KEDALUWARSA" }));
}

#[laravel::test]
async fn an_existing_account_keeps_its_data_and_can_set_its_name(app: Application) -> laravel::Result<()> {
    let data = login(&app, "+6281270000002", "CUSTOMER").await;
    let token = token_of(&data);

    from_app!(app.patch("/api/v1/me"))
        .token(&token)
        .json(json!({ "name": "  Siti   Aminah " }))
        .await
        .assert_ok()
        .assert_json_path("data.name", "Siti Aminah");
    from_app!(app.patch("/api/v1/me"))
        .token(&token)
        .json(json!({ "name": "S" }))
        .await
        .assert_status(422)
        .assert_json(json!({ "code": "DATA_TIDAK_VALID", "errors": { "name": ["Nama wajib diisi, 2–60 huruf."] } }));

    let again = login(&app, "+6281270000002", "MERCHANT").await;
    assert_eq!(again["is_new_user"], false);
    assert_eq!(again["user"]["name"], "Siti Aminah");
    assert_eq!(User::query().count().await?, 1, "one number, one account (K-16)");
    Ok(())
}

#[laravel::test]
async fn bad_input_gets_the_documented_errors(app: Application) {
    request_code(&app, "0212345678", "CUSTOMER")
        .await
        .assert_status(422)
        .assert_json(json!({ "code": "NOMOR_TIDAK_VALID", "errors": { "phone": ["Nomor HP tidak valid. Contoh: 0812 3456 7890."] } }));
    request_code(&app, "081270000003", "KASIR")
        .await
        .assert_status(422)
        .assert_json(json!({ "code": "DATA_TIDAK_VALID", "errors": { "app": ["Aplikasi tidak dikenal."] } }));
    verify(&app, "abc", "123456", "CUSTOMER")
        .await
        .assert_status(422)
        .assert_json(json!({ "code": "NOMOR_TIDAK_VALID" }));
    verify(&app, "081270000003", "123456", "CUSTOMER")
        .await
        .assert_status(410)
        .assert_json(json!({ "code": "OTP_KEDALUWARSA" }));
}

#[laravel::test]
async fn wrong_codes_count_down_then_burn_the_code(app: Application) {
    request_code(&app, "081270000004", "CUSTOMER").await.assert_ok();
    let code = outbox::latest("+6281270000004").unwrap();
    let wrong = if code == "000000" { "111111" } else { "000000" };

    verify(&app, "081270000004", wrong, "CUSTOMER")
        .await
        .assert_status(422)
        .assert_json(json!({ "code": "OTP_SALAH", "message": "Kode salah. Sisa 4 kali percobaan." }));
    // A code asked for in the other app counts as wrong (D-13).
    verify(&app, "081270000004", &code, "MERCHANT")
        .await
        .assert_status(422)
        .assert_json(json!({ "code": "OTP_SALAH" }));
    for _ in 0..3 {
        verify(&app, "081270000004", wrong, "CUSTOMER").await.assert_status(422);
    }
    verify(&app, "081270000004", &code, "CUSTOMER")
        .await
        .assert_status(410)
        .assert_json(json!({ "code": "OTP_KEDALUWARSA" }));
}

#[laravel::test]
async fn otp_requests_are_throttled_per_number_and_per_ip(app: Application) {
    request_code(&app, "081270000005", "CUSTOMER").await.assert_ok();
    let again = request_code(&app, "081270000005", "CUSTOMER").await;
    again
        .assert_status(429)
        .assert_header_present("retry-after")
        .assert_json(json!({ "code": "OTP_TUNGGU" }));
    let wait = again.json()["retry_after"].as_i64().unwrap();
    assert!((1..=60).contains(&wait), "{wait}");
    assert_eq!(outbox::count("+6281270000005"), 1, "nothing sent while waiting");

    // §5.4: 20 code requests per IP per hour.
    for n in 0..18 {
        request_code(&app, &format!("0812710000{n:02}"), "CUSTOMER")
            .await
            .assert_ok();
    }
    request_code(&app, "081271000099", "CUSTOMER")
        .await
        .assert_status(429)
        .assert_json(json!({ "code": "TERLALU_BANYAK_PERMINTAAN" }));
    assert_eq!(outbox::count("+6281271000099"), 0);
}

#[laravel::test]
async fn ten_wrong_codes_in_an_hour_lock_the_number(app: Application) {
    let wrong = |code: &str| {
        if code == "000000" {
            "111111".to_owned()
        } else {
            "000000".to_owned()
        }
    };
    request_code(&app, "081270000006", "CUSTOMER").await.assert_ok();
    let code = outbox::latest("+6281270000006").unwrap();
    for _ in 0..5 {
        verify(&app, "081270000006", &wrong(&code), "CUSTOMER")
            .await
            .assert_status(422);
    }
    // A new code after the cooldown: the wrong count per number carries on.
    update!(app::models::OtpCode::query() {
        created_at: laravel::now().timestamp() - jiff::SignedDuration::from_mins(2),
    })
    .await
    .unwrap();
    request_code(&app, "081270000006", "CUSTOMER").await.assert_ok();
    let code = outbox::latest("+6281270000006").unwrap();
    for _ in 0..5 {
        verify(&app, "081270000006", &wrong(&code), "CUSTOMER")
            .await
            .assert_status(422);
    }

    verify(&app, "081270000006", &code, "CUSTOMER")
        .await
        .assert_status(429)
        .assert_json(
            json!({ "code": "OTP_TERKUNCI", "message": "Terlalu banyak kode salah. Coba lagi dalam 30 menit." }),
        );
    request_code(&app, "081270000006", "CUSTOMER")
        .await
        .assert_status(429)
        .assert_json(json!({ "code": "OTP_TERKUNCI" }));
}

#[laravel::test]
async fn token_routes_need_a_valid_token(app: Application) {
    let response = from_app!(app.get("/api/v1/me")).await;
    response
        .assert_status(401)
        .assert_header("www-authenticate", "Bearer")
        .assert_json(json!({ "code": "BELUM_MASUK" }));

    for token in ["rubbish", "1|aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"] {
        from_app!(app.get("/api/v1/me"))
            .token(token)
            .await
            .assert_status(401)
            .assert_header("www-authenticate", r#"Bearer error="invalid_token""#)
            .assert_json(json!({ "code": "BELUM_MASUK" }));
    }
}

#[laravel::test]
async fn a_token_of_the_wrong_app_is_refused_with_403(app: Application) -> laravel::Result<()> {
    let seller = support::verified_seller().await?;
    let merchant = login(&app, "+6281270000007", "MERCHANT").await;

    from_app!(app.post(format!("/api/v1/sellers/{}/contact", seller.id)))
        .token(token_of(&merchant))
        .await
        .assert_status(403)
        .assert_json(json!({ "code": "TIDAK_DIIZINKAN", "message": "Anda tidak punya akses untuk aksi ini." }));
    Ok(())
}

#[laravel::test]
async fn e33_shows_the_number_only_to_signed_in_buyers(app: Application) -> laravel::Result<()> {
    let seller = support::verified_seller().await?;
    let owner = User::find(seller.user_id).await?.unwrap();
    let buyer = login(&app, "+6281270000008", "CUSTOMER").await;
    let url = format!("/api/v1/sellers/{}/contact", seller.id);

    from_app!(app.post(&url)).await.assert_status(401);

    let shown = from_app!(app.post(&url)).token(token_of(&buyer)).await;
    shown
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json_path("data.phone", owner.phone.as_str());
    let wa = shown.json()["data"]["whatsapp_url"].as_str().unwrap().to_owned();
    assert!(
        wa.starts_with(&format!(
            "https://wa.me/{}?text=Halo%20Bakso%20Pak%20Darto",
            &owner.phone[1..]
        )),
        "{wa}"
    );

    let mut hidden = SellerProfile::find(seller.id).await?.unwrap();
    update!(hidden { show_contact: false }).await?;
    from_app!(app.post(&url))
        .token(token_of(&buyer))
        .await
        .assert_status(403)
        .assert_json(json!({ "code": "KONTAK_TIDAK_TERSEDIA" }));

    from_app!(app.post("/api/v1/sellers/999999/contact"))
        .token(token_of(&buyer))
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn logout_revokes_only_this_token(app: Application) {
    let merchant = login(&app, "+6281270000009", "MERCHANT").await;
    let customer = login(&app, "+6281270000009", "CUSTOMER").await;

    from_app!(app.post("/api/v1/auth/logout"))
        .token(token_of(&merchant))
        .await
        .assert_status(204);
    from_app!(app.get("/api/v1/me"))
        .token(token_of(&merchant))
        .await
        .assert_status(401)
        .assert_header("www-authenticate", r#"Bearer error="invalid_token""#);
    from_app!(app.get("/api/v1/me"))
        .token(token_of(&customer))
        .await
        .assert_ok();
}

#[laravel::test]
async fn logout_all_revokes_every_token_in_both_apps(app: Application) -> laravel::Result<()> {
    let merchant = login(&app, "+6281270000010", "MERCHANT").await;
    let customer = login(&app, "+6281270000010", "CUSTOMER").await;

    from_app!(app.post("/api/v1/auth/logout-all"))
        .token(token_of(&customer))
        .await
        .assert_status(204);
    for data in [&merchant, &customer] {
        from_app!(app.get("/api/v1/me"))
            .token(token_of(data))
            .await
            .assert_status(401);
    }
    assert_eq!(AccessToken::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn an_expired_token_is_401(app: Application) -> laravel::Result<()> {
    let data = login(&app, "+6281270000011", "CUSTOMER").await;
    update!(AccessToken::query() {
        expires_at: laravel::now().timestamp() - jiff::SignedDuration::from_secs(1),
    })
    .await?;

    from_app!(app.get("/api/v1/me"))
        .token(token_of(&data))
        .await
        .assert_status(401)
        .assert_json(json!({ "code": "BELUM_MASUK" }));
    Ok(())
}

#[laravel::test]
async fn refresh_issues_a_new_token_and_kills_the_old_one(app: Application) -> laravel::Result<()> {
    let data = login(&app, "+6281270000012", "MERCHANT").await;
    let old = token_of(&data);

    let refreshed = from_app!(app.post("/api/v1/auth/token/refresh")).token(&old).await;
    refreshed.assert_ok().assert_json_path("data.scope", "pedagang");
    let new = refreshed.json()["data"]["token"].as_str().unwrap().to_owned();
    assert_ne!(new, old);

    from_app!(app.get("/api/v1/me")).token(&old).await.assert_status(401);
    from_app!(app.get("/api/v1/me")).token(&new).await.assert_ok();
    assert_eq!(AccessToken::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn a_deactivated_account_cannot_sign_in_and_its_tokens_stop(app: Application) -> laravel::Result<()> {
    let data = login(&app, "+6281270000013", "CUSTOMER").await;
    let mut user = User::query().first().await?.unwrap();
    update!(user {
        deactivated_at: Some(laravel::now().timestamp())
    })
    .await?;

    from_app!(app.get("/api/v1/me"))
        .token(token_of(&data))
        .await
        .assert_status(401);

    update!(app::models::OtpCode::query() {
        created_at: laravel::now().timestamp() - jiff::SignedDuration::from_mins(2),
    })
    .await?;
    request_code(&app, "081270000013", "CUSTOMER").await.assert_ok();
    let code = outbox::latest("+6281270000013").unwrap();
    verify(&app, "081270000013", &code, "CUSTOMER")
        .await
        .assert_status(403)
        .assert_json(json!({ "code": "AKUN_DINONAKTIFKAN" }));
    Ok(())
}

fn whatsapp_driver() -> Application {
    app::testing::configure().with_env("OTP_DRIVER", "whatsapp").create()
}

#[laravel::test(app = whatsapp_driver)]
async fn without_a_provider_the_code_cannot_be_sent(app: Application) -> laravel::Result<()> {
    request_code(&app, "081270000014", "CUSTOMER")
        .await
        .assert_status(503)
        .assert_json(json!({ "code": "OTP_GAGAL_KIRIM" }));
    // Not sent = no cooldown (U71c), and the attempts are logged without the code.
    request_code(&app, "081270000014", "CUSTOMER").await.assert_status(503);
    let logs = app::models::MessageLog::query().get().await?;
    assert_eq!(logs.len(), 4, "WhatsApp then SMS, twice");
    assert!(logs.iter().all(|log| log.status == "GAGAL"));
    Ok(())
}

async fn boot_error(envs: &[(&str, &str)]) -> String {
    let app = app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
        ])
        .with_envs(envs.iter().copied())
        .create();
    app.boot()
        .await
        .expect_err("the server must refuse to start")
        .to_string()
}

#[laravel::test]
async fn test_numbers_and_the_log_driver_are_refused_outside_local(_app: Application) {
    let error = boot_error(&[
        ("APP_ENV", "production"),
        ("OTP_DRIVER", "whatsapp"),
        ("OTP_TEST_NUMBERS", "081100000001:123456"),
    ])
    .await;
    assert!(error.contains("OTP_TEST_NUMBERS"), "{error}");
    assert!(!error.contains("123456"), "the fixed code is never echoed");

    let error = boot_error(&[("APP_ENV", "staging"), ("OTP_DRIVER", "log")]).await;
    assert!(error.contains("OTP_DRIVER=log"), "{error}");

    let error = boot_error(&[("APP_ENV", "production"), ("OTP_DRIVER", "array")]).await;
    assert!(error.contains("OTP_DRIVER=array"), "{error}");
}

/// Moves every sent code two minutes into the past, past the 60-second resend cooldown.
async fn age_codes() {
    update!(app::models::OtpCode::query() {
        created_at: laravel::now().timestamp() - jiff::SignedDuration::from_mins(2),
    })
    .await
    .unwrap();
}

#[laravel::test]
async fn admin_deactivation_revokes_every_token(app: Application) -> laravel::Result<()> {
    support::masters().await?;
    let admin = support::regular_admin().await?;
    let data = login(&app, "+6281270000015", "MERCHANT").await;
    let user = User::query().first().await?.unwrap();

    app.post(format!("/admin/users/{}/deactivate", user.id))
        .acting_as(&admin)
        .from(&format!("/admin/users/{}", user.id))
        .form([("reason_code", "PENIPUAN"), ("note", "Laporan pembeli")])
        .await
        .assert_redirect_back_without_errors();

    assert_eq!(AccessToken::query().count().await?, 0, "AT-08");
    from_app!(app.get("/api/v1/me"))
        .token(token_of(&data))
        .await
        .assert_status(401);
    Ok(())
}

#[laravel::test]
async fn logout_accepts_the_push_token_to_forget(app: Application) {
    let data = login(&app, "+6281270000016", "CUSTOMER").await;
    from_app!(app.post("/api/v1/auth/logout"))
        .token(token_of(&data))
        .json(json!({ "fcm_token": "dXkExampleFcmToken" }))
        .await
        .assert_status(204);
    from_app!(app.get("/api/v1/me"))
        .token(token_of(&data))
        .await
        .assert_status(401);
}
