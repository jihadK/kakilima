//! Seller catalog rules (PLAN-02 AT2-01..AT2-08, KPT-136, KPT-127): product fields, Tersedia/Habis
//! with optional stock counting, limits, photo order, display order, and Admin hiding.
//!
//! Inputs arrive as multipart text (E41/E42, W13), so the parsers take `&str`.

use crate::domain::browse::rupiah;
use crate::domain::name::{self, Bounds};
use crate::domain::seller::NOTE_MAX_CHARS;

pub const PRODUCT_NAME: Bounds = Bounds { min: 2, max: 60 };
pub const PRICE_MIN: i64 = 100;
pub const PRICE_MAX: i64 = 10_000_000;
pub const UNIT_MAX_CHARS: usize = 20;
pub const DESCRIPTION_MAX_CHARS: usize = 300;
pub const STOCK_MAX: i32 = 9_999;
/// AT2-03: default of `CATALOG_MAX_PRODUCTS`.
pub const MAX_PRODUCTS: usize = 200;
/// AT2-01: default of `CATALOG_MAX_PHOTOS`.
pub const MAX_PHOTOS: usize = 5;
/// AT2-08: `tbm_reason_options.group_code` for hiding a product.
pub const HIDE_REASON_GROUP: &str = "PRODUK_SEMBUNYI";

/// One `errors.<field>` entry of a 422 `DATA_TIDAK_VALID`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldError {
    pub field: &'static str,
    pub message: &'static str,
}

const fn field_error(field: &'static str, message: &'static str) -> FieldError {
    FieldError { field, message }
}

pub const NAME_MESSAGE: &str = "Nama dagangan 2–60 huruf.";
pub const PRICE_MESSAGE: &str = "Harga Rp100 sampai Rp10.000.000.";
pub const UNIT_MESSAGE: &str = "Satuan paling banyak 20 huruf.";
pub const DESCRIPTION_MESSAGE: &str = "Keterangan paling banyak 300 huruf.";
pub const STOCK_MESSAGE: &str = "Isi jumlah stok 0–9.999.";
pub const TRACK_STOCK_MESSAGE: &str = "Pilihan hitung stok tidak valid.";
pub const STOCK_EMPTY_MESSAGE: &str = "Stok masih 0. Isi jumlah stok dulu.";
pub const ORDER_MESSAGE: &str = "Urutan harus memuat semua dagangan, masing-masing sekali.";
pub const PHOTO_ORDER_MESSAGE: &str = "Urutan foto harus memuat semua foto yang tersisa.";
pub const PRODUCT_LIMIT_MESSAGE: &str = "Dagangan sudah 200. Hapus yang tidak dijual lagi.";
pub const PHOTO_LIMIT_MESSAGE: &str = "Foto paling banyak 5.";

/// 422 `BATAS_TERCAPAI` (AT2-03, AT2-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LimitError {
    #[error("product limit reached")]
    Products,
    #[error("photo limit reached")]
    Photos,
}

impl LimitError {
    pub fn code(self) -> &'static str {
        "BATAS_TERCAPAI"
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::Products => PRODUCT_LIMIT_MESSAGE,
            Self::Photos => PHOTO_LIMIT_MESSAGE,
        }
    }
}

/// `Rp15.000` style integer price, digits only.
pub fn parse_price(text: &str) -> Result<i64, FieldError> {
    let error = field_error("price", PRICE_MESSAGE);
    let text = text.trim();
    if text.is_empty() || text.len() > 9 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(error);
    }
    let price: i64 = text.parse().map_err(|_| error)?;
    if (PRICE_MIN..=PRICE_MAX).contains(&price) {
        Ok(price)
    } else {
        Err(error)
    }
}

pub fn parse_stock(text: &str) -> Result<i32, FieldError> {
    let error = field_error("stock_qty", STOCK_MESSAGE);
    let text = text.trim();
    if text.is_empty() || text.len() > 4 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(error);
    }
    text.parse::<i32>().map_err(|_| error).and_then(|qty| {
        if (0..=STOCK_MAX).contains(&qty) {
            Ok(qty)
        } else {
            Err(error)
        }
    })
}

/// Multipart booleans: `true`/`false`/`1`/`0`.
pub fn parse_flag(text: &str, field: &'static str, message: &'static str) -> Result<bool, FieldError> {
    match text.trim().to_ascii_lowercase().as_str() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(field_error(field, message)),
    }
}

/// Optional free text: trimmed, blank → `None`. Inner line breaks are kept for descriptions.
fn optional_text(
    text: &str,
    max: usize,
    field: &'static str,
    message: &'static str,
) -> Result<Option<String>, FieldError> {
    if text
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\r' && c != '\t')
    {
        return Err(field_error(field, message));
    }
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().count() > max {
        return Err(field_error(field, message));
    }
    Ok(Some(text.to_owned()))
}

pub fn parse_unit(text: &str) -> Result<Option<String>, FieldError> {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    optional_text(&collapsed, UNIT_MAX_CHARS, "unit", UNIT_MESSAGE)
}

pub fn parse_description(text: &str) -> Result<Option<String>, FieldError> {
    optional_text(
        &text.replace("\r\n", "\n"),
        DESCRIPTION_MAX_CHARS,
        "description",
        DESCRIPTION_MESSAGE,
    )
}

pub fn parse_name(text: &str) -> Result<String, FieldError> {
    name::normalize(text, PRODUCT_NAME).map_err(|_| field_error("name", NAME_MESSAGE))
}

/// Stock counting as stored (`track_stock`, `stock_qty`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stock {
    pub track: bool,
    pub qty: Option<i32>,
}

impl Stock {
    fn is_empty(self) -> bool {
        self.track && self.qty == Some(0)
    }
}

/// The stored product state the update rules start from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    pub name: String,
    pub price: i64,
    pub unit: Option<String>,
    pub description: Option<String>,
    pub is_available: bool,
    pub stock: Stock,
}

/// Raw E41/E42 fields. `None` = not sent (E42 keeps the stored value).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProductInput<'a> {
    pub name: Option<&'a str>,
    pub price: Option<&'a str>,
    pub unit: Option<&'a str>,
    pub description: Option<&'a str>,
    pub track_stock: Option<&'a str>,
    pub stock_qty: Option<&'a str>,
}

/// AT2-06: availability after a stock change. Reaching 0 turns the product Habis; going from 0 to
/// more turns it Tersedia; anything else keeps the seller's choice.
pub fn availability_after_stock(is_available: bool, old: Stock, new: Stock) -> bool {
    if new.is_empty() {
        false
    } else if new.track && old.is_empty() && new.qty.is_some_and(|qty| qty > 0) {
        true
    } else {
        is_available
    }
}

/// E41: a new product (available by default, AT2-04), or every field problem at once.
pub fn validate_new(input: ProductInput<'_>) -> Result<Product, Vec<FieldError>> {
    let empty = Product {
        name: String::new(),
        price: 0,
        unit: None,
        description: None,
        is_available: true,
        stock: Stock::default(),
    };
    let mut errors = Vec::new();
    if input.name.is_none() {
        errors.push(field_error("name", NAME_MESSAGE));
    }
    if input.price.is_none() {
        errors.push(field_error("price", PRICE_MESSAGE));
    }
    match apply(&empty, input) {
        Ok(product) if errors.is_empty() => Ok(Product {
            is_available: !product.stock.is_empty(),
            ..product
        }),
        Ok(_) => Err(errors),
        Err(more) => {
            for error in more {
                if !errors_contains(&errors, error.field) {
                    errors.push(error);
                }
            }
            Err(errors)
        }
    }
}

fn errors_contains(errors: &[FieldError], field: &str) -> bool {
    errors.iter().any(|e| e.field == field)
}

/// E42 / W13: the product after applying the sent fields. `unit`/`description` sent blank are
/// cleared; turning stock counting off clears the count.
pub fn apply(current: &Product, input: ProductInput<'_>) -> Result<Product, Vec<FieldError>> {
    let mut errors = Vec::new();
    let mut next = current.clone();

    if let Some(text) = input.name {
        match parse_name(text) {
            Ok(name) => next.name = name,
            Err(e) => errors.push(e),
        }
    }
    if let Some(text) = input.price {
        match parse_price(text) {
            Ok(price) => next.price = price,
            Err(e) => errors.push(e),
        }
    }
    if let Some(text) = input.unit {
        match parse_unit(text) {
            Ok(unit) => next.unit = unit,
            Err(e) => errors.push(e),
        }
    }
    if let Some(text) = input.description {
        match parse_description(text) {
            Ok(description) => next.description = description,
            Err(e) => errors.push(e),
        }
    }

    let track = match input.track_stock {
        Some(text) => parse_flag(text, "track_stock", TRACK_STOCK_MESSAGE).unwrap_or_else(|e| {
            errors.push(e);
            current.stock.track
        }),
        None => current.stock.track,
    };
    let qty = match input.stock_qty.filter(|text| !text.trim().is_empty()) {
        Some(text) => match parse_stock(text) {
            Ok(qty) => Some(qty),
            Err(e) => {
                errors.push(e);
                current.stock.qty
            }
        },
        None => current.stock.qty,
    };
    let stock = if track {
        Stock { track, qty }
    } else {
        Stock { track, qty: None }
    };
    if stock.track && stock.qty.is_none() && !errors_contains(&errors, "stock_qty") {
        errors.push(field_error("stock_qty", STOCK_MESSAGE));
    }

    if !errors.is_empty() {
        return Err(errors);
    }
    next.is_available = availability_after_stock(current.is_available, current.stock, stock);
    next.stock = stock;
    Ok(next)
}

/// E43 (AT2-04/06): Habis is always allowed; Tersedia needs stock when counting.
pub fn set_availability(stock: Stock, available: bool) -> Result<bool, FieldError> {
    if available && stock.is_empty() {
        return Err(field_error("is_available", STOCK_EMPTY_MESSAGE));
    }
    Ok(available)
}

/// AT2-03.
pub fn check_can_add(active_products: usize, max: usize) -> Result<(), LimitError> {
    if active_products >= max {
        Err(LimitError::Products)
    } else {
        Ok(())
    }
}

/// AT2-05: new products go on top (`sort_order` small = top).
pub fn sort_order_for_new(smallest_existing: Option<i32>) -> i32 {
    smallest_existing.map_or(1, |smallest| smallest.saturating_sub(1))
}

/// E45: `ids` must list every active product exactly once; returns `(id, sort_order)` from 1.
pub fn reorder(active_ids: &[i64], requested: &[i64]) -> Result<Vec<(i64, i32)>, FieldError> {
    let error = field_error("ids", ORDER_MESSAGE);
    let mut expected = active_ids.to_vec();
    let mut given = requested.to_vec();
    expected.sort_unstable();
    given.sort_unstable();
    if expected != given {
        return Err(error);
    }
    Ok(requested.iter().zip(1..).map(|(id, order)| (*id, order)).collect())
}

/// A photo slot after E42, in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhotoSlot {
    Existing(i64),
    /// Index into the uploaded `photos[]`.
    New(usize),
}

/// E42 photos: drop `remove` (unknown ids are ignored so a retried request still succeeds), order
/// the rest by `order` when sent (it must name exactly the remaining photos), then append uploads.
pub fn plan_photos(
    existing: &[i64],
    remove: &[i64],
    order: Option<&[i64]>,
    uploads: usize,
    max: usize,
) -> Result<Vec<PhotoSlot>, PhotoPlanError> {
    let remaining: Vec<i64> = existing.iter().copied().filter(|id| !remove.contains(id)).collect();
    let ordered = match order {
        Some(order) => {
            let (mut a, mut b) = (remaining.clone(), order.to_vec());
            a.sort_unstable();
            b.sort_unstable();
            if a != b {
                return Err(PhotoPlanError::Order);
            }
            order.to_vec()
        }
        None => remaining,
    };
    if ordered.len() + uploads > max {
        return Err(PhotoPlanError::Limit);
    }
    Ok(ordered
        .into_iter()
        .map(PhotoSlot::Existing)
        .chain((0..uploads).map(PhotoSlot::New))
        .collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PhotoPlanError {
    /// 422 `BATAS_TERCAPAI`
    #[error("too many photos")]
    Limit,
    /// 422 `errors.photo_order`
    #[error("photo order does not match")]
    Order,
}

/// AT2-08: Admin hides a product with a `PRODUK_SEMBUNYI` reason and an optional note (≤ 255).
/// Whether `code` exists and is active in that group is the caller's lookup.
pub fn hide_reason<'a>(code: &'a str, note: Option<&'a str>) -> Result<(&'a str, Option<&'a str>), FieldError> {
    let code = code.trim();
    if code.is_empty() {
        return Err(field_error("reason_code", "Pilih alasan."));
    }
    let note = note.map(str::trim).filter(|n| !n.is_empty());
    if note.is_some_and(|n| n.chars().count() > NOTE_MAX_CHARS) {
        return Err(field_error("note", "Catatan paling banyak 255 huruf."));
    }
    Ok((code, note))
}

pub fn availability_label(is_available: bool) -> &'static str {
    if is_available { "Tersedia" } else { "Habis" }
}

pub fn price_label(price: i64) -> String {
    rupiah(price)
}

/// What E21 / H07 count per product.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SummaryItem {
    pub is_available: bool,
    pub hidden_by_admin: bool,
    pub has_photo: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub available: usize,
    pub unavailable: usize,
    pub hidden_by_admin: usize,
    pub without_photo: usize,
    pub label: String,
}

/// E21 `products_summary`: available/unavailable count what buyers can see; hidden products are
/// counted apart. "4 tersedia · 1 habis".
pub fn summary(items: &[SummaryItem]) -> Summary {
    let visible = items.iter().filter(|i| !i.hidden_by_admin);
    let available = visible.clone().filter(|i| i.is_available).count();
    let unavailable = visible.count() - available;
    let hidden_by_admin = items.iter().filter(|i| i.hidden_by_admin).count();
    let without_photo = items.iter().filter(|i| !i.has_photo).count();

    let label = if items.is_empty() {
        "Belum ada dagangan".to_owned()
    } else {
        let mut parts = vec![format!("{available} tersedia")];
        if unavailable > 0 {
            parts.push(format!("{unavailable} habis"));
        }
        if hidden_by_admin > 0 {
            parts.push(format!("{hidden_by_admin} disembunyikan Admin"));
        }
        parts.join(" · ")
    };

    Summary {
        available,
        unavailable,
        hidden_by_admin,
        without_photo,
        label,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input<'a>(name: &'a str, price: &'a str) -> ProductInput<'a> {
        ProductInput {
            name: Some(name),
            price: Some(price),
            ..ProductInput::default()
        }
    }

    fn fields(errors: &[FieldError]) -> Vec<&'static str> {
        errors.iter().map(|e| e.field).collect()
    }

    fn product() -> Product {
        validate_new(input("Bakso urat", "15000")).unwrap()
    }

    #[test]
    fn a_product_needs_only_a_name_and_a_price() {
        // U2-01, KPT-136: no photo is fine.
        let p = product();
        assert_eq!((p.name.as_str(), p.price), ("Bakso urat", 15_000));
        assert!(p.is_available);
        assert_eq!((p.unit, p.description, p.stock), (None, None, Stock::default()));
    }

    #[test]
    fn name_and_price_bounds_follow_at2_01() {
        assert_eq!(fields(&validate_new(input("B", "15000")).unwrap_err()), vec!["name"]);
        assert!(validate_new(input("Es", "100")).is_ok());
        assert!(validate_new(input(&"a".repeat(60), "10000000")).is_ok());
        assert_eq!(
            fields(&validate_new(input(&"a".repeat(61), "15000")).unwrap_err()),
            vec!["name"]
        );
        for price in [
            "50",
            "99",
            "10000001",
            "abc",
            "15.000",
            "-100",
            "",
            " ",
            "1e5",
            "99999999999",
        ] {
            assert_eq!(
                fields(&validate_new(input("Bakso", price)).unwrap_err()),
                vec!["price"],
                "{price}"
            );
        }
        assert_eq!(parse_price(" 15000 "), Ok(15_000));
        assert_eq!(parse_price("150"), Ok(150)); // multiples of 100 are not required
    }

    #[test]
    fn missing_required_fields_are_all_reported() {
        let errors = validate_new(ProductInput::default()).unwrap_err();
        assert_eq!(fields(&errors), vec!["name", "price"]);
        let errors = validate_new(ProductInput {
            name: Some("X"),
            unit: Some(&"u".repeat(21)),
            ..ProductInput::default()
        })
        .unwrap_err();
        assert_eq!(fields(&errors), vec!["price", "name", "unit"]);
    }

    #[test]
    fn optional_fields_are_trimmed_and_bounded() {
        let p = validate_new(ProductInput {
            unit: Some("  porsi  besar "),
            description: Some("  Isi 5 butir\r\nkuah sapi  "),
            ..input("Bakso", "15000")
        })
        .unwrap();
        assert_eq!(p.unit.as_deref(), Some("porsi besar"));
        assert_eq!(p.description.as_deref(), Some("Isi 5 butir\nkuah sapi"));

        assert!(parse_description(&"d".repeat(300)).is_ok());
        assert_eq!(parse_description(&"d".repeat(301)).unwrap_err().field, "description");
        assert_eq!(parse_description("ada\u{0}nol").unwrap_err().field, "description");
        assert_eq!(parse_unit("  "), Ok(None));
    }

    #[test]
    fn duplicate_names_are_allowed() {
        // AT2-02: nothing in the rules looks at other products' names.
        assert_eq!(product().name, validate_new(input("Bakso urat", "20000")).unwrap().name);
    }

    #[test]
    fn update_keeps_unsent_fields_and_clears_blank_optional_ones() {
        let current = Product {
            unit: Some("mangkuk".into()),
            description: Some("Isi 5".into()),
            ..product()
        };
        let next = apply(
            &current,
            ProductInput {
                price: Some("17000"),
                unit: Some(""),
                ..ProductInput::default()
            },
        )
        .unwrap();
        assert_eq!((next.name.as_str(), next.price), ("Bakso urat", 17_000));
        assert_eq!(next.unit, None);
        assert_eq!(next.description.as_deref(), Some("Isi 5"));
    }

    #[test]
    fn stock_counting_needs_a_quantity() {
        let errors = validate_new(ProductInput {
            track_stock: Some("true"),
            ..input("Bakso", "15000")
        })
        .unwrap_err();
        assert_eq!(fields(&errors), vec!["stock_qty"]);
        for qty in ["-1", "10000", "x", "1.5"] {
            let errors = validate_new(ProductInput {
                track_stock: Some("1"),
                stock_qty: Some(qty),
                ..input("Bakso", "15000")
            })
            .unwrap_err();
            assert_eq!(fields(&errors), vec!["stock_qty"], "{qty}");
        }
        let errors = validate_new(ProductInput {
            track_stock: Some("ya"),
            ..input("Bakso", "15000")
        })
        .unwrap_err();
        assert_eq!(fields(&errors), vec!["track_stock"]);
    }

    #[test]
    fn a_new_product_with_zero_stock_starts_out_habis() {
        let p = validate_new(ProductInput {
            track_stock: Some("true"),
            stock_qty: Some("0"),
            ..input("Bakso", "15000")
        })
        .unwrap();
        assert!(!p.is_available);
        assert_eq!(
            p.stock,
            Stock {
                track: true,
                qty: Some(0)
            }
        );
    }

    #[test]
    fn stock_drives_availability_as_in_at2_06() {
        // U2-05: count 0 → Habis; 0 → 5 → Tersedia; manual Habis at 5 stays Habis.
        let counting = apply(
            &product(),
            ProductInput {
                track_stock: Some("true"),
                stock_qty: Some("0"),
                ..ProductInput::default()
            },
        )
        .unwrap();
        assert!(!counting.is_available);

        let refilled = apply(
            &counting,
            ProductInput {
                stock_qty: Some("5"),
                ..ProductInput::default()
            },
        )
        .unwrap();
        assert!(refilled.is_available);

        let manual = Product {
            is_available: set_availability(refilled.stock, false).unwrap(),
            ..refilled
        };
        let more = apply(
            &manual,
            ProductInput {
                stock_qty: Some("8"),
                ..ProductInput::default()
            },
        )
        .unwrap();
        assert!(!more.is_available, "a manual Habis is kept while stock stays above 0");
    }

    #[test]
    fn turning_stock_counting_off_keeps_availability_and_drops_the_count() {
        let counting = Product {
            is_available: false,
            stock: Stock {
                track: true,
                qty: Some(0),
            },
            ..product()
        };
        let off = apply(
            &counting,
            ProductInput {
                track_stock: Some("false"),
                ..ProductInput::default()
            },
        )
        .unwrap();
        assert_eq!(
            off.stock,
            Stock {
                track: false,
                qty: None
            }
        );
        assert!(!off.is_available);
    }

    #[test]
    fn tersedia_is_refused_while_counted_stock_is_zero() {
        let empty = Stock {
            track: true,
            qty: Some(0),
        };
        assert_eq!(set_availability(empty, false), Ok(false));
        assert_eq!(set_availability(empty, true).unwrap_err().message, STOCK_EMPTY_MESSAGE);
        assert_eq!(set_availability(Stock::default(), true), Ok(true));
        assert_eq!(
            set_availability(
                Stock {
                    track: true,
                    qty: Some(3)
                },
                true
            ),
            Ok(true)
        );
    }

    #[test]
    fn the_201st_product_is_refused() {
        // U2-03.
        assert_eq!(check_can_add(199, MAX_PRODUCTS), Ok(()));
        assert_eq!(check_can_add(200, MAX_PRODUCTS), Err(LimitError::Products));
        assert_eq!(LimitError::Products.message(), PRODUCT_LIMIT_MESSAGE);
        assert_eq!(LimitError::Photos.code(), "BATAS_TERCAPAI");
    }

    #[test]
    fn new_products_go_on_top() {
        assert_eq!(sort_order_for_new(None), 1);
        assert_eq!(sort_order_for_new(Some(1)), 0);
        assert_eq!(sort_order_for_new(Some(-4)), -5);
    }

    #[test]
    fn reordering_must_name_every_product_once() {
        // U2-08.
        assert_eq!(
            reorder(&[901, 902, 903], &[903, 901, 902]),
            Ok(vec![(903, 1), (901, 2), (902, 3)])
        );
        assert!(reorder(&[901, 902, 903], &[903, 901]).is_err());
        assert!(reorder(&[901, 902], &[901, 901, 902]).is_err());
        assert!(reorder(&[901, 902], &[901, 999]).is_err());
        assert_eq!(reorder(&[], &[]), Ok(vec![]));
    }

    #[test]
    fn photos_are_removed_ordered_and_appended() {
        assert_eq!(
            plan_photos(&[1, 2, 3], &[2], Some(&[3, 1]), 1, MAX_PHOTOS),
            Ok(vec![PhotoSlot::Existing(3), PhotoSlot::Existing(1), PhotoSlot::New(0)])
        );
        assert_eq!(
            plan_photos(&[1, 2], &[99], None, 0, MAX_PHOTOS),
            Ok(vec![PhotoSlot::Existing(1), PhotoSlot::Existing(2)])
        );
        assert_eq!(
            plan_photos(&[1, 2], &[], Some(&[2]), 0, MAX_PHOTOS),
            Err(PhotoPlanError::Order)
        );
        assert_eq!(plan_photos(&[], &[], None, 0, MAX_PHOTOS), Ok(vec![]));
    }

    #[test]
    fn at_most_five_photos() {
        // U2-02: six photos.
        assert_eq!(plan_photos(&[], &[], None, 6, MAX_PHOTOS), Err(PhotoPlanError::Limit));
        assert_eq!(
            plan_photos(&[1, 2, 3], &[], None, 3, MAX_PHOTOS),
            Err(PhotoPlanError::Limit)
        );
        assert!(plan_photos(&[1, 2, 3], &[1], None, 3, MAX_PHOTOS).is_ok());
    }

    #[test]
    fn hiding_needs_a_reason_and_a_short_note() {
        assert_eq!(
            hide_reason(" FOTO_TIDAK_PANTAS ", Some("  ")),
            Ok(("FOTO_TIDAK_PANTAS", None))
        );
        assert_eq!(hide_reason("", None).unwrap_err().field, "reason_code");
        assert_eq!(
            hide_reason("LAINNYA", Some(&"n".repeat(256))).unwrap_err().field,
            "note"
        );
        assert!(hide_reason("LAINNYA", Some(&"n".repeat(255))).is_ok());
    }

    #[test]
    fn labels() {
        assert_eq!(availability_label(true), "Tersedia");
        assert_eq!(availability_label(false), "Habis");
        assert_eq!(price_label(15_000), "Rp15.000");
    }

    #[test]
    fn summary_counts_what_buyers_see_and_flags_the_rest() {
        let item = |is_available, hidden_by_admin, has_photo| SummaryItem {
            is_available,
            hidden_by_admin,
            has_photo,
        };
        let items = [
            item(true, false, true),
            item(true, false, true),
            item(true, false, false),
            item(true, false, true),
            item(false, false, true),
            item(true, true, true),
        ];
        let s = summary(&items);
        assert_eq!(
            (s.available, s.unavailable, s.hidden_by_admin, s.without_photo),
            (4, 1, 1, 1)
        );
        assert_eq!(s.label, "4 tersedia · 1 habis · 1 disembunyikan Admin");
        assert_eq!(summary(&items[..4]).label, "4 tersedia");
        assert_eq!(summary(&[]).label, "Belum ada dagangan");
    }
}
