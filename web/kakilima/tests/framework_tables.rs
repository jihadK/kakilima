//! BUG-006: the framework's session, cache and queue tables use `timestamptz` (U80) and the
//! framework's database drivers still work on them.

mod support;

use laravel::db;
use laravel::testing::prelude::*;
use laravel::{cache, queue};

#[laravel::test]
async fn no_column_is_a_timestamp_without_time_zone(_app: Application) -> laravel::Result<()> {
    let columns: Option<String> = db::query!(
        "SELECT coalesce(string_agg(table_name || '.' || column_name, ', ' ORDER BY table_name, column_name), '') FROM information_schema.columns
         WHERE table_schema = current_schema() AND data_type = 'timestamp without time zone'"
    )
    .scalar::<String>()
    .await?;
    assert_eq!(columns.as_deref(), Some(""));
    Ok(())
}

fn database_drivers() -> Application {
    app::testing::configure()
        .with_envs([
            ("CACHE_STORE", "database"),
            ("DB_CACHE_TABLE", "tbs_cache"),
            ("DB_CACHE_LOCK_TABLE", "tbs_cache_locks"),
            ("SESSION_DRIVER", "database"),
            ("SESSION_TABLE", "tbs_sessions"),
            ("DB_QUEUE_TABLE", "tbs_jobs"),
            ("DB_QUEUE_FAILED_TABLE", "tbs_failed_jobs"),
        ])
        .create()
}

#[laravel::test(app = database_drivers)]
async fn the_database_cache_expires_values_and_locks(app: Application) -> laravel::Result<()> {
    cache::put("uji:nilai", "ada", 1.minutes()).await?;
    assert_eq!(cache::get::<String>("uji:nilai").await?.as_deref(), Some("ada"));

    let lock = cache::lock("uji:kunci", 1.minutes())?;
    assert!(lock.acquire().await?);
    assert!(!cache::lock("uji:kunci", 1.minutes())?.acquire().await?);

    app.travel(2.minutes());
    assert_eq!(cache::get::<String>("uji:nilai").await?, None);
    assert!(
        cache::lock("uji:kunci", 1.minutes())?.acquire().await?,
        "an expired lock can be taken again"
    );
    Ok(())
}

#[laravel::test(app = database_drivers)]
async fn the_database_session_keeps_an_admin_logged_in(app: Application) -> laravel::Result<()> {
    let admin = support::super_admin().await?;
    let login = app
        .post("/admin/login")
        .form([("email", admin.email.as_str()), ("password", support::PASSWORD)])
        .await;
    login.assert_redirect_to("/admin");

    app.get("/admin")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia();

    let stored: i64 =
        db::query!("SELECT count(*) FROM tbs_sessions WHERE last_activity > now() - interval '5 minutes'")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
    assert!(stored >= 1, "the session row is stored with a UTC moment");
    Ok(())
}

#[laravel::test(app = database_drivers)]
async fn the_database_queue_tells_due_jobs_from_delayed_ones(_app: Application) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO tbs_jobs (queue, payload, attempts, available_at, created_at) VALUES
         ('uji', '{{}}', 0, now() - interval '1 minute', now()),
         ('uji', '{{}}', 0, now() + interval '1 hour', now())"
    )
    .insert()
    .await?;

    let sizes = queue::manager()
        .sizes("database", "uji")
        .await?
        .expect("the database driver counts jobs");
    assert_eq!((sizes.pending, sizes.delayed, sizes.reserved), (1, 1, 0));
    Ok(())
}
