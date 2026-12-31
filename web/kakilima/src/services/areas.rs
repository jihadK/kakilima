//! E19 area search (H15, AT-28, D-23): villages and districts from `tbm_areas`.
//!
//! The query reads `tbm_areas_search_text_prefix_index` (`text_pattern_ops`, partial on
//! `is_active`) through the byte range in [`SearchTerms`], so it stays an index scan with a generic
//! prepared plan too. Areas without coordinates take their nearest parent's centre (D-01); areas
//! with no coordinates up the chain are left out because the app cannot centre the map on them.

use laravel::db;
use serde::Serialize;

use crate::domain::area::{self, AreaLevel, SearchTerms};

/// One E19 item (`Area` in `openapi/openapi.yaml`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AreaHit {
    pub id: i64,
    pub code: String,
    pub level: &'static str,
    pub name: String,
    pub label: String,
    pub lat: f64,
    pub lng: f64,
    pub timezone: String,
}

#[derive(Debug, db::FromRow)]
struct AreaRow {
    id: i64,
    code: String,
    level: String,
    name: String,
    district_name: Option<String>,
    city_name: Option<String>,
    timezone: String,
    lat: f64,
    lng: f64,
}

/// `normalized` comes from [`area::normalize_query`]; `limit` from [`area::parse_limit`].
pub async fn search(normalized: &str, limit: u32) -> laravel::Result<Vec<AreaHit>> {
    let terms = SearchTerms::new(normalized);
    let (from, to, exact_name, other_words) = (&terms.from, &terms.to, &terms.exact_name, &terms.other_words);
    let limit = i64::from(limit);

    let rows = db::query!(
        "SELECT a.id, a.code, a.level, a.name, a.district_name, a.city_name, a.timezone,
                COALESCE(a.lat, k.lat, c.lat, p.lat)::float8 AS lat,
                COALESCE(a.lng, k.lng, c.lng, p.lng)::float8 AS lng
         FROM tbm_areas a
         LEFT JOIN tbm_areas k ON k.code = a.parent_code
         LEFT JOIN tbm_areas c ON c.code = k.parent_code
         LEFT JOIN tbm_areas p ON p.code = c.parent_code
         WHERE a.is_active
           AND a.level IN ('KELURAHAN', 'KECAMATAN')
           AND a.search_text ~>=~ {from}::text
           AND a.search_text ~<~ {to}::text
           AND a.search_text LIKE ALL (ARRAY[{...other_words}]::text[])
           AND COALESCE(a.lat, k.lat, c.lat, p.lat) IS NOT NULL
         ORDER BY CASE a.level WHEN 'KELURAHAN' THEN 0 ELSE 1 END,
                  CASE WHEN a.search_text LIKE {exact_name}::text THEN 0 ELSE 1 END,
                  a.name, a.code
         LIMIT {limit}"
    )
    .select_as::<AreaRow>()
    .await?;

    Ok(rows.into_iter().filter_map(hit).collect())
}

fn hit(row: AreaRow) -> Option<AreaHit> {
    let level = AreaLevel::parse(&row.level)?;
    // A KECAMATAN row has no district_name of its own; its name is the district.
    let district = row.district_name.as_deref().unwrap_or(&row.name);
    let city = row.city_name.as_deref().unwrap_or_default();
    let label = area::label_for(level, &row.name, district, city);

    Some(AreaHit {
        id: row.id,
        code: row.code,
        level: level.code(),
        name: row.name,
        label,
        lat: row.lat,
        lng: row.lng,
        timezone: row.timezone,
    })
}
