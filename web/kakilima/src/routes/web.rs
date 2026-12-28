use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::{Head, Robots};
use laravel::http::middleware::ValidateSignature;
use laravel::routing::Router;

use crate::http::handlers::admin::{
    admins, auth, categories, dashboard, password, phone_checks, profile, seller_files, seller_status, seller_whatsapp,
    sellers, setting_history, settings, user_phone, user_status, users, verifications,
};
use crate::http::handlers::welcome;
use crate::http::middleware::{active_admin, indonesian, super_admin};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route
        .with_head(Head::new().robots(Robots::None).title_template("%s · KAKI LIMA Admin"))
        .prefix("/admin")
        .middleware(indonesian)
        .group(|route| {
            route.middleware(RedirectIfAuthenticated).group(|route| {
                route.get("/login", auth::create).with_head(Head::new().title("Masuk"));
                route.post("/login", auth::store);
            });

            route.middleware((Authenticate, active_admin)).group(|route| {
                route.post("/logout", auth::destroy);
                route
                    .get("/password", password::edit)
                    .with_head(Head::new().title("Buat kata sandi baru"));
                route.post("/password", password::update);

                route
                    .get("/", dashboard::show)
                    .with_head(Head::new().title("Dashboard"));

                route
                    .get("/sellers", sellers::index)
                    .with_head(Head::new().title("Pedagang"));
                route
                    .get("/sellers/create", sellers::create)
                    .with_head(Head::new().title("Daftarkan pedagang"));
                route.post("/sellers", sellers::store);
                route.get("/sellers/phone-check", phone_checks::show);
                route.get("/sellers/timezone", phone_checks::timezone);
                route
                    .get("/sellers/{seller}", sellers::show)
                    .with_head(Head::new().title("Detail pedagang"));
                route
                    .get("/sellers/{seller}/registered", sellers::registered)
                    .with_head(Head::new().title("Pedagang terdaftar"));
                route.post("/sellers/{seller}/approve", seller_status::approve);
                route.post("/sellers/{seller}/reject", seller_status::reject);
                route.post("/sellers/{seller}/deactivate", seller_status::deactivate);
                route.post("/sellers/{seller}/reactivate", seller_status::reactivate);
                route.post("/sellers/{seller}/whatsapp", seller_whatsapp::store);
                route.get("/sellers/{seller}/stall-photo", seller_files::stall);
                route.post("/sellers/{seller}/ktp", seller_files::reveal);
                route
                    .get("/sellers/{seller}/ktp", seller_files::ktp)
                    .middleware(ValidateSignature);
                route.post("/sellers/{seller}/ktp/upload", seller_files::upload);

                route
                    .get("/verifications", verifications::index)
                    .with_head(Head::new().title("Verifikasi"));
                route
                    .get("/verifications/{seller}", verifications::show)
                    .with_head(Head::new().title("Tinjau pendaftaran"));

                route
                    .get("/users", users::index)
                    .with_head(Head::new().title("Pengguna"));
                route
                    .get("/users/{user}", users::show)
                    .with_head(Head::new().title("Detail pengguna"));
                route.post("/users/{user}/deactivate", user_status::destroy);
                route.post("/users/{user}/activate", user_status::store);
                route.post("/users/{user}/phone", user_phone::store);
                route.delete("/users/{user}/phone", user_phone::destroy);

                route
                    .get("/categories", categories::index)
                    .with_head(Head::new().title("Kategori"));
                route.post("/categories", categories::store);
                route.post("/categories/order", categories::reorder);
                route.post("/categories/{category}", categories::update);
                route.post("/categories/{category}/active", categories::activation);
                route.delete("/categories/{category}", categories::destroy);

                route
                    .get("/settings", settings::index)
                    .with_head(Head::new().title("Pengaturan sistem"));
                route
                    .get("/settings/history", setting_history::index)
                    .with_head(Head::new().title("Riwayat perubahan"));

                route
                    .get("/profile", profile::show)
                    .with_head(Head::new().title("Profil saya"));
                route.put("/profile", profile::update);
                route.put("/profile/password", profile::password);

                route.middleware(super_admin).group(|route| {
                    route.put("/settings/{setting}", settings::update);

                    route
                        .get("/admins", admins::index)
                        .with_head(Head::new().title("Akun Admin"));
                    route.post("/admins", admins::store);
                    route.post("/admins/{admin}/password", admins::reset_password);
                    route.post("/admins/{admin}/deactivate", admins::deactivate);
                    route.post("/admins/{admin}/activate", admins::activate);
                });
            });
        });

    route.fallback(async || laravel::abort(404));
}
