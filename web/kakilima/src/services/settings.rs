//! W09 parameter changes: range and cross-rule checks from `crate::domain::params`, then the new
//! value, its `tbh_setting_histories` row and the audit row in one transaction.

use laravel::db;
use laravel::model::{create, update};
use serde_json::{Value as Json, json};

use crate::domain::params::{self, ChangeError, ParamSet};
use crate::models::{Setting, SettingHistory};
use crate::services::audit::{self, Subject};

/// Every setting, in catalog order where known.
pub async fn all() -> laravel::Result<Vec<Setting>> {
    let mut settings = Setting::query().order_by(Setting::id).get().await?;
    settings.sort_by_key(|setting| {
        params::CATALOG
            .iter()
            .position(|spec| spec.code == setting.code)
            .unwrap_or(usize::MAX)
    });
    Ok(settings)
}

/// The values in force. A stored value that no longer passes its own rule is skipped (and its
/// cross rules with it) instead of blocking every other change.
pub fn current_set(settings: &[Setting]) -> ParamSet {
    let mut set = ParamSet::defaults();
    for setting in settings {
        if let Err(error) = set.set(&setting.code, &setting.value) {
            tracing::warn!(code = %setting.code, %error, "stored parameter value fails its rule");
        }
    }
    set
}

/// Validates a change against the other current values. On error, returns the messages to show.
pub fn check(settings: &[Setting], code: &str, value: &Json) -> Result<Json, Vec<String>> {
    let spec = params::spec(code).ok_or_else(|| vec![params::ParamError::UnknownCode.message(None)])?;
    match current_set(settings).with_change(code, value) {
        Ok(next) => Ok(next
            .get(code)
            .map_or_else(|| value.clone(), |parsed| spec.to_json(parsed))),
        Err(ChangeError::Value(error)) => Err(vec![error.message(Some(spec))]),
        Err(ChangeError::CrossRules(rules)) => Err(rules.into_iter().map(|rule| rule.message().to_owned()).collect()),
    }
}

/// Persists an already checked value.
pub async fn change(
    setting: &Setting,
    value: Json,
    reason: &str,
    admin_id: u64,
    ip: Option<&str>,
) -> laravel::Result<()> {
    let old = setting.value.clone();
    db::transaction(async |_| {
        update!(Setting::query().filter(Setting::id.eq(setting.id)) {
            value: value.clone(),
            updated_by_admin_id: Some(admin_id),
        })
        .await?;

        create!(SettingHistory {
            setting_id: setting.id,
            old_value: old.clone(),
            new_value: value.clone(),
            reason: reason,
            admin_id: admin_id,
        })
        .await?;

        audit::admin(
            admin_id,
            "setting.updated",
            Some(Subject::new("setting", setting.id)),
            Some(json!({ "code": setting.code, "value": [old, value], "reason": reason })),
            ip,
        )
        .await
    })
    .await
}
