use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Time;

/// Satu baris jadwal tempat per hari mulai (`tbm_seller_spot_schedules`, AT2-13), jam setempat lapak.
#[model(table = "tbm_seller_spot_schedules")]
pub struct SpotSchedule {
    pub id: u64,
    pub seller_spot_id: u64,
    pub day_of_week: i16,
    pub start_time: Time,
    pub end_time: Time,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
