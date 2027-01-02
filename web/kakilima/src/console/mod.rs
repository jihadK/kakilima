mod inspire;
mod media;
mod sessions;
mod tokens;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("token:bersihkan").daily();
}
