mod admin;
mod api;
mod handle_inertia_requests;
mod media;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use admin::{active_admin, indonesian, super_admin};
pub use api::{
    app_id_error, contact_limit, guest_browse_install, guest_browse_ip, otp_ip_limit, otp_send_ip_limit, public_app,
    token_app, token_rate_limit,
};
pub use handle_inertia_requests::HandleInertiaRequests;
pub use media::files_only_on_mounts;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
