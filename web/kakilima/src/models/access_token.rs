use laravel::model::model;
use laravel::time::Timestamp;

/// Token login app (`tbs_personal_access_tokens`, PLAN-01 §5.2). Hanya hash rahasia yang
/// disimpan; nilai polos hanya ada di respons E02 / E18.
#[model(table = "tbs_personal_access_tokens")]
pub struct AccessToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    /// `pembeli` atau `pedagang` (AT-01).
    pub scope: String,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Timestamp,
    #[default]
    pub created_at: Timestamp,
}
